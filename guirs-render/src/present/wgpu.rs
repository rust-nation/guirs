//! Presentation of finished frames through a `wgpu` surface, for the optional `gpu` feature.
//!
//! GUIRS draws on the CPU into `0xAARRGGBB` pixels; this presenter carries those pixels to the
//! screen through a GPU surface instead of `softbuffer`, gaining vsync control, native alpha
//! compositing and a single present path across X11, Windows and Wayland. It is selected in
//! [`super`] only when the `gpu` feature is on and a compatible GPU adapter and surface can be
//! created, falling back to the software presenter otherwise.
//!
//! Surface textures cannot be mapped, so each frame updates a reusable staging buffer (respecting
//! `wgpu::COPY_BYTES_PER_ROW_ALIGNMENT`), copies it into the surface texture, and presents with
//! damage hints when available.

use std::sync::Arc;

use winit::window::Window;

use crate::Instant;
use crate::draw::canvas::{Canvas, IRect};
use crate::region::{self, Region};

/// The GPU presenter. Created only when a compatible adapter, device and `COPY_DST`-capable
/// surface can be obtained; see [`Self::new`].
pub(crate) struct Presenter {
    /// A staging buffer the CPU pixels are uploaded into, resized with the surface.
    staging: wgpu::Buffer,
    /// Dropped before `device` and `instance`.
    surface: wgpu::Surface<'static>,
    queue: wgpu::Queue,
    device: wgpu::Device,
    #[allow(dead_code)]
    instance: wgpu::Instance,
    /// Whether frames keep per-pixel alpha; see [`Self::set_transparent`].
    transparent: bool,
    /// The surface format the swapchain uses.
    format: wgpu::TextureFormat,
    /// Whether the surface supports `CompositeAlphaMode::PreMultiplied`.
    supports_premultiplied_alpha: bool,
    /// At least 1, in physical pixels.
    width: u32,
    height: u32,
    /// Row stride of `staging` and `upload` in bytes; a multiple of
    /// [`wgpu::COPY_BYTES_PER_ROW_ALIGNMENT`].
    bytes_per_row: u32,
    /// True after creation, resize, or surface recovery so the whole buffer is uploaded once.
    staging_dirty: bool,
    /// `0xAARRGGBB` pixels in rows, retained across frames on the CPU.
    pixels: Vec<u32>,
    /// Packed bytes laid out with `bytes_per_row` stride, reused every frame.
    upload: Vec<u8>,
}

