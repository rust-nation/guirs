//! A paragraph of styled runs: links, tags and code, laid out by [`crate::rich`].

use std::hash::{Hash, Hasher};

use guirs_render::{Frame, Rect};

use crate::context::damage::{hash_color, hash_font};
use crate::element::{Content, Tables};
use crate::paint::Ink;

/// Its tag in the damage hash.
const TAG: u8 = 9;

pub(crate) fn paint(
    frame: &mut Frame<'_>,
    tables: &Tables<'_>,
    theme: &Ink,
    content: &Content,
    inner: Rect,
    clip: Rect,
) {
    let Content::Rich { pieces, .. } = content else {
        return;
    };
    let parts = crate::rich::Paint {
        theme,
        strings: tables.strings,
        runs: tables.runs,
        pieces: &tables.pieces[pieces.start as usize..pieces.end as usize],
    };
    crate::rich::paint(frame, &parts, content, inner, clip);
}

pub(crate) fn hash(h: &mut impl Hasher, tables: &Tables<'_>, content: &Content) {
    let Content::Rich {
        text: t,
        font,
        color,
        runs,
        pieces,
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
    (tables.strings_range(t), selection, *align as u8).hash(h);
    hash_font(*font, h);
    metrics.hash(h);
    hash_color(Some(*color), h);
    ellipsis.map(f32::to_bits).hash(h);
    for run in &tables.runs[runs.start as usize..runs.end as usize] {
        let look = &run.look;
        (run.text.0 - t.start, run.text.1 - t.start).hash(h);
        hash_font(look.font, h);
        hash_color(Some(look.color), h);
        hash_color(look.background, h);
        let sizes = [look.pad, look.radius, look.underline, run.ring];
        sizes.map(f32::to_bits).hash(h);
        look.line_through.hash(h);
    }
    for p in &tables.pieces[pieces.start as usize..pieces.end as usize] {
        (p.text.0 - t.start, p.text.1 - t.start, p.row, p.rtl).hash(h);
        [p.x, p.w, p.pads.0, p.pads.1].map(f32::to_bits).hash(h);
    }
}
