//! `Ui::canvas`, recorded draw commands, and `Ui::custom_area`, drawn by `App::paint`.

use std::fmt::Display;
use std::ops::Range;

use guirs_render::Rect;

use super::{Element, Kind, Painter, Response, Ui, Widget};
use crate::context::ImeTarget;
use crate::element::Content;
use crate::input::{Input, Key, KeySet};
use crate::style::{Length, Sizing, Style};

impl<'a> Ui<'a> {
    documented! {
        "A canvas `width` by `height`, drawn with [`Canvas::paint`]. A plain length is a fixed size,\nas in `ui.canvas(Sizing::FILL, 40)`."; "# let fraction = 0.6;"; "ui.canvas(Sizing::FILL, 8).paint(|p| {\n    let (w, h) = p.size();\n    let accent = p.theme().accent;\n    p.rounded(Rect::new(0.0, 0.0, w * fraction, h), 4.0, accent);\n});";
        pub fn canvas(
            &mut self,
            width: impl Into<Sizing>,
            height: impl Into<Sizing>,
        ) -> Canvas<'_, 'a> {
            Canvas {
                ui: self,
                width: width.into(),
                height: height.into(),
                focusable: false,
                keys: KeySet::of(&[]),
                ime: false,
                radius: 0.0,
                passive: false,
                decoration: false,
                role: None,
                label: None,
                aria_description: None,
                value: None,
                range: None,
            }
        }
    }

    fenced! {
        "An area that [`crate::App::paint`] draws directly with a [`guirs_render::Frame`]. Use it\nwhen an area needs the full drawing API or has a lot of content. `tag` is passed back\nwhen painting to tell the areas apart.\n\nIt is redrawn every frame by default. With a [revision](Element::revision) it is redrawn\nonly when the revision or its position changes, or something else redraws part of it. Like\na canvas, it can also take keyboard focus, keys and text: an editor that needs the full\ndrawing API takes its text here."; "use guirs::{App, Color, Frame, Rect, Sizing, Ui};\n\nstruct Chart {\n    version: u64,\n}\n\nimpl App for Chart {\n    fn ui(&mut self, ui: &mut Ui<'_>) {\n        ui.custom_area(0, Sizing::FILL, 120).revision(self.version);\n    }\n\n    fn paint(&mut self, _tag: u32, frame: &mut Frame<'_>, rect: Rect) {\n        frame.rounded(rect, 6.0, Color::hex(0x2563eb));\n    }\n}\n# guirs::doctest::run(Chart { version: 1 });";
        pub fn custom_area(
            &mut self,
            tag: u32,
            width: impl Into<Sizing>,
            height: impl Into<Sizing>,
        ) -> Element<'_, 'a, CustomArea> {
            Element::new(self, CustomArea::new(tag, width.into(), height.into()))
        }
    }
}

documented! {
    "An area drawn by [`crate::App::paint`]; created by [`Ui::custom_area`]."; ""; "ui.custom_area(0, Sizing::FILL, 80).opaque().focusable().aria_label(\"Map\");";
    #[derive(Debug)]
    pub struct CustomArea {
        tag: u32,
        width: Sizing,
        height: Sizing,
        opaque: bool,
        revision: Option<u64>,
        focusable: bool,
        /// Taken from the rest of the window while it has focus.
        keys: KeySet,
        /// Takes text through the keyboard and the input method while it has focus.
        ime: bool,
        radius: f32,
        passive: bool,
    }
}

impl CustomArea {
    fn new(tag: u32, width: Sizing, height: Sizing) -> CustomArea {
        CustomArea {
            tag,
            width,
            height,
            opaque: false,
            revision: None,
            focusable: false,
            keys: KeySet::of(&[]),
            ime: false,
            radius: 0.0,
            passive: false,
        }
    }
}

impl Element<'_, '_, CustomArea> {
    mut_method! {
        (mut self); doc "Declares that painting fills the whole area opaquely, so the background fill is skipped."; ex "ui.custom_area(0, 200, 100).opaque();";
        opaque() {
            self.spec().opaque = true;
            self
        }
    }

    mut_method! {
        (mut self); doc "The content revision: the area is redrawn only when it or the area's position changes, or\nsomething else redraws part of it. Without one, it is redrawn every frame."; setup "# let version = 3_u64;"; ex "ui.custom_area(0, 200, 100).revision(version);";
        revision(revision: u64) {
            self.spec().revision = Some(revision);
            self
        }
    }

