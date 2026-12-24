//! Presentation of finished frames through a wgpu surface, for the optional `gpu` feature.
//!
//! GUIRS draws on the CPU into `0xAARRGGBB` pixels; this presenter carries those pixels to the
//! screen through a GPU surface instead of `softbuffer`, gaining vsync control, native alpha
//! compositing and a single present path across X11, Windows and Wayland. It is selected in
//! [`super`] only when the `gpu` feature is on and a GPU adapter is available, and falls back to
//! the software presenter otherwise.
//!
//! Surface textures cannot be mapped, so each frame uploads the CPU pixels through a staging
//! buffer with `copy_buffer_to_texture`, then presents.

use std::sync::Arc;

use winit::window::Window;

use crate::Instant;
use crate::draw::canvas::Canvas;
use crate::region::Region;

/// The GPU presenter. Created only when an adapter and device can be obtained; see [`Self::new`].
pub(crate) struct Presenter {
    #[allow(dead_code)]
    instance: wgpu::Instance,
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    /// The surface format the swapchain uses.
    format: wgpu::TextureFormat,
    /// Whether frames keep per-pixel alpha; see [`Self::set_transparent`].
    transparent: bool,
    /// At least 1, in physical pixels.
    width: u32,
    height: u32,
    /// A staging buffer the CPU pixels are copied into, resized with the surface.
    staging: wgpu::Buffer,
    /// `0xAARRGGBB` pixels in rows, the CPU-side frame.
    pixels: Vec<u32>,
}

