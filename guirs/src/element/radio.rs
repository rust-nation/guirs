//! A radio: a circle that fills and shows a dot as `on` fades in.

use std::hash::Hasher;

use guirs_render::{Frame, Rect};

use crate::element::hash_tagged;
use crate::element::shape::choice_edge;
use crate::paint::Ink;

/// Its tag in the damage hash.
const TAG: u8 = 8;

/// `on` (0–1) fades in the fill and the dot; `hover` warms the edge.
pub(crate) fn paint(
    frame: &mut Frame<'_>,
    theme: &Ink,
    rect: Rect,
    clip: Rect,
    on: f32,
    hover: f32,
) {
    let r = rect.h / 2.0;
    frame.rect_clipped(rect, r, choice_edge(theme, on, hover), clip);
    let fill = theme.surface.mix(theme.accent.mix(theme.accent_hover, hover), on);
    frame.rect_clipped(rect.inset(1.0, 1.0), r - 1.0, fill, clip);
    if on > 0.0 {
        let d = rect.h * 0.38 * on;
        let dot = Rect::new(
            rect.x + (rect.w - d) / 2.0,
            rect.y + (rect.h - d) / 2.0,
            d,
            d,
        );
        frame.rect_clipped(dot, d / 2.0, theme.accent_foreground, clip);
    }
}

pub(crate) fn hash(h: &mut impl Hasher, (on, hover): (f32, f32)) {
    hash_tagged(TAG, &[on, hover], h);
}
