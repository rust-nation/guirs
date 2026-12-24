//! A switch: a track whose knob moves and whose fill blends as `on` fades in.

use std::hash::Hasher;

use guirs_render::{Color, Frame, Rect};

use crate::element::hash_tagged;
use crate::paint::Ink;

/// Its tag in the damage hash.
const TAG: u8 = 6;

/// How far the knob's shadow reaches past the track.
pub(crate) const REACH: f32 = 2.0;

/// `on` (0–1) moves the knob and blends the track; `press` (0–1) widens the knob.
pub(crate) fn paint(
    frame: &mut Frame<'_>,
    theme: &Ink,
    rect: Rect,
    clip: Rect,
    (on, hover, press): (f32, f32, f32),
) {
    let off = theme.border_strong.mix(theme.muted_foreground, 0.3 * hover);
    let track = off.mix(theme.accent.mix(theme.accent_hover, hover), on);
    frame.rect_clipped(rect, rect.h / 2.0, track, clip);
    let d = rect.h - 4.0;
    let w = d + 4.0 * press;
    let knob = Rect::new(rect.x + 2.0 + on * (rect.w - 4.0 - w), rect.y + 2.0, w, d);
    frame.within(clip, |f| {
        f.shadow(knob, d / 2.0, 2.0, 1.0, Color::hex(0).alpha(0.18), None)
    });
    let color = Color::hex(0xffffff).mix(theme.accent_foreground, on);
    frame.rect_clipped(knob, d / 2.0, color, clip);
}

pub(crate) fn hash(h: &mut impl Hasher, (on, hover, press): (f32, f32, f32)) {
    hash_tagged(TAG, &[on, hover, press], h);
}
