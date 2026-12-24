//! A rule: one side of a box drawn whole physical pixels thick.

use std::hash::{Hash, Hasher};

use guirs_render::Rect;

use crate::paint::line_width;

/// Its tag in the damage hash.
const TAG: u8 = 10;

/// Where the rule is drawn: its box, snapped to whole physical pixels and made as thick as the
/// line it stands for.
pub(crate) fn drawn(rect: Rect, scale: f32) -> Rect {
    let mut line = crate::paint::snap(rect, scale);
    if rect.w > rect.h {
        line.h = line_width(rect.h, scale);
    } else {
        line.w = line_width(rect.w, scale);
    }
    line
}

/// A rule has nothing of its own to draw: the box decoration around it is the line.
pub(crate) fn hash(h: &mut impl Hasher) {
    TAG.hash(h);
}
