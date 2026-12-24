//! The framework's public face.
//!
//! The types an application builds with - [`App`], [`Ui`], [`Options`], [`AppControl`],
//! [`Waker`], [`Error`], [`Appearance`], [`TextScale`], [`run`] and the widgets - are defined
//! in [`crate::app`] and [`crate::ui`]. This module gathers them under one name, so that
//! `guirs::framework::App` and `guirs::App` are the same type.

pub mod app;
pub mod control;
pub mod error;
pub mod options;
pub mod ui;
pub mod waker;

