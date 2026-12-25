//! Every built-in icon in a searchable grid; clicking one copies its name.

#[path = "common/icons.rs"]
mod icons;

use guirs::Options;

fn main() -> Result<(), guirs::Error> {
    let options = Options::new("GUIRS Icons").size(880, 640).min_size(360, 320);
    guirs::run(options, icons::Icons::new())
}