    mut_method! {
        (mut self); doc "Takes keyboard focus: it is a Tab stop, a press focuses it, and while focused from the\nkeyboard it shows the theme's focus ring around its box. [`Response::focused`] tells\nwhether it has focus. Disabled, it takes none."; ex "let map = ui.custom_area(0, 200, 120).focusable().response();\nif map.focused() {\n    // Pan with the arrow keys.\n}";
        focusable() {
            self.spec().focusable = true;
            self
        }
    }

    mut_method! {
        (mut self); doc "Keys the area handles while it has focus, read with [`Ui::key_pressed_on`]; the rest of\nthe window, through [`Ui::key_pressed`], no longer sees them then. Also makes it\n[focusable](Self::focusable)."; setup "# let mut x = 0_i32;"; ex "let map = ui.custom_area(0, 200, 120).keys(&[Key::Left, Key::Right]).response();\nif ui.key_pressed_on(&map, Key::Right) {\n    x += 10;\n}";
        keys(keys: &[Key]) {
            let area = self.spec();
            area.focusable = true;
            area.keys = area.keys.union(KeySet::of(keys));
            self
        }
    }

    mut_method! {
        (mut self); doc "Takes text while it has focus: typed, pasted and composed with an input method, read with\n[`Ui::ime_on`]. The area draws the text and the composition itself, and tells the input\nmethod where the caret is with [`Ui::set_ime_caret`], so the candidate window opens there.\n\nAlso takes the editing keys of a text input, such as Backspace, Enter and the arrows, read\nwith [`Ui::key_pressed_on`], and makes it [focusable](Self::focusable). With a\n[revision](Self::revision), change it when the text or the composition changes."; setup "# let mut note = String::new();"; ex "let editor = ui.custom_area(0, Sizing::FILL, 24).ime().response();\nif let Some(ime) = ui.ime_on(&editor) {\n    note.push_str(ime.text());\n    ui.set_ime_caret(&editor, Rect::new(4.0, 2.0, 1.0, 20.0));\n}";
        ime() {
            let area = self.spec();
            area.ime = true;
            area.focusable = true;
            area.keys = area.keys.union(KeySet::EDITING);
            self
        }
    }

    mut_method! {
        (mut self); doc "The corner radius of the box, which its focus ring follows."; ex "ui.custom_area(0, 120, 40).focusable().rounded(6);";
        rounded(radius: impl Length) {
            self.spec().radius = radius.px().max(0.0);
            self
        }
    }

    mut_method! {
        (mut self); doc "Lets the pointer pass through to what is under the area, such as the row or title bar\nit is drawn in: presses and hover go there, and the area reports neither. For art drawn\nbehind or inside clickable content. Keyboard focus is unchanged."; ex "ui.custom_area(0, guirs::Sizing::FILL, 40).pointer_events_none();";
        pointer_events_none() {
            self.spec().passive = true;
            self
        }
    }
}

impl Widget for CustomArea {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let id = ui.next_id(Kind::Custom);
        let mut response = ui.respond(id);
        if self.focusable {
            (response.focused, response.ring) = ui.take_focus(id, self.keys);
        }
        let theme = ui.ctx.theme;
        let style = Style::default().w(self.width).h(self.height).rounded(self.radius);
        let style = style.focus_ring(&theme, response.ring);
        let content = Content::Custom {
            key: self.tag,
            revision: self.revision,
        };
        let node = ui.leaf(style, (0.0, 0.0), content);
        ui.widget(id, node, self.passive);
        if self.focusable {
            ui.focus_order(id, node);
        }
        if self.ime && response.focused {
            let size = ui.ctx.full_rect_of(id).map_or((0.0, 0.0), |r| (r.w, r.h));
            let caret = Rect::new(0.0, 0.0, size.0, size.1);
            ui.ctx.ime = Some(ImeTarget { id, node, caret });
        }
        if self.opaque {
            ui.ctx.opaque.push(node);
        }
        response
    }
}

