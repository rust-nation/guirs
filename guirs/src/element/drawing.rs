//! A canvas's drawing: the commands a [`Ui::canvas`](crate::Ui::canvas) recorded, replayed onto
//! the frame at the canvas's origin.

use std::hash::{Hash, Hasher};

use guirs_render::{Frame, Rect, Stroke};

use crate::context::damage::{hash_color, hash_font};
use crate::element::{Cmd, Content, Tables};
use crate::paint::{baseline_of, round_half_up};
use crate::ui::Shapes;

/// Its tag in the damage hash.
const TAG: u8 = 5;

/// The drawing's commands, or nothing to draw.
pub(crate) fn paint(
    frame: &mut Frame<'_>,
    tables: &Tables<'_>,
    content: &Content,
    origin: (f32, f32),
    clip: Rect,
) {
    let Content::Drawing { cmds, .. } = content else {
        return;
    };
    for cmd in &tables.cmds[cmds.start as usize..cmds.end as usize] {
        replay(frame, cmd, tables, origin, clip);
    }
}

pub(crate) fn hash(h: &mut impl Hasher, tables: &Tables<'_>, content: &Content) {
    let Content::Drawing { cmds, .. } = content else {
        return;
    };
    TAG.hash(h);
    for cmd in &tables.cmds[cmds.start as usize..cmds.end as usize] {
        hash_cmd(cmd, tables.strings, h);
    }
}

fn replay(frame: &mut Frame<'_>, cmd: &Cmd, tables: &Tables<'_>, (ox, oy): (f32, f32), clip: Rect) {
    let strings = tables.strings;
    match *cmd {
        Cmd::Rect {
            rect,
            color,
            radius,
        } => {
            frame.rect_clipped(
                Rect::new(rect.x + ox, rect.y + oy, rect.w, rect.h),
                radius,
                color,
                clip,
            );
        }
        Cmd::Line {
            from,
            to,
            width,
            color,
        } => {
            frame.stroke(
                &[Stroke::Line(from.0 + ox, from.1 + oy, to.0 + ox, to.1 + oy)],
                width,
                color,
                clip,
            );
        }
        Cmd::Circle {
            center,
            radius,
            width,
            color,
        } => {
            frame.stroke(
                &[Stroke::Circle(center.0 + ox, center.1 + oy, radius)],
                width,
                color,
                clip,
            );
        }
        Cmd::Text {
            at,
            text,
            font,
            color,
        } => {
            let m = frame.metrics(font);
            let s = &strings[text.0 as usize..text.1 as usize];
            let baseline = baseline_of(frame, at.1 + oy, &m, m.ascent + m.descent);
            frame.text(font, (at.0 + ox, baseline), s, color, clip);
        }
        Cmd::Icon { name, rect, color } => {
            let scale = frame.scale();
            let snap = |v: f32| round_half_up(v * scale) / scale;
            let rect = Rect::new(snap(rect.x + ox), snap(rect.y + oy), rect.w, rect.h);
            let shapes = Shapes::of(name, rect, scale);
            frame.stroke(shapes.as_slice(), shapes.width(), color, clip);
        }
        Cmd::Path { index, .. } => {
            if let Some(draw) = tables.replay_path {
                draw(tables.paths, index, frame, (ox, oy), clip);
            }
        }
    }
}

fn hash_bits(v: &[f32], h: &mut impl Hasher) {
    v.iter().for_each(|f| f.to_bits().hash(h));
}

fn hash_cmd(cmd: &Cmd, strings: &str, h: &mut impl Hasher) {
    match *cmd {
        Cmd::Rect {
            rect,
            color,
            radius,
        } => {
            0u8.hash(h);
            hash_bits(&[rect.x, rect.y, rect.w, rect.h, radius], h);
            hash_color(Some(color), h);
        }
        Cmd::Line {
            from,
            to,
            width,
            color,
        } => {
            1u8.hash(h);
            hash_bits(&[from.0, from.1, to.0, to.1, width], h);
            hash_color(Some(color), h);
        }
        Cmd::Circle {
            center,
            radius,
            width,
            color,
        } => {
            2u8.hash(h);
            hash_bits(&[center.0, center.1, radius, width], h);
            hash_color(Some(color), h);
        }
        Cmd::Text {
            at,
            text,
            font,
            color,
        } => {
            3u8.hash(h);
            hash_bits(&[at.0, at.1], h);
            hash_font(font, h);
            strings[text.0 as usize..text.1 as usize].hash(h);
            hash_color(Some(color), h);
        }
        Cmd::Icon { name, rect, color } => {
            4u8.hash(h);
            name.hash(h);
            hash_bits(&[rect.x, rect.y, rect.w, rect.h], h);
            hash_color(Some(color), h);
        }
        Cmd::Path { hash, .. } => {
            5u8.hash(h);
            hash.hash(h);
        }
    }
}
