//! The painter of [`Ui::canvas`](crate::Ui::canvas).

use std::fmt::{Display, Write as _};

use guirs_render::{
    Color, ColorStop, Corners, FillRule, Font, GradientShape, Path, PathList, Rect, Renderer,
    StrokeStyle,
};

use super::{IconName, Ime, Response};
use crate::element::{Cmd, ReplayPath};
use crate::input::Input;
use crate::theme::Theme;

documented! {
    "The painter of [`Ui::canvas`](crate::Ui::canvas).\n\nCommands are drawn after layout, in logical pixels from the canvas's top left."; ""; "ui.canvas(160, 80).paint(|p| {\n    let (w, h) = p.size();\n    let (accent, text) = (p.theme().accent, p.theme().foreground);\n    p.rounded(Rect::new(0.0, 0.0, w, h), 6.0, accent.alpha(0.15));\n    p.line((8.0, h - 8.0), (w - 8.0, 8.0), 2.0, accent);\n    p.circle((w / 2.0, h / 2.0), 10.0, 1.5, text);\n    p.text(Font::ui(12.0), (8.0, 8.0), \"Trend\", text);\n});";
    pub struct Painter<'p> {
        pub(super) cmds: &'p mut Vec<Cmd>,
        pub(super) strings: &'p mut String,
        pub(super) paths: &'p mut PathList,
        pub(super) replay_path: &'p mut Option<ReplayPath>,
        pub(super) renderer: &'p Renderer,
        pub(super) theme: &'p Theme,
        pub(super) size: (f32, f32),
        pub(super) response: Response,
        pub(super) opaque: bool,
        /// The input, while the canvas takes text and has focus.
        pub(super) ime: Option<&'p Input>,
        pub(super) caret: Option<Rect>,
    }
}

impl<'p> Painter<'p> {
    documented! {
        "Returns the canvas size from last frame's layout, zero in the first frame.\n\nThe canvas is redrawn when the size changes."; ""; "ui.canvas(Sizing::FILL, 4).paint(|p| {\n    let (w, h) = p.size();\n    let accent = p.theme().accent;\n    p.rect(Rect::new(0.0, 0.0, w / 2.0, h), accent);\n});";
        pub fn size(&self) -> (f32, f32) {
            self.size
        }
    }

    documented! {
        "Returns the canvas's response this frame."; "ui.canvas(24, 24).paint(|p| {\n    let color = if p.response().hovered() {\n        p.theme().accent\n    } else {\n        p.theme().muted_foreground\n    };\n    p.circle((12.0, 12.0), 8.0, 2.0, color);\n});";
        pub fn response(&self) -> Response {
            self.response
        }
    }

    documented! {
        "Returns the current theme."; ""; "ui.canvas(120, 8).paint(|p| {\n    let track = p.theme().muted;\n    p.rounded(Rect::new(0.0, 0.0, 120.0, 8.0), 4.0, track);\n});";
        pub fn theme(&self) -> &Theme {
            self.theme
        }
    }

    documented! {
        "Fills a rectangle."; ""; "ui.canvas(100, 20).paint(|p| {\n    let accent = p.theme().accent;\n    p.rect(Rect::new(0.0, 8.0, 100.0, 4.0), accent);\n});";
        pub fn rect(&mut self, rect: Rect, color: Color) {
            self.cmds.push(Cmd::Rect {
                rect,
                color,
                radius: 0.0,
            });
        }
    }

    documented! {
        "Fills a rectangle rounded by `radius`, one or per corner ([`Corners`])."; ""; "ui.canvas(140, 24).paint(|p| {\n    let accent = p.theme().accent;\n    p.rounded(Rect::new(0.0, 0.0, 60.0, 24.0), 12.0, accent);\n    // Only the top corners rounded.\n    p.rounded(Rect::new(80.0, 0.0, 60.0, 24.0), [8.0, 8.0, 0.0, 0.0], accent);\n});";
        pub fn rounded(&mut self, rect: Rect, radius: impl Into<Corners>, color: Color) {
            let radius = radius.into();
            let [first, rest @ ..] = radius.to_array();
            if rest.iter().all(|&r| r == first) {
                self.cmds.push(Cmd::Rect {
                    rect,
                    color,
                    radius: first,
                });
            } else {
                let drawn = self.paths.fill_rounded(rect, radius, color);
                self.push_path(drawn);
            }
        }
    }