documented! {
    "A canvas being declared; created by [`Ui::canvas`]."; ""; "ui.canvas(16, 16).paint(|p| {\n    let accent = p.theme().accent;\n    p.rounded(Rect::new(0.0, 0.0, 16.0, 16.0), 8.0, accent);\n});";
    #[must_use = "a canvas is placed by `paint`"]
    pub struct Canvas<'u, 'a> {
        ui: &'u mut Ui<'a>,
        width: Sizing,
        height: Sizing,
        focusable: bool,
        /// Taken from the rest of the window while it has focus.
        keys: KeySet,
        /// Takes text through the keyboard and the input method while it has focus.
        ime: bool,
        radius: f32,
        passive: bool,
        /// Only shows something; see [`Canvas::decoration`].
        decoration: bool,
        /// How it is described to assistive technology; not at all unless one of these is set.
        role: Option<accesskit::Role>,
        label: Option<Range<u32>>,
        aria_description: Option<Range<u32>>,
        value: Option<Range<u32>>,
        range: Option<(f64, f64, f64)>,
    }
}

impl Canvas<'_, '_> {
    mut_method! {
        (mut self); doc "Takes keyboard focus: it is a Tab stop, a press focuses it, and while focused from the\nkeyboard it shows the theme's focus ring around its box. [`Response::focused`] tells\nwhether it has focus. Disabled, it takes none."; setup "# let mut level = 3_u32;"; ex "let meter = ui.canvas(100, 12).focusable().keys(&[Key::Left, Key::Right]).paint(|p| {\n    let accent = p.theme().accent;\n    p.rect(Rect::new(0.0, 0.0, level as f32 * 10.0, 12.0), accent);\n});\nif ui.key_pressed_on(&meter, Key::Right) {\n    level = (level + 1).min(10);\n}";
        focusable() {
            self.focusable = true;
            self
        }
    }

    mut_method! {
        (mut self); doc "Keys the canvas handles while it has focus, read with [`Ui::key_pressed_on`]; the rest\nof the window, through [`Ui::key_pressed`], no longer sees them then. Also makes it\n[focusable](Self::focusable)."; setup "# let mut on = false;"; ex "let lamp = ui.canvas(16, 16).keys(&[Key::Space, Key::Enter]).paint(|_| {});\nif lamp.clicked() || ui.key_pressed_on(&lamp, Key::Space) {\n    on = !on;\n}";
        keys(keys: &[Key]) {
            self.focusable = true;
            self.keys = self.keys.union(KeySet::of(keys));
            self
        }
    }

    mut_method! {
        (mut self); doc "Takes text while it has focus: typed, pasted and composed with an input method, read with\n[`Ui::ime_on`] or, while drawing, [`Painter::ime`]. The canvas draws the text and the\ncomposition itself, and tells the input method where the caret is with\n[`Painter::ime_caret`], so the candidate window opens there.\n\nAlso takes the editing keys of a text input, such as Backspace, Enter and the arrows, read\nwith [`Ui::key_pressed_on`], and makes it [focusable](Self::focusable)."; setup "# let mut note = String::new();"; ex "let font = Font::ui(14.0);\nlet editor = ui.canvas(Sizing::FILL, 20).ime().paint(|p| {\n    let color = p.theme().foreground;\n    let x = p.measure(font, &note);\n    p.text(font, (0.0, 0.0), &note, color);\n    if let Some(ime) = p.ime() {\n        p.text(font, (x, 0.0), ime.preedit(), color);\n        p.ime_caret(Rect::new(x, 0.0, 1.0, 20.0));\n    }\n});\nif let Some(ime) = ui.ime_on(&editor) {\n    note.push_str(ime.text());\n}\nif ui.key_pressed_on(&editor, Key::Backspace) {\n    note.pop();\n}";
        ime() {
            self.ime = true;
            self.focusable = true;
            self.keys = self.keys.union(KeySet::EDITING);
            self
        }
    }

    mut_method! {
        (mut self); doc "What assistive technology is told the canvas is: a slider, a meter, a button. Without\none, a canvas given a name or a value is an image."; setup "# let stars = 3;"; ex "use guirs::accesskit::Role;\nui.canvas(100, 20)\n    .keys(&[Key::Left, Key::Right])\n    .aria_role(Role::Slider)\n    .aria_label(\"Rating\")\n    .aria_range(stars as f64, 0.0, 5.0)\n    .paint(|_| {});";
        aria_role(role: accesskit::Role) {
            self.role = Some(role);
            self
        }
    }

    mut_method! {
        (mut self); doc "The name assistive technology reads."; ex "ui.canvas(120, 40).aria_label(\"Sales this week\").paint(|_| {});";
        aria_label(text: impl Display) {
            self.label = Some(self.ui.push_text(text));
            self
        }
    }

