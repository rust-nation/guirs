//! The text of a text field: its lines, its selections, its input method's composition and its
//! caret.

use std::hash::{Hash, Hasher};

use guirs_render::{Font, Frame, Rect};

use crate::context::damage::hash_color;
use crate::element::{Content, Tables, rule};
use crate::paint::{Ink, baseline_of, spans};

/// Its tag in the damage hash.
const TAG: u8 = 2;

pub(crate) fn paint(
    frame: &mut Frame<'_>,
    tables: &Tables<'_>,
    theme: &Ink,
    content: &Content,
    inner: Rect,
    clip: Rect,
) {
    let Content::Input {
        text,
        preedit,
        converting,
        selection,
        lines,
        highlights,
        caret_at,
        scroll,
        advance,
        placeholder,
        focused,
        size,
        mono,
    } = content
    else {
        return;
    };
    let area = clip.intersect(inner);
    let face = if *mono {
        Font::mono(*size)
    } else {
        Font::ui(*size)
    };
    let m = frame.metrics(face);
    let line = (m.ascent + m.descent).ceil();
    let color = if *placeholder {
        theme.muted_foreground
    } else {
        theme.foreground
    };
    let strings = tables.strings;
    let lines = &tables.input_lines[lines.start as usize..lines.end as usize];
    let sel = text.start + selection.start..text.start + selection.end;
    let x0 = inner.x - scroll.0;
    let value = &strings[text.start as usize..text.end as usize];
    let mut paragraphs = crate::wrap::Paragraphs::new(value);
    for (i, &(a, b)) in lines.iter().enumerate() {
        let top = inner.y + i as f32 * advance - scroll.1;
        if top + line < area.y || top > area.bottom() {
            continue;
        }
        let baseline = baseline_of(frame, top, &m, line);
        let s = &strings[a as usize..b as usize];
        let dir = paragraphs.dir((a - text.start) as usize);
        let highlights = highlights.start as usize..highlights.end as usize;
        for (range, color) in &tables.highlights[highlights] {
            let (lo, hi) = (
                (text.start + range.start).max(a),
                (text.start + range.end).min(b),
            );
            if lo >= hi {
                continue;
            }
            let (bands, n) = spans(frame, face, s, dir, (lo - a) as usize..(hi - a) as usize);
            for &(x1, x2) in &bands[..n] {
                let band = Rect::new(x0 + x1, top, x2 - x1, line);
                frame.rect_clipped(band, 0.0, *color, area);
            }
        }
        let (lo, hi) = (sel.start.max(a), sel.end.min(b));
        if *focused && !sel.is_empty() && (lo < hi || (sel.start <= b && sel.end > b)) {
            let range = (lo.min(b) - a) as usize..(hi.max(lo) - a) as usize;
            let (bands, n) = spans(frame, face, s, dir, range);
            for &(x1, x2) in &bands[..n] {
                let band = Rect::new(x0 + x1, top, x2 - x1, line);
                frame.rect_clipped(band, 0.0, theme.selection, area);
            }
            if sel.end > b {
                let tail = *size * 0.3;
                let end = x0 + frame.caret_x(face, s, dir, s.len());
                let x = if dir.is_rtl() { end - tail } else { end };
                let band = Rect::new(x, top, tail, line);
                frame.rect_clipped(band, 0.0, theme.selection, area);
            }
        }
        frame.text_line(face, (x0, baseline), s, dir, color, area);
        for (range, thickness) in [(preedit, 1.0), (converting, 2.0)] {
            let (lo, hi) = (
                (text.start + range.start).max(a),
                (text.start + range.end).min(b),
            );
            if lo >= hi {
                continue;
            }
            let (bands, n) = spans(frame, face, s, dir, (lo - a) as usize..(hi - a) as usize);
            for &(x1, x2) in &bands[..n] {
                let underline = Rect::new(x0 + x1, baseline + 2.0, x2 - x1, thickness);
                let underline = rule(underline, frame.scale());
                frame.rect_clipped(underline, 0.0, theme.foreground, area);
            }
        }
    }
    if *focused {
        let y = inner.y + caret_at.1;
        let bar = Rect::new(
            inner.x + caret_at.0,
            y + (line - m.ascent - m.descent) / 2.0,
            1.5,
            line,
        );
        frame.rect_clipped(rule(bar, frame.scale()), 0.0, theme.accent, area);
    }
}

pub(crate) fn hash(h: &mut impl Hasher, tables: &Tables<'_>, content: &Content) {
    let Content::Input {
        text: t,
        preedit,
        converting,
        selection,
        lines,
        highlights,
        caret_at,
        scroll,
        advance,
        placeholder,
        focused,
        size,
        mono,
    } = content
    else {
        return;
    };
    (TAG, mono).hash(h);
    (
        tables.strings_range(t),
        preedit.clone(),
        converting.clone(),
        selection.clone(),
    )
        .hash(h);
    for &(a, b) in &tables.input_lines[lines.start as usize..lines.end as usize] {
        (a - t.start, b - t.start).hash(h);
    }
    let highlights = highlights.start as usize..highlights.end as usize;
    for (range, color) in &tables.highlights[highlights] {
        range.hash(h);
        hash_color(Some(*color), h);
    }
    let floats = [caret_at.0, caret_at.1, scroll.0, scroll.1, *advance, *size];
    floats.map(f32::to_bits).hash(h);
    (placeholder, focused).hash(h);
}
