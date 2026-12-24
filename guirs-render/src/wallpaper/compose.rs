//! The map from canvas pixels to image pixels, kept between frames and rebuilt only when the
//! canvas size or the scale changes.

use crate::draw::canvas::IRect;

use super::{Map, Wallpaper};

#[cfg(test)]
mod tests;

/// Where each canvas column and row reads from in the image, and how far the image reaches.
///
/// A window that keeps its size and scale reuses one map for as long as it lives: computing it
/// walks every column and every row.
#[derive(Debug)]
pub(crate) struct Compose {
    map: Map,
    /// The image area, and the scale it was mapped at.
    span: (IRect, f32),
}

impl Compose {
    pub(crate) fn new() -> Compose {
        Compose {
            map: (Vec::new(), Vec::new()),
            span: (IRect::new(0, 0, 0, 0), 0.0),
        }
    }

    /// Maps `wallpaper` onto a canvas of `size` at `scale`, again only if either changed since the
    /// last call, or if the image itself did.
    pub(crate) fn ensure(&mut self, wallpaper: &Wallpaper, size: (usize, usize), scale: f32) {
        let mapped = (self.map.0.len(), self.map.1.len());
        if mapped != size || self.span.1 != scale {
            let wall = wallpaper.map(size, scale, &mut self.map);
            self.span = (wall, scale);
        }
    }

    /// The columns and rows of the image each canvas column and row reads, and the image area.
    pub(crate) fn maps(&self) -> (&[u32], &[u32], IRect) {
        (&self.map.0, &self.map.1, self.span.0)
    }

    /// Forgets the map, as when the image is replaced or a buffer is dropped.
    pub(crate) fn clear(&mut self) {
        self.map.0.clear();
        self.map.1.clear();
        self.span = (IRect::new(0, 0, 0, 0), 0.0);
    }
}