impl Presenter {
    /// Creates the GPU presenter for `window`.
    ///
    /// # Errors
    ///
    /// Returns an error when no GPU adapter, device or surface can be created, so the caller can
    /// fall back to the software presenter.
    pub(crate) fn new(window: &Arc<Window>) -> Result<Self, String> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: None,
            force_fallback_adapter: false,
        }))
        .ok_or("no GPU adapter is available")?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
            .map_err(|e| e.to_string())?;
        let surface = instance
            .create_surface(window.clone())
            .map_err(|e| e.to_string())?;
        let size = super::surface_size(window);
        let (width, height) = (size.width.max(1), size.height.max(1));
        let caps = surface.get_capabilities(&adapter);
        // Prefer a format whose bytes match the CPU pixels after an R/B swap; else the first.
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| matches!(f, wgpu::TextureFormat::Bgra8Unorm))
            .unwrap_or_else(|| {
                caps.formats
                    .first()
                    .copied()
                    .unwrap_or(wgpu::TextureFormat::Bgra8Unorm)
            });
        let mut presenter = Self {
            instance,
            device: device.clone(),
            queue: queue.clone(),
            surface,
            format,
            transparent: false,
            width,
            height,
            staging: make_staging(&device, width, height),
            pixels: vec![0; (width as usize) * (height as usize)],
        };
        presenter.configure();
        Ok(presenter)
    }

    /// Sizes the swapchain and staging buffer to `width` x `height` physical pixels.
    pub(crate) fn resize(&mut self, width: u32, height: u32, _scale: f64) {
        self.width = width.max(1);
        self.height = height.max(1);
        self.pixels.clear();
        self.pixels.resize(self.width as usize * self.height as usize, 0);
        let old = std::mem::replace(&mut self.staging, make_staging(&self.device, self.width, self.height));
        self.device.destroy_buffer(old);
        self.configure();
    }

    pub(crate) fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Configures the swapchain for the current size, format and alpha mode.
    fn configure(&self) {
        let alpha = if self.transparent {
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
                view_formats: vec![self.format.add_srgb_suffix()],
                alpha_mode: alpha,
                width: self.width,
                height: self.height,
                desired_maximum_frame_latency: 2,
                present_mode: wgpu::PresentMode::AutoVsync,
            },
        );
    }

    /// Draws into the frame buffer and presents it.
    ///
    /// The second argument of `paint` is the buffer's age, `None` if unknown; it returns the
    /// painted region, `None` for all of it. Always returns `true`, even when no surface texture
    /// was available, as retrying would not help.
    pub(crate) fn frame(
        &mut self,
        paint: impl FnOnce(Canvas<'_>, Option<u32>) -> Option<Region>,
    ) -> bool {
        let surface_texture = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(texture) => texture,
            wgpu::CurrentSurfaceTexture::Suboptimal(texture) => {
                drop(texture);
                self.configure();
                return true;
            }
            wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Outdated
            | wgpu::CurrentSurfaceTexture::Lost
            | wgpu::CurrentSurfaceTexture::Validation => return true,
        };

        let (width, height) = (self.width as usize, self.height as usize);
        if self.pixels.len() != width * height {
            self.pixels.clear();
            self.pixels.resize(width * height, 0);
        }
        let _painted = paint(Canvas::new(&mut self.pixels[..], width, height, width), None);

        // Upload the CPU pixels through the staging buffer, converting 0xAARRGGBB to the
        // texture's byte order (BGRA for Bgra8Unorm).
        let bytes = self.as_bytes();
        self.queue.write_buffer(&self.staging, 0, bytes);

        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("guirs copy"),
        });
        encoder.copy_buffer_to_texture(
            wgpu::TexelCopyBufferInfo {
                buffer: &self.staging,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some((self.width as u32) * 4),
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

        self.queue.present(surface_texture);
        true
    }

    /// Converts `self.pixels` from `0xAARRGGBB` to the bytes the surface texture expects.
    ///
    /// GUIRS stores a pixel as a `u32` `0xAARRGGBB`; on a little-endian machine its bytes in
    /// memory are `[B, G, R, A]`, which is exactly the `Bgra8Unorm` order, so those surface
    /// formats need no conversion. An `Rgba8Unorm` surface wants `[R, G, B, A]`, so the red and
    /// blue bytes are swapped.
    fn as_bytes(&self) -> Vec<u8> {
        let swap_rg = matches!(
            self.format,
            wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Rgba8UnormSrgb
        );
        let mut out = Vec::with_capacity(self.pixels.len() * 4);
        for &px in &self.pixels {
            // `px` is 0xAARRGGBB; its bytes are A, R, G, B from the most significant.
            let a = (px >> 24) as u8;
            let r = (px >> 16) as u8;
            let g = (px >> 8) as u8;
            let b = px as u8;
            if swap_rg {
                out.extend_from_slice(&[r, g, b, a]);
            } else {
                out.extend_from_slice(&[b, g, r, a]);
            }
        }
        out
    }

    /// When to release idle resources; `None` if never presented. The GPU holds its own memory.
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

    /// Whether to keep the last frame. The GPU swapchain keeps it; true when not lost.
    ///
    /// Mirrors `soft::Presenter::retains`, whose `app_frame` argument exists only on Windows.
    #[cfg(windows)]
    pub(crate) fn retains(&self, _app_frame: bool) -> bool {
        true
    }

    #[cfg(not(windows))]
    pub(crate) fn retains(&self) -> bool {
        true
    }

    /// Shows the alpha of the frames, which are premultiplied. The GPU composites alpha natively,
    /// so this always succeeds; returns whether frames keep per-pixel alpha.
    pub(crate) fn set_transparent(&mut self, transparent: bool) -> bool {
        if transparent != self.transparent {
            self.transparent = transparent;
            self.configure();
        }
        transparent
    }

    /// Nothing to restore; the swapchain recreates itself when lost.
    pub(crate) fn restore(&mut self) {}

    /// Returns whether the next frame must be whole; false, as the GPU keeps the last frame.
    pub(crate) fn set_occluded(&mut self, _occluded: bool) -> bool {
        false
    }
}

/// A staging buffer of `width * height * 4` bytes, for copying CPU pixels into a texture.
fn make_staging(device: &wgpu::Device, width: u32, height: u32) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("guirs staging"),
        size: (width as u64) * (height as u64) * 4,
        usage: wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