    mut_method! {
        (mut self); doc "Tells assistive technology more than the name does, without drawing anything."; ex "ui.canvas(120, 40).aria_label(\"Sales\").aria_description(\"Up since Monday\").paint(|_| {});";
        aria_description(text: impl Display) {
            self.aria_description = Some(self.ui.push_text(text));
            self
        }
    }

    mut_method! {
        (mut self); doc "The value assistive technology reads, as text: \"3 of 5 stars\"."; setup "use guirs::accesskit::Role;"; ex "ui.canvas(100, 20).aria_role(Role::Slider).aria_value(\"3 of 5 stars\").paint(|_| {});";
        aria_value(text: impl Display) {
            self.value = Some(self.ui.push_text(text));
            self
        }
    }

    mut_method! {
        (mut self); doc "A numeric value between `min` and `max`, for a slider, meter or progress. Assistive\ntechnology steps a slider with the arrow keys, so take those with [`keys`](Self::keys)."; setup "use guirs::accesskit::Role;"; ex "ui.canvas(80, 8).aria_role(Role::Meter).aria_range(0.4, 0.0, 1.0).paint(|_| {});";
        aria_range(value: f64, min: f64, max: f64) {
            self.range = Some((value, min, max));
            self
        }
    }

    mut_method! {
        (mut self); doc "The corner radius of the box, which its focus ring follows."; ex "ui.canvas(24, 24).focusable().rounded(12).paint(|_| {});";
        rounded(radius: impl Length) {
            self.radius = radius.px().max(0.0);
            self
        }
    }

    mut_method! {
        (mut self); doc "Lets the pointer pass through to what is under the canvas, such as the row it is drawn\nin: presses and hover go there, and the canvas reports neither. For glyphs, meters and\nart drawn inside or behind clickable content. Keyboard focus is unchanged."; setup ""; ex "ui.row().gap(8).children(|ui| {\n    ui.canvas(8, 8).pointer_events_none().paint(|p| {\n        p.rounded(Rect::new(0.0, 0.0, 8.0, 8.0), 4.0, p.theme().accent);\n    });\n    ui.text(\"Online\");\n});";
        pointer_events_none() {
            self.passive = true;
            self
        }
    }

    /// Only shows something, as an icon does: in a widget that takes presses, such as a card
    /// clicked as a whole, they go to that widget, while it is still hovered for a tooltip.
    pub(super) fn decoration(mut self) -> Self {
        self.decoration = true;
        self
    }

    documented! {
        "Places the canvas and returns its interaction result. `draw` runs immediately and records\ndrawing commands with a [`Painter`], which are drawn at the canvas's position after\nlayout.\n\nThe canvas is not redrawn while the recorded commands match the previous frame's."; ""; "let dot = ui.canvas(12, 12).paint(|p| {\n    let color = if p.response().hovered() {\n        p.theme().accent\n    } else {\n        p.theme().border_strong\n    };\n    p.rounded(Rect::new(0.0, 0.0, 12.0, 12.0), 6.0, color);\n});\nif dot.clicked() {\n    // Toggle something.\n}";
        pub fn paint(self, draw: impl FnOnce(&mut Painter<'_>)) -> Response {
            let ui = self.ui;
            let id = ui.next_id(Kind::Canvas);
            let mut response = ui.respond(id);
            if self.focusable {
                (response.focused, response.ring) = ui.take_focus(id, self.keys);
            }
            let size = ui.ctx.full_rect_of(id).map_or((0.0, 0.0), |r| (r.w, r.h));
            let start = ui.ctx.cmds.len() as u32;
            let ctx = &mut *ui.ctx;
            let (cmds, strings, paths, replay_path, theme) = (
                &mut ctx.cmds,
                &mut ctx.strings,
                &mut ctx.paths,
                &mut ctx.replay_path,
                &ctx.theme,
            );
            let ime = self.ime && response.focused;
            let mut painter = Painter {
                cmds,
                strings,
                paths,
                replay_path,
                renderer: ui.renderer,
                theme,
                size,
                response,
                opaque: false,
                ime: ime.then_some(&ctx.input),
                caret: None,
            };
            draw(&mut painter);
            let (opaque, caret) = (painter.opaque, painter.caret);
            let cmds = start..ui.ctx.cmds.len() as u32;
            let theme = ui.ctx.theme;
            let style = Style::default().w(self.width).h(self.height).rounded(self.radius);
            let style = style.focus_ring(&theme, response.ring);
            let node = ui.leaf(style, (0.0, 0.0), Content::Drawing { cmds, size });
            match self.decoration {
                true => ui.decoration(id, node),
                false => ui.widget(id, node, self.passive),
            }
            if self.focusable {
                ui.focus_order(id, node);
            }
            if ime {
                let caret = caret.unwrap_or(Rect::new(0.0, 0.0, size.0, size.1));
                ui.ctx.ime = Some(ImeTarget { id, node, caret });
            }
            let described = self.role.is_some()
                || self.label.is_some()
                || self.aria_description.is_some()
                || self.value.is_some()
                || self.range.is_some();
            if described {
                let role = self.role.unwrap_or(accesskit::Role::Image);
                let disabled = ui.disabled;
                let access = ui.describe(id, node, role);
                access.label = self.label.unwrap_or(0..0);
                access.description = self.aria_description.unwrap_or(0..0);
                access.value = self.value.unwrap_or(0..0);
                access.numeric = self.range.map(|(value, min, max)| (value, min, max, None));
                access.disabled = disabled;
            }
            if opaque {
                ui.ctx.opaque.push(node);
            }
            response
        }
    }
}

documented! {
    "The text a canvas or custom area that takes text receives while it has focus; returned by\n[`Ui::ime_on`] and [`Painter::ime`]."; "# let mut note = String::new();"; "let editor = ui.canvas(Sizing::FILL, 20).ime().paint(|_| {});\nif let Some(ime) = ui.ime_on(&editor) {\n    note.push_str(ime.text());\n}";
    #[derive(Debug, Clone, Copy)]
    pub struct Ime<'a> {
        pub(super) input: &'a Input,
    }
}

