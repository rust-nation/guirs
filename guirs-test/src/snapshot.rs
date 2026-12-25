//! Reference images: what a frame drew, compared with a PNG file kept beside the tests.

use std::path::{Path, PathBuf};

use guirs::{Rect, Snapshot};
use guirs_render::png;

/// The variable that records what was drawn as the reference.
const UPDATE: &str = "GUIRS_UPDATE_SNAPSHOTS";

/// Comparison settings for [`Harness::assert_snapshot_with`](crate::Harness::assert_snapshot_with)
/// and [`Harness::assert_region_snapshot`](crate::Harness::assert_region_snapshot).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SnapshotOptions {
    /// Maximum allowed per-channel RGB difference before a pixel counts as differing (`0` = exact).
    pub channel_threshold: u8,
    /// Maximum allowed number of differing pixels before the assertion fails.
    pub max_diff_pixels: usize,
    /// Maximum allowed fraction (`0.0..=1.0`) of differing pixels before the assertion fails.
    pub max_diff_ratio: f32,
}

impl SnapshotOptions {
    /// Requires every pixel to match exactly (the default).
    #[must_use]
    pub const fn exact() -> Self {
        Self {
            channel_threshold: 0,
            max_diff_pixels: 0,
            max_diff_ratio: 0.0,
        }
    }

    /// Sets the maximum allowed per-channel difference before a pixel counts as differing.
    #[must_use]
    pub const fn channel_threshold(mut self, threshold: u8) -> Self {
        self.channel_threshold = threshold;
        self
    }

    /// Sets the maximum allowed number of differing pixels.
    #[must_use]
    pub const fn max_diff_pixels(mut self, pixels: usize) -> Self {
        self.max_diff_pixels = pixels;
        self
    }

    /// Sets the maximum allowed fraction (`0.0..=1.0`) of differing pixels.
    #[must_use]
    pub const fn max_diff_ratio(mut self, ratio: f32) -> Self {
        self.max_diff_ratio = ratio;
        self
    }
}

/// The reference image `name` of the package under test, among those of this system.
pub(crate) fn reference(name: &str) -> PathBuf {
    // Cargo sets it for the tests it runs, and runs them in that directory.
    let package = std::env::var_os("CARGO_MANIFEST_DIR").map_or_else(PathBuf::new, PathBuf::from);
    let system = std::env::consts::OS;
    package.join(format!("tests/snapshots/{system}/{name}.png"))
}

/// Whether what is drawn is to be recorded, not compared.
pub(crate) fn records() -> bool {
    std::env::var_os(UPDATE).is_some_and(|value| !value.is_empty() && value != "0")
}

/// The pixels of `image` as opaque RGBA, the form they are kept in.
pub(crate) fn rgba(image: &Snapshot) -> Vec<u8> {
    let pixel = |&p: &u32| [(p >> 16) as u8, (p >> 8) as u8, p as u8, 0xff];
    image.pixels.iter().flat_map(pixel).collect()
}

/// Crops `image` to `rect` (in logical pixels at `scale`) and returns `(width, height, rgba)`.
pub(crate) fn crop_rgba(image: &Snapshot, rect: Rect, scale: f32) -> (u32, u32, Vec<u8>) {
    let x0 = (rect.x * scale).floor().max(0.0) as u32;
    let y0 = (rect.y * scale).floor().max(0.0) as u32;
    let x1 = ((rect.x + rect.w) * scale).ceil().max(0.0) as u32;
    let y1 = ((rect.y + rect.h) * scale).ceil().max(0.0) as u32;
    let x0 = x0.min(image.width);
    let y0 = y0.min(image.height);
    let x1 = x1.min(image.width).max(x0);
    let y1 = y1.min(image.height).max(y0);
    let (w, h) = (x1 - x0, y1 - y0);
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for y in y0..y1 {
        let row = y as usize * image.width as usize;
        for x in x0..x1 {
            let p = image.pixels[row + x as usize];
            out.extend([(p >> 16) as u8, (p >> 8) as u8, p as u8, 0xff]);
        }
    }
    (w, h, out)
}

/// Writes an RGBA buffer as a PNG file to `path`.
pub(crate) fn save(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), String> {
    write(path, &png::encode(width, height, rgba))
}

