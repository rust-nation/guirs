//! What the shapes of the controls share.

use guirs_render::Color;

use crate::paint::Ink;

/// The edge of a checkbox or radio: stronger under the pointer, then the accent as it fills.
pub(super) fn choice_edge(theme: &Ink, on: f32, hover: f32) -> Color {
    let off = theme.border_strong.mix(theme.muted_foreground, 0.5 * hover);
    off.mix(theme.accent.mix(theme.accent_hover, hover), on)
}