impl Presenter {
    /// Creates the GPU presenter for `window`.
    ///
    /// # Errors
    ///
    /// Returns an error when no compatible GPU adapter, device or surface can be created, or when
    /// the surface does not support `COPY_DST` uploads, so the caller can fall back to the
    /// software presenter.
    pub(crate) fn new(window: &Arc<Window>) -> Result<Self, String> {
        let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
        // On Windows, avoid probing multiple primary backends (Vulkan + DX12) simultaneously
        // when `WGPU_BACKEND` is unset, which can trigger an access violation (0xC0000005) during
        // instance/surface setup on some drivers.
        #[cfg(windows)]
        if std::env::var_os("WGPU_BACKEND").is_none() {
            descriptor.backends = wgpu::Backends::DX12;
        }
        let instance = wgpu::Instance::new(descriptor);
        let surface = instance.create_surface(window.clone()).map_err(|e| e.to_string())?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }))
        .map_err(|e| e.to_string())?;
        let caps = surface.get_capabilities(&adapter);
        if !caps.usages.contains(wgpu::TextureUsages::COPY_DST) {
            return Err("wgpu surface does not support COPY_DST".to_owned());
        }
        let format = pick_format(&caps.formats).ok_or("wgpu surface has no supported formats")?;
        let supports_premultiplied_alpha =
            caps.alpha_modes.contains(&wgpu::CompositeAlphaMode::PreMultiplied);
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                .map_err(|e| e.to_string())?;
        let size = super::surface_size(window);
        let (width, height) = (size.width.max(1), size.height.max(1));
        let bytes_per_row = padded_bytes_per_row(width);
        let upload_len = (bytes_per_row as usize) * (height as usize);
        let presenter = Self {
            instance,
            staging: make_staging(&device, bytes_per_row, height),
            device,
            queue,
            surface,
            format,
            supports_premultiplied_alpha,
            transparent: false,
            width,
            height,
            bytes_per_row,
            staging_dirty: true,
            pixels: vec![0; (width as usize) * (height as usize)],
            upload: vec![0; upload_len],
        };
        presenter.configure();
        Ok(presenter)
    }

    /// Sizes the swapchain and staging buffer to `width` x `height` physical pixels.
    pub(crate) fn resize(&mut self, width: u32, height: u32, _scale: f64) {
        let width = width.max(1);
        let height = height.max(1);
        if width == self.width && height == self.height {
            return;
        }
        self.width = width;
        self.height = height;
        self.bytes_per_row = padded_bytes_per_row(width);
        self.pixels.clear();
        self.pixels.resize((width as usize) * (height as usize), 0);
        self.upload.clear();
        self.upload.resize((self.bytes_per_row as usize) * (height as usize), 0);
        let old = std::mem::replace(
            &mut self.staging,
            make_staging(&self.device, self.bytes_per_row, height),
        );
        old.destroy();
        self.staging_dirty = true;
        self.configure();
    }

    pub(crate) fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Configures the swapchain for the current size, format and alpha mode.
    fn configure(&self) {
        let alpha_mode = if self.transparent && self.supports_premultiplied_alpha {
            wgpu::CompositeAlphaMode::PreMultiplied
        } else {
            wgpu::CompositeAlphaMode::Auto
        };
        self.surface.configure(
            &self.device,
            &wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_DST,
                format: self.format,
                color_space: wgpu::SurfaceColorSpace::Auto,
                view_formats: vec![],
                alpha_mode,
                width: self.width,
                height: self.height,
                desired_maximum_frame_latency: 2,
                present_mode: wgpu::PresentMode::AutoVsync,
            },
        );
    }

    /// Draws into the retained CPU frame buffer, uploads changed pixels through the staging
    /// buffer, copies into the swapchain texture and presents it.
    ///
    /// Returns `true` even when no surface texture was available, as retrying immediately would
    /// not help.
    pub(crate) fn frame(
        &mut self,
        paint: impl FnOnce(Canvas<'_>, Option<u32>) -> Option<Region>,
    ) -> bool {
        let surface_texture = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(texture) => texture,
            wgpu::CurrentSurfaceTexture::Suboptimal(texture) => {
                drop(texture);
                self.configure();
                self.staging_dirty = true;
                return true;
            }
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.configure();
                self.staging_dirty = true;
                return true;
            }
            wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Validation => return true,
        };

        let (width, height) = (self.width as usize, self.height as usize);
        if self.pixels.len() != width * height {
            self.pixels.clear();
            self.pixels.resize(width * height, 0);
            self.staging_dirty = true;
        }
        let upload_len = (self.bytes_per_row as usize) * height;
        if self.upload.len() != upload_len {
            self.upload.clear();
            self.upload.resize(upload_len, 0);
            self.staging_dirty = true;
        }

        // `self.pixels` keeps the previous frame across presents, so `age` is 1 when clean.
        let age = (!self.staging_dirty).then_some(1);
        let painted = paint(Canvas::new(&mut self.pixels[..], width, height, width), age);

        let swap_rb = needs_rb_swap(self.format);
        let stride = self.bytes_per_row as usize;
        let mut rects = [wgpu::Rect::default(); region::MAX];
        let damage = if self.staging_dirty {
            None
        } else {
            damage_rects(painted, (self.width, self.height), &mut rects)
        };

        if let Some(damage) = damage {
            for rect in damage {
                let x0 = rect.x as usize;
                let y0 = rect.y as usize;
                let x1 = (rect.x + rect.w) as usize;
                let y1 = (rect.y + rect.h) as usize;
                pack_rect(
                    &self.pixels,
                    width,
                    &mut self.upload,
                    stride,
                    x0,
                    y0,
                    x1,
                    y1,
                    swap_rb,
                );
                if x0 == 0 && x1 == width {
                    // Full-width bands are contiguous in the padded staging buffer.
                    let start = y0 * stride;
                    let end = y1 * stride;
                    self.queue
                        .write_buffer(&self.staging, start as u64, &self.upload[start..end]);
                } else {
                    for y in y0..y1 {
                        let row_start = y * stride + x0 * 4;
                        let row_end = y * stride + x1 * 4;
                        self.queue.write_buffer(
                            &self.staging,
                            row_start as u64,
                            &self.upload[row_start..row_end],
                        );
                    }
                }
            }
        } else {
            pack_rect(
                &self.pixels,
                width,
                &mut self.upload,
                stride,
                0,
                0,
                width,
                height,
                swap_rb,
            );
            self.queue.write_buffer(&self.staging, 0, &self.upload);
            self.staging_dirty = false;
        }

        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("guirs copy"),
        });
        encoder.copy_buffer_to_texture(
            wgpu::TexelCopyBufferInfo {
                buffer: &self.staging,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(self.bytes_per_row),
                    rows_per_image: Some(self.height),
                },
            },
            wgpu::TexelCopyTextureInfo {
                texture: &surface_texture.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::Extent3d {
                width: self.width,
                height: self.height,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit([encoder.finish()]);

        match damage {
            Some(rects) => self.queue.present_with_damage(surface_texture, rects),
            None => self.queue.present(surface_texture),
        }
        true
    }

    /// When to release idle resources; `None`, as the GPU swapchain keeps its buffers.
    pub(crate) fn purgeable_at(&self) -> Option<Instant> {
        None
    }

    /// Nothing to release; the GPU reclaims its own memory.
    pub(crate) fn make_idle_purgeable(&mut self) {}

    pub(crate) fn set_foreground(&mut self, _foreground: bool) {}

    /// Always 0: the system never reclaims these buffers.
    pub(crate) fn take_reclaimed(&mut self) -> u32 {
        0
    }

    /// Whether to keep the last frame. The CPU pixel buffer and staging buffer retain it.
    pub(crate) fn retains(&self, #[cfg(windows)] _app_frame: bool) -> bool {
        true
    }

    /// Shows the alpha of the frames, which are premultiplied, when the surface supports
    /// [`wgpu::CompositeAlphaMode::PreMultiplied`]. Returns whether per-pixel alpha is active.
    pub(crate) fn set_transparent(&mut self, transparent: bool) -> bool {
        let effective = transparent && self.supports_premultiplied_alpha;
        if effective != self.transparent {
            self.transparent = effective;
            self.configure();
            self.staging_dirty = true;
        }
        self.transparent
    }

    /// Nothing to restore; the swapchain recreates itself when lost.
    pub(crate) fn restore(&mut self) {}

    /// Returns whether the next frame must be whole; false, as the CPU frame buffer is kept.
    pub(crate) fn set_occluded(&mut self, _occluded: bool) -> bool {
        false
    }
}

