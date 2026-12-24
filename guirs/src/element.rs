//! What a layout node draws, and recorded canvas commands.
//!
//! Each kind of content answers for itself, in its own file under `element/`: how it draws, what
//! it hashes to (which is how a change becomes damage), how far its ink reaches past its box and
//! whether it antialiases text. Those facts used to live in `paint.rs`, `context/damage.rs` and
//! here, so a kind was a set of match arms with no link between them: one that drew but did not
//! hash compiled fine and froze on screen.
//!
//! Kinds still drawn in `paint.rs`, and why: `Text`, `Rich` and `Input` need the string, line
//! and run tables that painting a frame already touches, and `Custom` needs the app, which is
//! generic over `App`.

pub(crate) mod check;
pub(crate) mod drawing;
pub(crate) mod input;
pub(crate) mod radio;
pub(crate) mod rich_text;
pub(crate) mod rule;
pub(crate) mod shape;
pub(crate) mod switch;
pub(crate) mod text;

pub(crate) use rule::drawn as rule;

use std::hash::{Hash, Hasher};

/// The tables a frame fills as it builds, which the text kinds read: their strings, the shaped
/// lines, a paragraph's runs and placed pieces, and a field's highlights.
///
/// Painting builds one per frame and hands it to the kinds, so a kind never reaches into the
/// whole [`Context`](crate::Context) for a table it needs.
pub(crate) struct Tables<'a> {
    pub(crate) strings: &'a str,
    pub(crate) lines: &'a [(u32, u32)],
    pub(crate) runs: &'a [crate::rich::Run],
    pub(crate) pieces: &'a [crate::rich::Piece],
    pub(crate) input_lines: &'a [(u32, u32)],
    pub(crate) highlights: &'a [(std::ops::Range<u32>, Color)],
    /// A canvas's recorded commands, and the paths they may point at.
    pub(crate) cmds: &'a [Cmd],
    pub(crate) paths: &'a guirs_render::PathList,
    pub(crate) replay_path: Option<ReplayPath>,
}

impl<'a> Tables<'a> {
    pub(crate) fn of(ctx: &'a crate::context::Context) -> Tables<'a> {
        Tables {
            strings: &ctx.strings,
            lines: &ctx.lines,
            runs: &ctx.runs,
            pieces: &ctx.pieces,
            input_lines: &ctx.input_lines,
            highlights: &ctx.input_highlights,
            cmds: &ctx.cmds,
            paths: &ctx.paths,
            replay_path: ctx.replay_path,
        }
    }

    /// The text of `range`, as a kind hashes it.
    pub(crate) fn strings_range(&self, range: &std::ops::Range<u32>) -> &'a str {
        &self.strings[range.start as usize..range.end as usize]
    }
}

/// Writes a kind's tag and floats in the form damage compares.
///
/// The tag is the variant, spelled out in each kind's file: two kinds never hash alike even where
/// their fields coincide.
fn hash_tagged(tag: u8, floats: &[f32], h: &mut impl Hasher) {
    tag.hash(h);
    floats.iter().map(|f| f.to_bits()).for_each(|bits| bits.hash(h));
}

use std::ops::Range;

use guirs_render::{Color, Font, Frame, PathList, Rect};

use crate::style::Align;
use crate::ui::Bitmap;
use crate::ui::IconName;
use crate::ui::text::Decorations;
use crate::wrap::LineBox;

