//! Widget catalog, one widget per row.

#[path = "common/catalog.rs"]
mod catalog;

use guirs::{Locale, Options};

fn main() -> Result<(), guirs::Error> {
    let options = Options::new("GUIRS Catalog")
        .size(900, 760)
        .min_size(480, 320)
        .locale(Locale::zh_cn());
    guirs::run(options, catalog::Catalog::new())
}
