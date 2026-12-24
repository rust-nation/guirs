//! The application trait and the entry point.
//!
//! [`App`] declares one frame of the interface; [`run`], [`run_in_background`] and the Android
//! `run` drive the event loop. Both live in [`crate::app`] and are re-exported here.

#[cfg(target_os = "android")]
pub use crate::app::AndroidApp;
pub use crate::app::{App, AppControl, Appearance, Error, Options, TextScale, Waker, run};
#[cfg(not(any(target_os = "android", target_os = "ios", target_arch = "wasm32")))]
pub use crate::app::run_in_background;