/// Compares the `width` × `height` pixels in `rgba` with the image at `reference` using `options`,
/// or with `record` writes them there. When they differ beyond `options`, or there is no
/// reference, what was drawn is left beside it as `.new.png`, with the differing pixels marked in
/// `.diff.png`.
///
/// # Errors
///
/// Says what differs, or which file could not be read or written.
pub(crate) fn check(
    reference: &Path,
    width: u32,
    height: u32,
    rgba: &[u8],
    record: bool,
    options: &SnapshotOptions,
) -> Result<(), String> {
    let (new, diff) = (
        reference.with_extension("new.png"),
        reference.with_extension("diff.png"),
    );
    let shown = reference.display();
    if record {
        write(reference, &png::encode(width, height, rgba))?;
        clear(&[&new, &diff]);
        return Ok(());
    }
    let Ok(file) = std::fs::read(reference) else {
        write(&new, &png::encode(width, height, rgba))?;
        clear(&[&diff]);
        return Err(format!(
            "there is no reference image {shown}. What was drawn is in {}: if it is right, run \
             the test with {UPDATE}=1 to record it",
            new.display()
        ));
    };
    let (w, h, old) = png::decode(&file, usize::MAX)
        .map_err(|problem| format!("the reference image {shown} cannot be read: {problem}"))?;
    if (w, h) == (width, height) && old == rgba {
        clear(&[&new, &diff]);
        return Ok(());
    }
    if (w, h) == (width, height) {
        let (marked, count, first, max_delta) = mark(&old, rgba, options.channel_threshold);
        let total = (width as usize * height as usize).max(1);
        let ratio = count as f32 / total as f32;
        if count <= options.max_diff_pixels
            || (options.max_diff_ratio > 0.0 && ratio <= options.max_diff_ratio)
        {
            clear(&[&new, &diff]);
            return Ok(());
        }
        write(&new, &png::encode(width, height, rgba))?;
        write(&diff, &png::encode(width, height, &marked))?;
        let at = (first % width as usize, first / width as usize);
        let percent = ratio * 100.0;
        let what = format!(
            "{count} of {total} pixels ({percent:.2}%, max delta {max_delta}) differ, the first \
             at {at:?}, and are marked in {}",
            diff.display()
        );
        return Err(format!(
            "what was drawn differs from the reference image {shown}: {what}. What was drawn is \
             in {}: if the change is meant, run the test with {UPDATE}=1 to record it",
            new.display()
        ));
    }
    write(&new, &png::encode(width, height, rgba))?;
    clear(&[&diff]);
    let what = format!("it is {width} × {height} pixels and the reference {w} × {h}");
    Err(format!(
        "what was drawn differs from the reference image {shown}: {what}. What was drawn is in \
         {}: if the change is meant, run the test with {UPDATE}=1 to record it",
        new.display()
    ))
}

/// The `new` pixels faded, with those that differ from `old` by more than `threshold` in red;
/// how many differ, the index of the first, and the maximum per-channel delta observed.
fn mark(old: &[u8], new: &[u8], threshold: u8) -> (Vec<u8>, usize, usize, u8) {
    let (mut marked, mut count, mut first, mut max_delta) =
        (Vec::with_capacity(new.len()), 0, 0, 0u8);
    let pixels = old.as_chunks::<4>().0.iter().zip(new.as_chunks::<4>().0);
    for (i, (old, new)) in pixels.enumerate() {
        let delta = old[0]
            .abs_diff(new[0])
            .max(old[1].abs_diff(new[1]))
            .max(old[2].abs_diff(new[2]))
            .max(old[3].abs_diff(new[3]));
        if delta > max_delta {
            max_delta = delta;
        }
        if delta <= threshold {
            let fade = |c: u8| c + (255 - c) / 4 * 3;
            marked.extend([fade(new[0]), fade(new[1]), fade(new[2]), 255]);
        } else {
            marked.extend([255, 0, 0, 255]);
            if count == 0 {
                first = i;
            }
            count += 1;
        }
    }
    (marked, count, first, max_delta)
}

fn write(path: &Path, png: &[u8]) -> Result<(), String> {
    let parent = path.parent().unwrap_or(Path::new(""));
    std::fs::create_dir_all(parent)
        .and_then(|()| std::fs::write(path, png))
        .map_err(|problem| format!("{} cannot be written: {problem}", path.display()))
}

/// Removes what an earlier failure left.
fn clear(paths: &[&Path]) {
    for path in paths {
        let _ = std::fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests;