/// Prefers `Bgra8Unorm` (zero-swap byte order on little-endian), then `Rgba8Unorm`, then the
/// first format the surface advertises.
fn pick_format(formats: &[wgpu::TextureFormat]) -> Option<wgpu::TextureFormat> {
    if formats.contains(&wgpu::TextureFormat::Bgra8Unorm) {
        Some(wgpu::TextureFormat::Bgra8Unorm)
    } else if formats.contains(&wgpu::TextureFormat::Rgba8Unorm) {
        Some(wgpu::TextureFormat::Rgba8Unorm)
    } else {
        formats.first().copied()
    }
}

/// Returns whether a `0xAARRGGBB` pixel needs its red and blue channels swapped when written as
/// little-endian bytes for `format`.
fn needs_rb_swap(format: wgpu::TextureFormat) -> bool {
    matches!(
        format,
        wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Rgba8UnormSrgb
    )
}

/// Row stride in bytes for `width` RGBA/BGRA pixels, rounded up to
/// [`wgpu::COPY_BYTES_PER_ROW_ALIGNMENT`] as required by `copy_buffer_to_texture`.
fn padded_bytes_per_row(width: u32) -> u32 {
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    (width * 4).div_ceil(align) * align
}

/// Packs the rectangle `[x0..x1, y0..y1)` from `0xAARRGGBB` `src` pixels into byte slice `dst`.
#[allow(clippy::too_many_arguments)]
fn pack_rect(
    src: &[u32],
    src_width: usize,
    dst: &mut [u8],
    dst_stride: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    swap_rb: bool,
) {
    for y in y0..y1 {
        let src_row = &src[y * src_width + x0..y * src_width + x1];
        let dst_row = &mut dst[y * dst_stride + x0 * 4..y * dst_stride + x1 * 4];
        for (&px, out) in src_row.iter().zip(dst_row.as_chunks_mut::<4>().0) {
            let a = (px >> 24) as u8;
            let r = (px >> 16) as u8;
            let g = (px >> 8) as u8;
            let b = px as u8;
            if swap_rb {
                out[0] = r;
                out[1] = g;
                out[2] = b;
                out[3] = a;
            } else {
                out[0] = b;
                out[1] = g;
                out[2] = r;
                out[3] = a;
            }
        }
    }
}

