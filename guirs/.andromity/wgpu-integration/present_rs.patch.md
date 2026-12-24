# Changes to `guirs-render/src/present.rs`

Replace the whole file with this. The only additions are the `gpu`-feature module declaration
and the selection logic that tries the wgpu presenter first and falls back to `softbuffer`.

```rust
//! Presentation of finished frames to the window.

#[cfg(target_os = "android")]
mod android;
#[cfg(target_vendor = "apple")]
mod apple;
#[cfg(feature = "gpu")]
mod wgpu;
#[cfg(windows)]
mod layered;
#[cfg(not(any(target_vendor = "apple", target_os = "android", target_arch = "wasm32")))]
mod soft;
#[cfg(target_os = "linux")]
mod wayland;
#[cfg(target_arch = "wasm32")]
mod web;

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

/// The presenter for a desktop window: the wgpu one when the `gpu` feature is on and a GPU
/// adapter is available, else the software one.
#[cfg(not(any(target_vendor = "apple", target_os = "android", target_arch = "wasm32")))]
pub(crate) use soft::Presenter as SoftPresenter;

#[cfg(not(any(target_vendor = "apple", target_os = "android", target_arch = "wasm32")))]
pub(crate) struct Presenter {
    inner: PresenterKind,
}

#[cfg(not(any(target_vendor = "apple", target_os = "android", target_arch = "wasm32")))]
enum PresenterKind {
    #[cfg(feature = "gpu")]
    Gpu(wgpu::Presenter),
    Soft(soft::Presenter),
}

#[cfg(not(any(target_vendor = "apple", target_os = "android", target_arch = "wasm32")))]
impl Presenter {
    /// Tries the wgpu presenter first when the `gpu` feature is on, falling back to the software
    /// one when no GPU adapter is available.
    pub(crate) fn new(window: &std::sync::Arc<winit::window::Window>) -> Result<Self, String> {
        #[cfg(feature = "gpu")]
        {
            return match wgpu::Presenter::new(window) {
                Ok(presenter) => Ok(Self {
                    inner: PresenterKind::Gpu(presenter),
                }),
                Err(_) => Ok(Self {
                    inner: PresenterKind::Soft(soft::Presenter::new(window)?),
                }),
            };
        }
        #[cfg(not(feature = "gpu"))]
        Ok(Self {
            inner: PresenterKind::Soft(soft::Presenter::new(window)?),
        })
    }

    pub(crate) fn resize(&mut self, width: u32, height: u32, scale: f64) {
        match &mut self.inner {
            #[cfg(feature = "gpu")]
            PresenterKind::Gpu(p) => p.resize(width, height, scale),
            PresenterKind::Soft(p) => p.resize(width, height, scale),
        }
    }

    pub(crate) fn size(&self) -> (u32, u32) {
        match &self.inner {
            #[cfg(feature = "gpu")]
            PresenterKind::Gpu(p) => p.size(),
            PresenterKind::Soft(p) => p.size(),
        }
    }

    pub(crate) fn frame(
        &mut self,
        paint: impl FnOnce(crate::draw::canvas::Canvas<'_>, Option<u32>) -> Option<crate::region::Region>,
    ) -> bool {
        match &mut self.inner {
            #[cfg(feature = "gpu")]
            PresenterKind::Gpu(p) => p.frame(paint),
            PresenterKind::Soft(p) => p.frame(paint),
        }
    }

    pub(crate) fn purgeable_at(&self) -> Option<crate::Instant> {
        match &self.inner {
            #[cfg(feature = "gpu")]
            PresenterKind::Gpu(p) => p.purgeable_at(),
            PresenterKind::Soft(p) => p.purgeable_at(),
        }
    }

    pub(crate) fn make_idle_purgeable(&mut self) {
        match &mut self.inner {
            #[cfg(feature = "gpu")]
            PresenterKind::Gpu(p) => p.make_idle_purgeable(),
            PresenterKind::Soft(p) => p.make_idle_purgeable(),
        }
    }

    pub(crate) fn set_foreground(&mut self, foreground: bool) {
        match &mut self.inner {
            #[cfg(feature = "gpu")]
            PresenterKind::Gpu(p) => p.set_foreground(foreground),
            PresenterKind::Soft(p) => p.set_foreground(foreground),
        }
    }

    pub(crate) fn take_reclaimed(&mut self) -> u32 {
        match &mut self.inner {
            #[cfg(feature = "gpu")]
            PresenterKind::Gpu(p) => p.take_reclaimed(),
            PresenterKind::Soft(p) => p.take_reclaimed(),
        }
    }

    // Mirrors `soft::Presenter::retains`, whose `app_frame` argument exists only on Windows.
    #[cfg(windows)]
    pub(crate) fn retains(&self, app_frame: bool) -> bool {
        match &self.inner {
            #[cfg(feature = "gpu")]
            PresenterKind::Gpu(p) => p.retains(app_frame),
            PresenterKind::Soft(p) => p.retains(app_frame),
        }
    }

    #[cfg(not(windows))]
    pub(crate) fn retains(&self) -> bool {
        match &self.inner {
            #[cfg(feature = "gpu")]
            PresenterKind::Gpu(p) => p.retains(),
            PresenterKind::Soft(p) => p.retains(),
        }
    }

    pub(crate) fn set_transparent(&mut self, transparent: bool) -> bool {
        match &mut self.inner {
            #[cfg(feature = "gpu")]
            PresenterKind::Gpu(p) => p.set_transparent(transparent),
            PresenterKind::Soft(p) => p.set_transparent(transparent),
        }
    }

    pub(crate) fn restore(&mut self) {
        match &mut self.inner {
            #[cfg(feature = "gpu")]
            PresenterKind::Gpu(p) => p.restore(),
            PresenterKind::Soft(p) => p.restore(),
        }
    }

    pub(crate) fn set_occluded(&mut self, occluded: bool) -> bool {
        match &mut self.inner {
            #[cfg(feature = "gpu")]
            PresenterKind::Gpu(p) => p.set_occluded(occluded),
            PresenterKind::Soft(p) => p.set_occluded(occluded),
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) use web::Presenter;
```

## Note on `retains` and the `app_frame` parameter

`soft::Presenter::retains` takes `app_frame: bool` only on Windows
(`#[cfg(windows)] app_frame: bool`), and `renderer.rs` calls it as
`presenter.retains(# [cfg(windows)] _app_frame)` — no argument on other platforms. The
wrapper above mirrors that exactly with two `#[cfg]` variants. The wgpu `Presenter::retains`
in `present_wgpu.rs` is written to take no argument; on Windows you must give it the
`app_frame` parameter too (change its signature to `#[cfg(windows)] app_frame: bool` and
ignore it, or accept `()`). Verify against `soft.rs` when applying.