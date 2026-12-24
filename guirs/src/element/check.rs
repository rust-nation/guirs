//! A checkbox: a rounded box that fills and shows a mark as `checked` fades in, a dash while
//! `mixed`.

use std::hash::Hasher;

use guirs_render::{Frame, Rect, Stroke};

use crate::element::hash_tagged;
use crate::element::shape::choice_edge;
use crate::paint::Ink;

/// Its tag in the damage hash.
const TAG: u8 = 3;

/// `checked` and `mixed` (0–1) fade in the fill, the mark and the dash; `hover` (0–1) warms
/// them.
pub(crate) fn paint(
    frame: &mut Frame<'_>,
    theme: &Ink,
    rect: Rect,
    clip: Rect,
    (checked, mixed, hover): (f32, f32, f32),
) {
    let r = theme.radius_sm;
    frame.rect_clipped(rect, r, choice_edge(theme, checked, hover), clip);
    let fill = theme.accent.mix(theme.accent_hover, hover);
    frame.rect_clipped(
        rect.inset(1.0, 1.0),
        r - 1.0,
        theme.surface.mix(fill, checked),
        clip,
    );
    if checked > 0.0 {
        let (x, y, w, h) = (rect.x, rect.y, rect.w, rect.h);
        let mark = [
            Stroke::Line(x + 0.27 * w, y + 0.52 * h, x + 0.44 * w, y + 0.69 * h),
            Stroke::Line(x + 0.44 * w, y + 0.69 * h, x + 0.74 * w, y + 0.33 * h),
        ];
        let ink = theme.accent_foreground;
        if mixed < 1.0 {
            frame.stroke(&mark, 1.8, ink.alpha(checked * (1.0 - mixed)), clip);
        }
        if mixed > 0.0 {
            let dash = [Stroke::Line(
                x + 0.28 * w,
                y + 0.5 * h,
                x + 0.72 * w,
                y + 0.5 * h,
            )];
            frame.stroke(&dash, 1.8, ink.alpha(checked * mixed), clip);
        }
    }
}

pub(crate) fn hash(h: &mut impl Hasher, (checked, mixed, hover): (f32, f32, f32)) {
    hash_tagged(TAG, &[checked, mixed, hover], h);
}