/// Converts a painted [`Region`] into clipped `wgpu::Rect<u32>` damage hints, or `None` for a
/// full-frame upload.
fn damage_rects(
    painted: Option<Region>,
    (width, height): (u32, u32),
    out: &mut [wgpu::Rect<u32>; region::MAX],
) -> Option<&[wgpu::Rect<u32>]> {
    let all = IRect::new(0, 0, width as i32, height as i32);
    let mut count = 0;
    for rect in painted?.iter().map(|rect| rect.intersect(all)) {
        if !rect.is_empty() {
            out[count] = wgpu::Rect {
                x: rect.x0 as u32,
                y: rect.y0 as u32,
                w: rect.width() as u32,
                h: rect.height() as u32,
            };
            count += 1;
        }
    }
    (count > 0).then(|| &out[..count])
}

/// A staging buffer of `bytes_per_row * height` bytes, for copying CPU pixels into a texture.
fn make_staging(device: &wgpu::Device, bytes_per_row: u32, height: u32) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("guirs staging"),
        size: (bytes_per_row as u64) * (height as u64),
        usage: wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_stride_is_aligned_to_256_bytes() {
        assert_eq!(padded_bytes_per_row(1), 256);
        assert_eq!(padded_bytes_per_row(64), 256);
        assert_eq!(padded_bytes_per_row(65), 512);
        assert_eq!(padded_bytes_per_row(800), 3328);
        assert_eq!(padded_bytes_per_row(800) % 256, 0);
        assert_eq!(padded_bytes_per_row(1920), 7680);
        assert_eq!(padded_bytes_per_row(1920) % 256, 0);
    }

    #[test]
    fn pack_rect_handles_bgra_and_rgba_with_padding() {
        // 0xAARRGGBB
        let src = [0x11_22_33_44, 0x55_66_77_88, 0x99_AA_BB_CC, 0xDD_EE_FF_00];
        let stride = 12; // 8 bytes of pixels + 4 bytes of padding per row
        let mut dst = vec![0xAA; stride * 2];

        pack_rect(&src, 2, &mut dst, stride, 0, 0, 2, 2, false);
        assert_eq!(
            &dst[0..8],
            &[0x44, 0x33, 0x22, 0x11, 0x88, 0x77, 0x66, 0x55]
        );
        assert_eq!(&dst[8..12], &[0xAA; 4]);
        assert_eq!(
            &dst[12..20],
            &[0xCC, 0xBB, 0xAA, 0x99, 0x00, 0xFF, 0xEE, 0xDD]
        );

        pack_rect(&src, 2, &mut dst, stride, 1, 0, 2, 1, true);
        assert_eq!(
            &dst[0..8],
            &[0x44, 0x33, 0x22, 0x11, 0x66, 0x77, 0x88, 0x55]
        );
    }

    #[test]
    fn damage_rects_clips_to_surface() {
        let mut region = Region::EMPTY;
        region.add(IRect::new(-5, 10, 20, 30));
        region.add(IRect::new(50, 50, 200, 200));
        let mut out = [wgpu::Rect::default(); region::MAX];
        let rects = damage_rects(Some(region), (100, 100), &mut out).expect("non-empty damage");
        assert_eq!(
            rects,
            &[
                wgpu::Rect {
                    x: 0,
                    y: 10,
                    w: 15,
                    h: 30
                },
                wgpu::Rect {
                    x: 50,
                    y: 50,
                    w: 50,
                    h: 50
                },
            ]
        );
        assert!(damage_rects(None, (100, 100), &mut out).is_none());
    }
}
