//! Runs the gallery on Android and iOS. The projects beside this crate package it: `android/`
//! with Gradle, `ios/` with Xcode. Empty on other platforms.
#![cfg(any(target_os = "android", target_os = "ios"))]

#[path = "../../guirs/examples/common/gallery.rs"]
mod gallery;

use guirs::Options;

fn options() -> Options {
    Options::new("GUIRS Gallery")
}

/// Called by the system once the activity exists.
#[cfg(target_os = "android")]
#[allow(unsafe_code)] // The entry point is exported by name.
#[unsafe(no_mangle)]
fn android_main(android: guirs::AndroidApp) {
    if let Err(error) = guirs::run(android, options(), gallery::Gallery::new()) {
        eprintln!("guirs: {error}");
    }
}

/// Called by `main` in `ios/main.c`; returns only if the app cannot start.
#[cfg(target_os = "ios")]
#[allow(unsafe_code)] // The entry point is exported by name.
#[unsafe(no_mangle)]
extern "C" fn guirs_gallery_main() {
    if let Err(error) = guirs::run(options(), gallery::Gallery::new()) {
        eprintln!("guirs: {error}");
    }
}
