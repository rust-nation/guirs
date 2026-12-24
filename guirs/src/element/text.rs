//! A line of text: one line centred in its box, or the wrapped lines of a paragraph, with the
//! selected part on its band.

use std::hash::{Hash, Hasher};

use guirs_render::{Frame, Rect};

use crate::context::damage::{hash_color, hash_font};
use crate::element::{Content, Tables, rule};
use crate::paint::{Ink, baseline_of, spans};

/// Its tag in the damage hash.
const TAG: u8 = 1;

pub(crate) fn paint(
    frame: &mut Frame<'_>,
    tables: &Tables<'_>,
    theme: &Ink,
    content: &Content,
    inner: Rect,
    clip: Rect,
) {
    let Content::Text {
        text,
        font,
        color,
        decorations,
        lines,
        ellipsis,
        metrics,
        align,
        selection,
        ..
    } = content
    else {
        return;
    };
    let face = *font;
    let whole = &tables.strings[text.start as usize..text.end as usize];
    let mut paragraphs = crate::wrap::Paragraphs::new(whole);
    let mut dir_of = |a: u32| paragraphs.dir((a - text.start) as usize);
    let selected = (text.start + selection.start, text.start + selection.end);
    let m = frame.metrics(face);
    let line = metrics.line;
    let highlight = |frame: &mut Frame<'_>, (a, s): (u32, &str), dir, x: f32, top: f32| {
        let lo = selected.0.max(a) as usize - a as usize;
        let hi = (selected.1.min(a + s.len() as u32)).saturating_sub(a) as usize;
        if lo < hi {
            let (bands, n) = spans(frame, face, s, dir, lo..hi);
            for &(x1, x2) in &bands[..n] {
                let band = Rect::new(x + x1, top, x2 - x1, line);
                frame.rect_clipped(band, 0.0, theme.selection, clip);
            }
        }
    };
    let strings = tables.strings;
    let mut draw = |frame: &mut Frame<'_>, (a, b): (u32, u32), top, baseline, ends| {
        let s = &strings[a as usize..b as usize];
        let dir = dir_of(a);
        let (left, text_left) =
            crate::wrap::label_offsets(*align, inner.w, dir, ends, face, s, |font, text, dir| {
                match dir {
                    Some(dir) => frame.measure_line(font, text, dir),
                    None => frame.measure(font, text),
                }
            });
        let text_left = inner.x + text_left;
        let ell = crate::wrap::ELLIPSIS;
        if ends && dir.is_rtl() {
            frame.text(face, (inner.x + left, baseline), ell, *color, clip);
        }
        highlight(frame, (a, s), dir, text_left, top);
        let end = frame.text_line(face, (text_left, baseline), s, dir, *color, clip);
        if ends && !dir.is_rtl() {
            frame.text(face, (end, baseline), ell, *color, clip);
        }
        draw_decorations(
            frame,
            decorations,
            *color,
            face,
            (text_left, baseline),
            s,
            dir,
            m,
            clip,
        );
    };
    let lines = &tables.lines[lines.start as usize..lines.end as usize];
    if lines.len() <= 1 {
        let top = inner.y + (inner.h - line) / 2.0;
        let baseline = baseline_of(frame, top, &m, line);
        let first = lines.first().copied().unwrap_or((text.start, text.end));
        draw(frame, first, top, baseline, *ellipsis);
    } else {
        let advance = metrics.advance;
        let mut baseline = baseline_of(frame, inner.y, &m, line);
        for (i, &bytes) in lines.iter().enumerate() {
            let top = inner.y + i as f32 * advance;
            draw(
                frame,
                bytes,
                top,
                baseline,
                *ellipsis && i + 1 == lines.len(),
            );
            baseline += advance;
        }
    }
}

/// Draws the text's lines over its glyphs: the underline, overline and line through, each as
/// thick as its decoration says and otherwise as the font size gives, spanning the line's text
/// but not an ellipsis after it.
#[allow(clippy::too_many_arguments)]
fn draw_decorations(
    frame: &mut Frame<'_>,
    d: &crate::ui::text::Decorations,
    color: guirs_render::Color,
    face: guirs_render::Font,
    (left, baseline): (f32, f32),
    s: &str,
    dir: guirs_render::Direction,
    m: guirs_render::Metrics,
    clip: Rect,
) {
    if !d.any() {
        return;
    }
    let w = match dir.is_rtl() || face.letter_spacing != 0.0 {
        true => frame.measure_line(face, s, dir),
        false => frame.measure(face, s),
    };
    let thickness = d.thickness.unwrap_or((face.size / 14.0).max(1.0));
    let scale = frame.scale();
    let color = d.color.unwrap_or(color);
    if d.underline {
        let y = baseline + d.underline_offset.unwrap_or((m.descent * 0.4).max(1.0));
        let under = rule(Rect::new(left, y, w, thickness), scale);
        frame.rect_clipped(under, 0.0, color, clip);
    }
    if d.overline {
        let over = rule(Rect::new(left, baseline - m.ascent, w, thickness), scale);
        frame.rect_clipped(over, 0.0, color, clip);
    }
    if d.line_through {
        let mid = baseline - m.x_height / 2.0 - thickness / 2.0;
        let through = rule(Rect::new(left, mid, w, thickness), scale);
        frame.rect_clipped(through, 0.0, color, clip);
    }
}

pub(crate) fn hash(h: &mut impl Hasher, tables: &Tables<'_>, content: &Content) {
    let Content::Text {
        text: t,
        font,
        color,
        decorations,
        lines,
        ellipsis,
        metrics,
        align,
        selection,
        ..
    } = content
    else {
        return;
    };
    TAG.hash(h);
    selection.hash(h);
    tables.strings_range(t).hash(h);
    hash_font(*font, h);
    metrics.hash(h);
    (ellipsis, *align as u8).hash(h);
    (
        decorations.underline,
        decorations.overline,
        decorations.line_through,
    )
        .hash(h);
    [
        decorations.thickness.map(f32::to_bits),
        decorations.underline_offset.map(f32::to_bits),
    ]
    .hash(h);
    hash_color(decorations.color, h);
    for &(a, b) in &tables.lines[lines.start as usize..lines.end as usize] {
        (a - t.start, b - t.start).hash(h);
    }
    hash_color(Some(*color), h);
}