#[derive(Debug, Clone)]
pub(crate) enum Content {
    Box,
    /// A line between things, one side of it thin: drawn whole physical pixels thick.
    Rule,
    Text {
        text: Range<u32>,
        font: Font,
        color: Color,
        /// The lines drawn over the glyphs: underline, overline and line through.
        decorations: Decorations,
        /// Wraps to the container's width.
        wrap: bool,
        /// Wraps to at most this many lines.
        line_clamp: Option<u32>,
        /// Wrapped lines in `Context::lines`. Without wrapping: empty, or the one truncated line.
        lines: Range<u32>,
        /// Its last line ends with an ellipsis.
        ellipsis: bool,
        metrics: LineBox,
        align: Align,
        /// Selected bytes of `text`; empty without a selection.
        selection: Range<u32>,
    },
    /// A paragraph of styled runs (see [`crate::rich`]).
    Rich {
        text: Range<u32>,
        /// The paragraph's font, for its line metrics and the ellipsis.
        font: Font,
        /// The paragraph's color, for the ellipsis.
        color: Color,
        wrap: bool,
        /// Wraps to at most this many lines.
        line_clamp: Option<u32>,
        /// Its runs in `Context::runs` and links in `Context::links`.
        runs: Range<u32>,
        links: Range<u32>,
        /// Its lines in `Context::lines` and their pieces in `Context::pieces`.
        lines: Range<u32>,
        pieces: Range<u32>,
        metrics: LineBox,
        /// Where the ellipsis ending the last line starts, from the content left.
        ellipsis: Option<f32>,
        align: Align,
        /// Selected bytes of `text`; empty without a selection.
        selection: Range<u32>,
    },
    Input {
        text: Range<u32>,
        /// The input method's composition in the text, and its segment being converted.
        preedit: Range<u32>,
        converting: Range<u32>,
        /// Selected bytes of `text`; empty without a selection.
        selection: Range<u32>,
        /// Lines in `Context::input_lines`; one for a single-line input.
        lines: Range<u32>,
        /// Highlights in `Context::input_highlights`, drawn behind the text.
        highlights: Range<u32>,
        /// Caret top left in the text area, in logical pixels, after scrolling.
        caret_at: (f32, f32),
        /// Left and up scroll, in logical pixels.
        scroll: (f32, f32),
        /// Baseline distance between lines, in logical pixels.
        advance: f32,
        placeholder: bool,
        focused: bool,
        size: f32,
        /// In the monospace font.
        mono: bool,
    },
    /// `checked` is the fill progress, `mixed` the check-to-dash progress and `hover` the
    /// pointer's (0–1).
    Check {
        checked: f32,
        mixed: f32,
        hover: f32,
    },
    /// `on` is the selection progress and `hover` the pointer's (0–1).
    Radio {
        on: f32,
        hover: f32,
    },
    /// `on` is the progress, `hover` and `press` the pointer's (each 0–1).
    Switch {
        on: f32,
        hover: f32,
        press: f32,
    },
    /// Recorded by [`Ui::canvas`](crate::Ui::canvas) at `size`, taken from the previous frame.
    Drawing {
        cmds: Range<u32>,
        size: (f32, f32),
    },
    Image(Bitmap),
    Custom {
        key: u32,
        revision: Option<u64>,
    },
}

impl Content {
    /// How far glyphs taller than their lines reach past the node.
    pub(crate) fn overflow(&self) -> f32 {
        match self {
            Content::Text { metrics, .. } | Content::Rich { metrics, .. } => metrics.overflow(),
            Content::Switch { .. } => switch::REACH,
            _ => 0.0,
        }
    }
}

/// A canvas command, in logical pixels from the canvas's top left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Cmd {
    Rect {
        rect: Rect,
        color: Color,
        radius: f32,
    },
    Line {
        from: (f32, f32),
        to: (f32, f32),
        width: f32,
        color: Color,
    },
    Circle {
        center: (f32, f32),
        radius: f32,
        width: f32,
        color: Color,
    },
    Text {
        at: (f32, f32),
        text: (u32, u32),
        font: Font,
        color: Color,
    },
    Icon {
        name: IconName,
        rect: Rect,
        color: Color,
    },
    /// A path in `Context::paths`, with the hash of what it draws in halves: a `u64` would align
    /// `Cmd` to 8 bytes and grow it.
    Path { index: u32, hash: [u32; 2] },
}

const _: () = assert!(std::mem::size_of::<Cmd>() == 48);

/// Draws a recorded path. Set only once a canvas paints one, so apps that never do link no path
/// rasterizer.
pub(crate) type ReplayPath = fn(&PathList, u32, &mut Frame<'_>, (f32, f32), Rect);