    documented! {
        "Fills a rectangle rounded by `radius`, one or per corner, with a gradient of `stops` laid\nout over it as `shape`."; ""; "ui.canvas(160, 40).paint(|p| {\n    let accent = p.theme().accent;\n    let fade = [ColorStop::new(accent, 0.0), ColorStop::new(accent.alpha(0.0), 1.0)];\n    let bar = Rect::new(0.0, 0.0, 160.0, 40.0);\n    p.fill_gradient(bar, 8.0, GradientShape::Linear(90.0), &fade);\n});";
        pub fn fill_gradient(
            &mut self,
            rect: Rect,
            radius: impl Into<Corners>,
            shape: GradientShape,
            stops: &[ColorStop],
        ) {
            let drawn = (self.paths).fill_rounded_gradient(rect, radius.into(), (shape, stops));
            self.push_path(drawn);
        }
    }

    documented! {
        "Draws a line `width` wide with round ends."; "ui.canvas(100, 20).paint(|p| {\n    let border = p.theme().border_strong;\n    p.line((0.0, 10.0), (100.0, 10.0), 1.0, border);\n});";
        pub fn line(&mut self, from: (f32, f32), to: (f32, f32), width: f32, color: Color) {
            self.cmds.push(Cmd::Line {
                from,
                to,
                width,
                color,
            });
        }
    }

    documented! {
        "Draws a circle outline `width` wide."; "ui.canvas(24, 24).paint(|p| {\n    let accent = p.theme().accent;\n    p.circle((12.0, 12.0), 9.0, 2.0, accent);\n});";
        pub fn circle(&mut self, center: (f32, f32), radius: f32, width: f32, color: Color) {
            self.cmds.push(Cmd::Circle {
                center,
                radius,
                width,
                color,
            });
        }
    }

    documented! {
        "Fills `path` with `color`, inside by `rule`. Its coordinates are from the canvas's top\nleft."; ""; "ui.canvas(120, 60).paint(|p| {\n    let mut path = Path::new();\n    path.move_to(10.0, 50.0).quad_to(60.0, 5.0, 110.0, 50.0).close();\n    let accent = p.theme().accent;\n    p.fill_path(&path, FillRule::NonZero, accent);\n});";
        pub fn fill_path(&mut self, path: &Path, rule: FillRule, color: Color) {
            let drawn = self.paths.fill(path, rule, color);
            self.push_path(drawn);
        }
    }

    documented! {
        "Fills `path` using `rule` with a gradient of `stops` laid out over `area` as `shape`.\nCoordinates are from the canvas's top left."; ""; "ui.canvas(120, 60).paint(|p| {\n    // The area under a curve, fading downward.\n    let mut area = Path::new();\n    area.move_to(0.0, 60.0).quad_to(60.0, 0.0, 120.0, 40.0).line_to(120.0, 60.0).close();\n    let accent = p.theme().accent;\n    let fade = [ColorStop::new(accent.alpha(0.4), 0.0), ColorStop::new(accent.alpha(0.0), 1.0)];\n    let (down, bounds) = (GradientShape::Linear(180.0), Rect::new(0.0, 0.0, 120.0, 60.0));\n    p.fill_path_gradient(&area, FillRule::NonZero, down, &fade, bounds);\n});";
        pub fn fill_path_gradient(
            &mut self,
            path: &Path,
            rule: FillRule,
            shape: GradientShape,
            stops: &[ColorStop],
            area: Rect,
        ) {
            let drawn = self.paths.fill_gradient(path, rule, (shape, stops), area);
            self.push_path(drawn);
        }
    }

    documented! {
        "Strokes `path` with `style` and `color`. Its coordinates are from the canvas's top left."; ""; "ui.canvas(120, 60).paint(|p| {\n    let mut path = Path::new();\n    path.move_to(10.0, 30.0).cubic_to(40.0, 5.0, 80.0, 55.0, 110.0, 30.0);\n    let dashes = [8.0, 4.0];\n    let style = StrokeStyle::new(2.0).cap(LineCap::Round).dash(&dashes, 0.0);\n    let accent = p.theme().accent;\n    p.stroke_path(&path, style, accent);\n});";
        pub fn stroke_path(&mut self, path: &Path, style: StrokeStyle<'_>, color: Color) {
            let drawn = self.paths.stroke(path, style, color);
            self.push_path(drawn);
        }
    }

