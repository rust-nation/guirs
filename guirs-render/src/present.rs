//! Presentation of finished frames to the window.

/// Which presentation backend a desktop window should use.
///
/// The CPU renderer always draws frames; this chooses how finished frames are presented.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RenderBackend {
    /// Use GPU presentation (`wgpu`) when the `gpu` feature is enabled and a compatible adapter is
    /// available; otherwise fall back to CPU (`softbuffer`).
    #[default]
    Auto,
    /// Always use CPU software presentation (`softbuffer`).
    Cpu,
    /// Prefer GPU presentation (`wgpu`) when the `gpu` feature is enabled, falling back to CPU
    /// (`softbuffer`) if unavailable.
    Gpu,
}

#[cfg(target_os = "android")]
mod android;
#[cfg(target_vendor = "apple")]
mod apple;
#[cfg(windows)]
mod layered;
#[cfg(not(any(target_vendor = "apple", target_os = "android", target_arch = "wasm32")))]
mod soft;
#[cfg(target_os = "linux")]
mod wayland;
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(all(
    feature = "gpu",
    not(any(target_vendor = "apple", target_os = "android", target_arch = "wasm32"))
))]
mod wgpu;

#[cfg(target_os = "android")]
pub(crate) use android::Presenter;
#[cfg(target_vendor = "apple")]
pub(crate) use apple::Presenter;

/// Size of the presentation buffer in physical pixels.
///
/// iOS uses the whole screen, as `inner_size` is only the safe area; the UI handles the insets.
pub(crate) fn surface_size(window: &winit::window::Window) -> winit::dpi::PhysicalSize<u32> {
    #[cfg(target_arch = "wasm32")]
    if let Some(size) = web::surface_size(window) {
        return size;
    }
    if cfg!(target_os = "ios") {
        window.outer_size()
    } else {
        window.inner_size()
    }
}

/// The presenter for a desktop window: tries `wgpu` when the `gpu` feature is enabled, falling
/// back to `softbuffer` when no compatible GPU adapter or surface can be created.
#[cfg(all(
    feature = "gpu",
    not(any(target_vendor = "apple", target_os = "android", target_arch = "wasm32"))
))]
pub(crate) struct Presenter {
    inner: PresenterKind,
}

#[cfg(all(
    feature = "gpu",
    not(any(target_vendor = "apple", target_os = "android", target_arch = "wasm32"))
))]
enum PresenterKind {
    Gpu(wgpu::Presenter),
    Soft(soft::Presenter),
}

#[cfg(all(
    feature = "gpu",
    not(any(target_vendor = "apple", target_os = "android", target_arch = "wasm32"))
))]
impl Presenter {
    pub(crate) fn new_with_backend(
        window: &std::sync::Arc<winit::window::Window>,
        backend: RenderBackend,
    ) -> Result<Self, String> {
        if backend == RenderBackend::Cpu {
            return Ok(Self {
                inner: PresenterKind::Soft(soft::Presenter::new(window)?),
            });
        }
        match wgpu::Presenter::new(window) {
            Ok(presenter) => Ok(Self {
                inner: PresenterKind::Gpu(presenter),
            }),
            Err(_) => Ok(Self {
                inner: PresenterKind::Soft(soft::Presenter::new(window)?),
            }),
        }
    }

    pub(crate) fn resize(&mut self, width: u32, height: u32, scale: f64) {
        match &mut self.inner {
            PresenterKind::Gpu(p) => p.resize(width, height, scale),
            PresenterKind::Soft(p) => p.resize(width, height, scale),
        }
    }

    pub(crate) fn size(&self) -> (u32, u32) {
        match &self.inner {
            PresenterKind::Gpu(p) => p.size(),
            PresenterKind::Soft(p) => p.size(),
        }
    }

    pub(crate) fn frame(
        &mut self,
        paint: impl FnOnce(
            crate::draw::canvas::Canvas<'_>,
            Option<u32>,
        ) -> Option<crate::region::Region>,
    ) -> bool {
        match &mut self.inner {
            PresenterKind::Gpu(p) => p.frame(paint),
            PresenterKind::Soft(p) => p.frame(paint),
        }
    }

    pub(crate) fn purgeable_at(&self) -> Option<crate::Instant> {
        match &self.inner {
            PresenterKind::Gpu(p) => p.purgeable_at(),
            PresenterKind::Soft(p) => p.purgeable_at(),
        }
    }

    pub(crate) fn make_idle_purgeable(&mut self) {
        match &mut self.inner {
            PresenterKind::Gpu(p) => p.make_idle_purgeable(),
            PresenterKind::Soft(p) => p.make_idle_purgeable(),
        }
    }

    pub(crate) fn set_foreground(&mut self, foreground: bool) {
        match &mut self.inner {
            PresenterKind::Gpu(p) => p.set_foreground(foreground),
            PresenterKind::Soft(p) => p.set_foreground(foreground),
        }
    }

    pub(crate) fn take_reclaimed(&mut self) -> u32 {
        match &mut self.inner {
            PresenterKind::Gpu(p) => p.take_reclaimed(),
            PresenterKind::Soft(p) => p.take_reclaimed(),
        }
    }

    pub(crate) fn retains(&self, #[cfg(windows)] app_frame: bool) -> bool {
        match &self.inner {
            PresenterKind::Gpu(p) => p.retains(
                #[cfg(windows)]
                app_frame,
            ),
            PresenterKind::Soft(p) => p.retains(
                #[cfg(windows)]
                app_frame,
            ),
        }
    }

    pub(crate) fn set_transparent(&mut self, transparent: bool) -> bool {
        match &mut self.inner {
            PresenterKind::Gpu(p) => p.set_transparent(transparent),
            PresenterKind::Soft(p) => p.set_transparent(transparent),
        }
    }

    pub(crate) fn restore(&mut self) {
        match &mut self.inner {
            PresenterKind::Gpu(p) => p.restore(),
            PresenterKind::Soft(p) => p.restore(),
        }
    }

    pub(crate) fn set_occluded(&mut self, occluded: bool) -> bool {
        match &mut self.inner {
            PresenterKind::Gpu(p) => p.set_occluded(occluded),
            PresenterKind::Soft(p) => p.set_occluded(occluded),
        }
    }
}

#[cfg(all(
    not(feature = "gpu"),
    not(any(target_vendor = "apple", target_os = "android", target_arch = "wasm32"))
))]
pub(crate) use soft::Presenter;
#[cfg(all(
    not(feature = "gpu"),
    not(any(target_vendor = "apple", target_os = "android", target_arch = "wasm32"))
))]
impl Presenter {
    pub(crate) fn new_with_backend(
        window: &std::sync::Arc<winit::window::Window>,
        _backend: RenderBackend,
    ) -> Result<Self, String> {
        Self::new(window)
    }
}
#[cfg(any(target_vendor = "apple", target_os = "android", target_arch = "wasm32"))]
impl Presenter {
    pub(crate) fn new_with_backend(
        window: &std::sync::Arc<winit::window::Window>,
        _backend: RenderBackend,
    ) -> Result<Self, String> {
        Self::new(window)
    }
}
#[cfg(target_arch = "wasm32")]
pub(crate) use web::Presenter;
