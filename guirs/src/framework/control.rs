//! Application control, for [`App::update`](crate::app::App::update).
//!
//! [`AppControl`] opens, closes and hides windows and quits, from where no window is being
//! built. The type lives in [`crate::app`] and is re-exported here.

pub use crate::app::AppControl;