    fn push_path(&mut self, (index, hash): (u32, u64)) {
        *self.replay_path = Some(PathList::draw);
        let hash = [hash as u32, (hash >> 32) as u32];
        self.cmds.push(Cmd::Path { index, hash });
    }

    documented! {
        "Draws the icon `name` in a square at `rect` with the side `rect.w`."; ""; "ui.canvas(120, 32).paint(|p| {\n    let (accent, accent_foreground) = (p.theme().accent, p.theme().accent_foreground);\n    p.rounded(Rect::new(0.0, 0.0, 120.0, 32.0), 16.0, accent);\n    p.icon(IconName::Check, Rect::new(8.0, 8.0, 16.0, 16.0), accent_foreground);\n    p.text(Font::ui(14.0), (30.0, 8.0), \"Done\", accent_foreground);\n});";
        pub fn icon(&mut self, name: IconName, rect: Rect, color: Color) {
            let rect = Rect::new(rect.x, rect.y, rect.w, rect.w);
            self.cmds.push(Cmd::Icon { name, rect, color });
        }
    }

    documented! {
        "Draws one line of text in `font`, with its top left at `at`."; ""; "ui.canvas(120, 24).paint(|p| {\n    let (text, muted) = (p.theme().foreground, p.theme().muted_foreground);\n    p.text(Font::ui(12.0).bold(), (0.0, 4.0), \"Range\", text);\n    p.text(Font::mono(12.0), (48.0, 4.0), \"0 – 100\", muted);\n});";
        pub fn text(&mut self, font: Font, at: (f32, f32), text: impl Display, color: Color) {
            let start = self.strings.len() as u32;
            let _ = write!(self.strings, "{text}");
            self.cmds.push(Cmd::Text {
                at,
                text: (start, self.strings.len() as u32),
                font,
                color,
            });
        }
    }

    documented! {
        "Returns the width of `text` in `font`, in logical pixels."; ""; "ui.canvas(Sizing::FILL, 20).paint(|p| {\n    let font = Font::ui(14.0);\n    let width = p.measure(font, \"Title\");\n    let x = (p.size().0 - width) / 2.0;\n    let text = p.theme().foreground;\n    p.text(font, (x, 0.0), \"Title\", text);\n});";
        pub fn measure(&self, font: Font, text: &str) -> f32 {
            self.renderer.font_system().measure(font, text)
        }
    }

    documented! {
        "The text the canvas receives, while it [takes text](super::Canvas::ime) and has focus. Use\nit to draw the input method's composition."; ""; "ui.canvas(Sizing::FILL, 20).ime().paint(|p| {\n    if let Some(ime) = p.ime() {\n        let color = p.theme().muted_foreground;\n        p.text(Font::ui(14.0), (0.0, 0.0), ime.preedit(), color);\n    }\n});";
        pub fn ime(&self) -> Option<Ime<'p>> {
            self.ime.map(|input| Ime { input })
        }
    }

    documented! {
        "Tells the input method where the caret is, in canvas coordinates, for a canvas that\n[takes text](super::Canvas::ime): its candidate window opens next to `rect` without\ncovering it. It draws nothing. Without it, candidates open at the canvas."; "# let note = String::from(\"Hello\");"; "ui.canvas(Sizing::FILL, 20).ime().paint(|p| {\n    let x = p.measure(Font::ui(14.0), &note);\n    p.ime_caret(Rect::new(x, 0.0, 1.0, 20.0));\n});";
        pub fn ime_caret(&mut self, rect: Rect) {
            self.caret = Some(rect);
        }
    }

    documented! {
        "Declares that the canvas is filled opaquely, so the background fill is skipped."; ""; "ui.canvas(100, 40).paint(|p| {\n    let (w, h) = p.size();\n    let surface = p.theme().surface;\n    p.rect(Rect::new(0.0, 0.0, w, h), surface);\n    p.opaque();\n});";
        pub fn opaque(&mut self) {
            self.opaque = true;
        }
    }
}
