//! Widget gallery in one window.

#[path = "common/gallery.rs"]
mod gallery;

use guirs::{Locale, Options};

fn main() -> Result<(), guirs::Error> {
    let options = Options::new("GUIRS Gallery")
        .size(1040, 720)
        .min_size(360, 320)
        .locale(Locale::zh_cn());
    guirs::run(options, gallery::Gallery::new())
}