impl<'a> Ime<'a> {
    documented! {
        "Text typed, pasted or committed by the input method this frame: insert it at the caret,\nreplacing the selection. Enter and Backspace arrive as keys, not as text."; "# let mut note = String::new();"; "let editor = ui.canvas(Sizing::FILL, 20).ime().paint(|_| {});\nif let Some(ime) = ui.ime_on(&editor) {\n    note.push_str(ime.text());\n}";
        pub fn text(&self) -> &'a str {
            self.input.widget_text()
        }
    }

    documented! {
        "The user pasted with the keyboard this frame, whether or not the clipboard held text,\nwhich arrives in [`text`](Self::text). Read an image it held with\n[`Ui::clipboard_image`](crate::Ui::clipboard_image)."; ""; "let editor = ui.canvas(Sizing::FILL, 20).ime().paint(|_| {});\nif ui.ime_on(&editor).is_some_and(|ime| ime.pasted())\n    && let Some(image) = ui.clipboard_image()\n{\n    // Insert the image at the caret.\n#   let _ = image;\n}";
        pub fn pasted(&self) -> bool {
            self.input.widget_pasted()
        }
    }

    documented! {
        "Text the input method is composing, not committed yet: draw it at the caret, usually\nunderlined, without adding it to the text. Empty when not composing."; ""; "ui.canvas(Sizing::FILL, 20).ime().paint(|p| {\n    if let Some(ime) = p.ime() {\n        let font = Font::ui(14.0);\n        let (color, width) = (p.theme().foreground, p.measure(font, ime.preedit()));\n        p.text(font, (0.0, 0.0), ime.preedit(), color);\n        p.line((0.0, 19.0), (width, 19.0), 1.0, color);\n    }\n});";
        pub fn preedit(&self) -> &'a str {
            &self.input.preedit
        }
    }

    documented! {
        "The input method's cursor in [`preedit`](Self::preedit), a byte range: empty for a caret,\notherwise the segment being converted. `None` places the caret at the end."; ""; "ui.canvas(Sizing::FILL, 20).ime().paint(|p| {\n    if let Some(ime) = p.ime() {\n        let font = Font::ui(14.0);\n        let before = match ime.preedit_cursor() {\n            Some(cursor) => &ime.preedit()[..cursor.start],\n            None => ime.preedit(),\n        };\n        let x = p.measure(font, before);\n        p.ime_caret(Rect::new(x, 0.0, 1.0, 20.0));\n    }\n});";
        pub fn preedit_cursor(&self) -> Option<Range<usize>> {
            let preedit = &self.input.preedit;
            let (start, end) = self.input.preedit_cursor?;
            let valid =
                start <= end && preedit.is_char_boundary(start) && preedit.is_char_boundary(end);
            valid.then_some(start..end)
        }
    }
}
