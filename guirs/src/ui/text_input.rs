//! Single-line and multiline text inputs with selection, clipboard, caret placement and IME.

use std::fmt::Display;
use std::ops::Range;

use guirs_render::{Color, Font, Rect};

use super::scroll::{Scrollbar, thumb_id};
use super::{Element, IconName, IconSource, Kind, Response, Size, TextMenu, Ui, Widget};
use crate::context::{ImeTarget, across, scroll_px};
use crate::edit::{Cursor, Join};
use crate::element::Content;
use crate::id::Id;
use crate::input::CursorIcon;
use crate::input::{Key, KeySet};
use crate::style::{Sizing, Style};

mod editor;

use editor::{CARET, Editor, Layout, masked};

documented! {
    "A text input, declared with [`Ui::text_input`]."; "# let mut notes = String::new();"; "ui.text_input(&mut notes).placeholder(\"Notes\").multiline(4).w(320);";
    #[derive(Debug)]
    pub struct TextInput<'v> {
        value: &'v mut String,
        placeholder: Range<u32>,
        width: Sizing,
        height: Option<Sizing>,
        rows: Option<u32>,
        max_rows: Option<u32>,
        mono: bool,
        no_wrap: bool,
        autofocus: bool,
        /// The editable part of a combobox, which draws the frame: described as the combobox.
        bare: bool,
        /// No frame or padding, which the application draws around the input.
        unframed: bool,
        password: bool,
        revealable: bool,
        read_only: bool,
        max_length: Option<usize>,
        icon: Option<IconSource>,
        icon_end: Option<IconSource>,
        clearable: bool,
        size: Size,
        /// The narrowest the text may be, in logical pixels; see [`Element::min_text_width`].
        min_text: f32,
        /// In `Context::input_highlights`.
        highlights: Range<u32>,
    }
}

/// A text input's caret and selection, read with [`Ui::text_selection`].
///
/// Positions count the bytes of the input's value, so they index the `String` the application
/// holds.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct TextSelection {
    /// Where the caret is.
    pub caret: usize,
    /// The other end of the selection; the caret when nothing is selected.
    pub anchor: usize,
    /// The caret's rectangle in window logical pixels, one line high, as of the last layout: to
    /// place a menu of completions under it.
    pub caret_rect: Rect,
}

impl TextSelection {
    /// The selected bytes, from the start; empty at the caret when nothing is selected.
    pub fn range(&self) -> Range<usize> {
        self.caret.min(self.anchor)..self.caret.max(self.anchor)
    }
}

/// An edit the application asked a text input for.
pub(crate) enum TextRequest {
    Replace(Range<usize>, String),
    Select(Range<usize>),
}

impl<'a> Ui<'a> {
    documented! {
        "Returns the caret and selection of the text input of `input`, as it left them this pass\nor the last; `None` for another widget or one not built yet."; "# let mut text = String::from(\"Hello :sm\");"; "let input = ui.textarea(&mut text).response();\nif let Some(selection) = ui.text_selection(&input) {\n    // The text before the caret, for a completion to match.\n    let typed = &text[..selection.caret];\n}";
        pub fn text_selection(&self, input: &Response) -> Option<TextSelection> {
            let &(cursor, caret_rect, _) = self.ctx.carets.get(&input.id)?;
            Some(TextSelection {
                caret: cursor.caret,
                anchor: cursor.anchor,
                caret_rect,
            })
        }
    }

    documented! {
        "Replaces the bytes `range` of the text input of `input` with `text`, and puts the caret\nafter it, as typing does: for a completion replacing what was typed, or a toolbar wrapping\nthe selection. Each replacement is an undo step of its own, and does not focus the input.\n\nIt takes effect this frame, also on an input already built this pass; positions inside\na character move to its start."; "# let mut text = String::from(\"Some words\");"; "let input = ui.textarea(&mut text).response();\nlet selection = ui.text_selection(&input);\nif ui.button(\"Bold\").clicked()\n    && let Some(selection) = selection\n{\n    let range = selection.range();\n    let bold = format!(\"**{}**\", &text[range.clone()]);\n    ui.replace_text(&input, range.clone(), &bold);\n    // Keep the words selected inside the stars.\n    ui.select_text(&input, range.start + 2..range.start + bold.len() - 2);\n}";
        pub fn replace_text(&mut self, input: &Response, range: Range<usize>, text: &str) {
            self.request_text(input.id, TextRequest::Replace(range, text.to_owned()));
        }
    }

    documented! {
        "Selects the bytes `range` of the text input of `input`, with the caret at its end; an empty\nrange puts the caret there. It does not focus the input.\n\nIt takes effect this frame, also on an input already built this pass; positions inside\na character move to its start."; "# let mut text = String::from(\"Hello\");"; "let input = ui.text_input(&mut text).response();\nif ui.button(\"Select all\").clicked() {\n    ui.select_text(&input, 0..text.len());\n}";
        pub fn select_text(&mut self, input: &Response, range: Range<usize>) {
            self.request_text(input.id, TextRequest::Select(range));
        }
    }

    fn request_text(&mut self, id: Id, request: TextRequest) {
        self.ctx.text_requests.push((id, request));
        self.ctx.settle = true;
    }

    documented! {
        "A text area editing `value`: three rows of wrapping text, in which Enter starts a new\nline. The same as [`text_input`](Self::text_input) with\n[`multiline(3)`](Element::multiline); call `multiline` for another number of rows."; "# let mut notes = String::new();"; "ui.textarea(&mut notes).placeholder(\"Notes\");\nui.textarea(&mut notes).multiline(6);";
        pub fn textarea<'u>(&'u mut self, value: &'u mut String) -> Element<'u, 'a, TextInput<'u>> {
            self.text_input(value).multiline(3)
        }
    }

    documented! {
        "A text input editing `value`.\n\nIt fills the width by default and takes focus on click, then typing, IME input and editing\nkeys. Enter in a single line sets [`submitted`](Element::submitted). Its edits can be undone\nwhile it is shown, until the application changes `value` itself. A right click opens its\nedit menu, with cut, copy, paste and select all, unless the app gives it a\n[context menu](Ui::context_menu) of its own."; "# let mut query = String::new();"; "if ui.text_input(&mut query).placeholder(\"Search\").submitted() {\n    // Start searching after Enter.\n}";
        pub fn text_input<'u>(&'u mut self, value: &'u mut String) -> Element<'u, 'a, TextInput<'u>> {
            let input = TextInput {
                value,
                placeholder: 0..0,
                width: Sizing::FILL,
                height: None,
                rows: None,
                max_rows: None,
                mono: false,
                no_wrap: false,
                autofocus: false,
                bare: false,
                unframed: false,
                password: false,
                revealable: false,
                read_only: false,
                max_length: None,
                icon: None,
                icon_end: None,
                clearable: false,
                highlights: {
                    let at = self.ctx.input_highlights.len() as u32;
                    at..at
                },
                size: Size::Medium,
                min_text: 0.0,
            };
            Element::new(self, input)
        }
    }
}

impl Element<'_, '_, TextInput<'_>> {
    mut_method! {
        (mut self); doc "Text shown while empty."; setup "# let mut email = String::new();"; ex "ui.text_input(&mut email).placeholder(\"name@example.com\");";
        placeholder(text: impl Display) {
            let range = self.ui.push_text(text);
            self.spec().placeholder = range;
            self
        }
    }

    self_method! { (self); doc "The width; a plain length is a fixed width."; setup "# let mut code = String::new();"; ex "ui.text_input(&mut code).placeholder(\"Code\").w(120);";
        w(width: impl Into<Sizing>) {
            let width = width.into();
            self.with(|i| i.width = width)
        }
    }

    self_method! { (self); doc "Takes the remaining width (the default)."; ex "ui.row().w_fill().gap(8).children(|ui| {\n    ui.text(\"Name\");\n    ui.text_input(&mut String::new()).w_fill();\n});";
        w_fill() {
            self.w(Sizing::FILL)
        }
    }

    self_method! { (self); doc "The height of a [multiline](Self::multiline) input, instead of its rows; a plain length is\na fixed height. [`max_rows`](Self::max_rows) no longer applies. A single-line input\nignores it."; setup "# let mut notes = String::new();"; ex "ui.textarea(&mut notes).h(200);";
        h(height: impl Into<Sizing>) {
            let height = height.into();
            self.with(|i| i.height = Some(height))
        }
    }

    self_method! { (self); doc "Makes a [multiline](Self::multiline) input take the remaining height, as an editor does in a\nwindow. The text scrolls when it is longer."; setup "# let mut body = String::new();"; ex "ui.column().fill().children(|ui| {\n    ui.textarea(&mut body).h_fill();\n    ui.text(format_args!(\"{} characters\", body.chars().count())).text_sm().muted();\n});";
        h_fill() {
            self.h(Sizing::FILL)
        }
    }

    self_method! { (self); doc "The theme's small control height and note font size."; setup "# let mut filter = String::new();"; ex "ui.text_input(&mut filter).placeholder(\"Filter\").small();";
        small() {
            self.with(|i| i.size = Size::Small)
        }
    }

    self_method! { (self); doc "The theme's large control height."; setup "# let mut query = String::new();"; ex "ui.text_input(&mut query).placeholder(\"Search everything\").large();";
        large() {
            self.with(|i| i.size = Size::Large)
        }
    }

    /// The size of the widget this input belongs to.
    pub(crate) fn control_size(self, size: Size) -> Self {
        self.with(|i| i.size = size)
    }

    /// Room for text `width` wide, whatever room the input is given.
    pub(crate) fn min_text_width(self, width: f32) -> Self {
        self.with(|i| i.min_text = width)
    }

    self_method! { (self); doc "Shows `rows` rows of wrapping text; Enter inserts a line break."; setup "# let mut body = String::new();"; ex "ui.text_input(&mut body).placeholder(\"Message\").multiline(5);";
        multiline(rows: u32) {
            self.with(|i| i.rows = Some(rows.max(1)))
        }
    }

    self_method! { (self); doc "Lets a [multiline](Self::multiline) input grow with its text, up to `rows` rows, before it\nscrolls, as the box for a message does. A single-line input ignores it, and so does one\nwith a [height](Self::h)."; setup "# let mut message = String::new();"; ex "ui.textarea(&mut message).multiline(1).max_rows(6).placeholder(\"Message\");";
        max_rows(rows: u32) {
            self.with(|i| i.max_rows = Some(rows))
        }
    }

    self_method! { (self); doc "Shows the text in the monospace font, as code, paths and logs are."; setup "# let mut path = String::new();"; ex "ui.text_input(&mut path).mono().placeholder(\"/usr/local\");";
        mono() {
            self.with(|i| i.mono = true)
        }
    }

    self_method! { (self); doc "Keeps each line of a [multiline](Self::multiline) input whole and scrolls across to the\nends of long ones, as an editor of code or logs does. A single-line input already does."; setup "# let mut source = String::new();"; ex "ui.textarea(&mut source).multiline(12).mono().no_wrap();";
        no_wrap() {
            self.with(|i| i.no_wrap = true)
        }
    }

    self_method! { (self); doc "Takes the focus when first shown."; setup "# let mut name = String::new();"; ex "ui.text_input(&mut name).autofocus();";
        autofocus() {
            self.with(|i| i.autofocus = true)
        }
    }

    /// The placeholder, as text already in the frame's strings.
    pub(super) fn placeholder_range(mut self, text: Range<u32>) -> Self {
        self.spec().placeholder = text;
        self
    }

    /// Drops the frame and the padding, for a widget that draws them around the input, and
    /// describes the input as a combobox.
    pub(super) fn bare(self) -> Self {
        self.with(|i| (i.bare, i.unframed) = (true, true))
    }

    self_method! { (self); doc "Drops the frame, background and padding, for a box of the app's own that draws them\naround the input along with more, as a message composer's toolbar and status line. The\ninput keeps its behavior and icons; give the box the focus ring with\n[`focus_within`](crate::Container::focus_within)."; setup "# let mut message = String::new();"; ex "let t = ui.theme();\nlet composer = ui.column().w(360).p(8).gap(8).bordered().rounded_md();\ncomposer.focus_within(|s| s.ring(3, t.ring)).children(|ui| {\n    ui.textarea(&mut message).placeholder(\"Message\").multiline(3).w_fill().unframed();\n    ui.text(format_args!(\"{} characters\", message.chars().count())).text_sm().muted();\n});";
        unframed() {
            self.with(|i| i.unframed = true)
        }
    }

    self_method! { (self); doc "Draws every character as a dot.\n\nCopy and cut are blocked, assistive technology gets dots, and it is always single-line."; setup "# let mut secret = String::new();"; ex "ui.text_input(&mut secret).placeholder(\"Password\").password();";
        password() {
            self.with(|i| i.password = true)
        }
    }

    self_method! { (self); doc "Adds a button to a [password](Self::password) input that shows what was typed, and\nhides it again. The input starts hidden. Ignored without `password`."; setup "# let mut secret = String::new();"; ex "ui.text_input(&mut secret).password().revealable();";
        revealable() {
            self.with(|i| i.revealable = true)
        }
    }

    self_method! { (self); doc "Makes the text read-only.\n\nThe input still takes the focus, and its text can be selected and copied."; setup "# let mut token = String::from(\"a1b2-c3d4\");"; ex "ui.text_input(&mut token).read_only();";
        read_only() {
            self.with(|i| i.read_only = true)
        }
    }

    self_method! { (self); doc "Limits typing and pasting to `length` characters.\n\nLonger existing text is left as it is."; setup "# let mut code = String::new();"; ex "ui.text_input(&mut code).placeholder(\"6-digit code\").max_length(6);";
        max_length(length: usize) {
            self.with(|i| i.max_length = Some(length))
        }
    }

    self_method! { (self); doc "An icon before the text. A multiline input ignores it."; setup "# let mut query = String::new();"; ex "ui.text_input(&mut query).placeholder(\"Search\").icon(IconName::Search);";
        icon(icon: impl Into<IconSource>) {
            self.with(|i| i.icon = Some(icon.into()))
        }
    }

    self_method! { (self); doc "An icon after the text. A multiline input ignores it."; setup "# let mut path = String::new();"; ex "ui.text_input(&mut path).icon_end(IconName::Folder);";
        icon_end(icon: impl Into<IconSource>) {
            self.with(|i| i.icon_end = Some(icon.into()))
        }
    }

    self_method! { (self); doc "Shows a clear button at the end while there is text.\n\nClearing reports [`changed`](Element::changed), keeping focus. Ignored if multiline."; setup "# let mut query = String::new();"; ex "ui.text_input(&mut query).placeholder(\"Filter\").clearable();";
        clearable() {
            self.with(|i| i.clearable = true)
        }
    }

    self_method! { (self); doc "Paints `color` behind the bytes `range` of the value, as the matches of a search; call it\nonce for each range. It stays where the bytes are this frame, so give it again from the\nvalue as it changes. [`Ui::select_text`] scrolls one into view. A password shows none."; setup "# let mut notes = String::from(\"Pack the tent, then the tent poles.\");"; ex "let found = ui.theme().warning.alpha(0.3);\nlet matches: Vec<_> = notes.match_indices(\"tent\").map(|(at, s)| at..at + s.len()).collect();\nlet mut input = ui.textarea(&mut notes);\nfor range in matches {\n    input = input.highlight(range, found);\n}";
        highlight(range: Range<usize>, color: Color) {
            let highlights = &mut self.ui.ctx.input_highlights;
            highlights.push((range.start as u32..range.end as u32, color));
            let end = highlights.len() as u32;
            self.with(|i| i.highlights.end = end)
        }
    }
}

impl Widget for TextInput<'_> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        ui.ctx.composite = true;
        let TextInput {
            value,
            placeholder,
            width,
            height: tall,
            rows,
            max_rows,
            mono,
            no_wrap,
            autofocus,
            bare,
            unframed,
            password,
            revealable,
            read_only,
            max_length,
            icon,
            icon_end,
            clearable,
            size: control,
            min_text,
            highlights,
        } = self;
        let rows = if password { None } else { rows };
        let id = ui.next_id(Kind::Input);
        let disabled = ui.disabled;
        if autofocus && !disabled && ui.ctx.full_rect_of(id).is_none() {
            ui.ctx.request_autofocus(id);
        }
        let mut response = ui.respond(id);
        let theme = ui.ctx.theme;
        let size = control.font(&theme);
        let face = if mono {
            Font::mono(size)
        } else {
            Font::ui(size)
        };
        let metrics = ui.renderer.font_system().metrics(face);
        let line = (metrics.ascent + metrics.descent).ceil();
        let pad_x = match control {
            Size::Small => theme.spacing * 1.25,
            Size::Medium => theme.spacing * 1.5,
            Size::Large => theme.spacing * 2.0,
        }
        .round()
        .max(10.0);
        let pad = (pad_x, ((control.height(&theme) - line) / 2.0).max(2.0));
        let pad = if unframed { (0.0, 0.0) } else { pad };
        let multiline = rows.is_some();
        let tall = tall.filter(|_| multiline);
        let max_rows = max_rows.filter(|_| tall.is_none());
        let revealable = password && revealable;
        let grouped =
            !multiline && (icon.is_some() || icon_end.is_some() || clearable || revealable);
        let inset = if grouped { 0.0 } else { pad.0 };
        let (group, clear) = (id.with("group"), id.with("clear"));
        let clear_response = ui.respond(clear);
        let clear_activated = clearable && !read_only && !disabled && {
            let (focused, _) = ui.take_focus(clear, KeySet::ACTIVATE);
            ui.activated(focused)
        };
        let cleared = clearable && !read_only && (clear_response.clicked || clear_activated);
        let focus_group = grouped && (cleared || ui.respond(group).clicked);
        let clear_hover = grouped && clear_response.hovered;
        let reveal = id.with("reveal");
        let frame = ui.ctx.frames;
        let mut revealed = revealable && ui.ctx.toggles.get(&reveal).is_some_and(|&(on, _)| on);
        let reveal_response = revealable.then(|| ui.respond(reveal));
        let reveal_activated = revealable && !disabled && {
            let (focused, _) = ui.take_focus(reveal, KeySet::ACTIVATE);
            ui.activated(focused)
        };
        if reveal_response.is_some_and(|r| r.clicked) || reveal_activated {
            revealed = !revealed;
        }
        if revealable {
            ui.ctx.toggles.insert(reveal, (revealed, frame));
        }
        let focus_group = focus_group || reveal_response.is_some_and(|r| r.clicked);
        let reveal_hover = reveal_response.is_some_and(|r| r.hovered);
        let last = response.last_rect;
        let view = (last.w - 2.0 * inset, last.h - 2.0 * pad.1);
        if (multiline || autofocus) && last.w <= 0.0 {
            ui.ctx.relayout = true;
        }

        let sideways = (multiline && no_wrap).then(|| across(id));
        let corner = sideways.is_some() && ui.has_corner(id);
        let state = ui.scroll_state(id, corner);
        let x_state = sideways.map(|x| ui.scroll_state(x, corner));
        let offset = state.metrics().offset;
        let mut scroll = if multiline {
            (x_state.map_or(0.0, |x| x.metrics().offset), offset)
        } else {
            (offset, 0.0)
        };

        let ctx = &mut *ui.ctx;
        let kept = ctx.carets.get(&id).map(|&(cursor, _, _)| cursor);
        let (wrapped, lines) = match multiline {
            true => ctx.wraps.remove(&id).map(|(w, l, _)| (w, l)).unwrap_or_default(),
            false => (Default::default(), std::mem::take(&mut ctx.scratch_lines)),
        };
        let cursor = match kept {
            Some(cursor) => cursor.clamp(value),
            None => Cursor::at(value.len()),
        };
        let before = cursor;
        let mut composed = std::mem::take(&mut ctx.composed);
        let mut editor = Editor {
            id,
            value,
            cursor,
            lines,
            wrapped,
            layout: Layout {
                renderer: ui.renderer,
                size,
                advance: match multiline {
                    true => crate::wrap::line_advance(line, size),
                    false => line,
                },
                password: password && !revealed,
                mono,
            },
            wrap: multiline.then_some(if last.w > 0.0 && !no_wrap {
                view.0.max(1.0)
            } else {
                f32::INFINITY
            }),
            multiline,
            across: !multiline || no_wrap,
            read_only,
            max_length,
        };
        if let Some(history) = ctx.histories.get_mut(&id) {
            history.1 = ctx.frames;
        }
        let set_by_access = ctx.access_value.take_if(|(target, _)| *target == id);
        if let Some((_, text)) = set_by_access.filter(|_| !read_only) {
            response.changed |= editor.set(ctx, text);
        }
        if cleared && !editor.value.is_empty() {
            editor.replace(ctx, 0..editor.value.len(), "", Join::Never);
            response.changed = true;
        }
        while let Some(at) = ctx.text_requests.iter().position(|(target, _)| *target == id) {
            let within = |range: Range<usize>| Cursor::span(range.start, range.end);
            match ctx.text_requests.remove(at).1 {
                TextRequest::Replace(range, text) => {
                    let range = within(range).clamp(editor.value).selection();
                    editor.replace(ctx, range, &text, Join::Never);
                    response.changed = true;
                }
                TextRequest::Select(range) => editor.cursor = within(range).clamp(editor.value),
            }
        }
        if focus_group && !disabled {
            (ctx.focus, ctx.focus_claimed) = (Some(id), true);
        }
        editor.relayout();
        let to_text =
            |(x, y): (f32, f32)| (x - last.x - inset + scroll.0, y - last.y - pad.1 + scroll.1);
        if let Some(at) = ctx.input.pointer.map(to_text).filter(|_| !disabled) {
            editor.pointer(ctx, id, at);
        }
        if let Some(at) = ctx.input.pointer.map(to_text).filter(|_| response.secondary_clicked) {
            editor.secondary(ctx, id, at);
        }
        if !disabled
            && !read_only
            && response.hovered
            && let (Some(text), Some(at)) = (
                ctx.input.dropped_text.clone(),
                ctx.input.pointer.map(to_text),
            )
        {
            response.changed |= editor.drop_text(ctx, id, at, &text);
        }
        if !disabled {
            ctx.editables.push(id);
        }
        if ctx.touch.long_press == Some(id)
            && let Some(at) = ctx.input.pointer.map(to_text)
        {
            editor.long_press(ctx, id, at);
        }
        let focused = ctx.focus == Some(id) && !disabled;
        if focused && ctx.touch.owner == Some(id) {
            editor.touch(ctx, to_text);
        }
        if let Some((_, command)) = ctx.edit_command.take_if(|(target, _)| *target == id) {
            editor.command(ctx, command, &mut response);
        }
        if focused {
            ctx.claim_keys(KeySet::EDITING);
        }
        if ctx.tabbed == Some(id) {
            ctx.tabbed = None;
            if !multiline {
                editor.cursor = Cursor::all(editor.value);
            }
        }
        if focused {
            editor.keys(ctx, &mut response);
        }
        if ctx.secondary == Some(id) || ctx.text_menu.is_some_and(|m| m.target == id) {
            let commands = editor.commands();
            ctx.text_menu = Some(TextMenu::input(id, commands, ctx.theme));
        }

        let cursor = editor.cursor;
        let filled = !editor.value.is_empty();
        let mut committed = None;
        let composition = (focused && !read_only && !ctx.input.preedit.is_empty()).then(|| {
            let from = ctx.strings.len() as u32;
            match editor.layout.password {
                true => masked(editor.value, |dots| ctx.strings.push_str(dots)),
                false => ctx.strings.push_str(editor.value),
            }
            committed = Some(from..ctx.strings.len() as u32);
            let marked = highlights.start as usize..highlights.end as usize;
            let input = (ctx.input.preedit.as_str(), ctx.input.preedit_cursor);
            editor.compose(&mut composed, input, &mut ctx.input_highlights[marked])
        });
        let caret_point = editor.caret_point();
        let advance = editor.layout.advance;
        let (rows, view, fits) = match (rows, max_rows) {
            (Some(least), Some(most)) => {
                let lines = editor.lines.len() as u32;
                let shown = lines.clamp(least, most.max(least));
                let height = line + advance * (shown - 1) as f32;
                (shown, (view.0, height), lines <= shown)
            }
            _ => (rows.unwrap_or(1), view, false),
        };
        let steered = focused && ctx.input.widget_keys().iter().any(|&key| moves_caret(key));
        let shown = composition.as_ref().map_or(("", 0), |composition| {
            (ctx.input.preedit.as_str(), composition.converting.end)
        });
        let pressing = ctx.input.pressed || ctx.input.down || ctx.input.released;
        let pressed = pressing || ctx.input.secondary;
        let followed = focused && last.w > 0.0 && ctx.followed.update(id, shown, pressed);
        let moved = response.changed || steered || followed || kept.is_some() && cursor != before;
        if moved {
            scroll = editor.scroll_to(caret_point, scroll, view, line);
        }
        if fits {
            scroll.1 = 0.0;
        }
        if moved || fits {
            let offset = if multiline { scroll.1 } else { scroll.0 };
            ctx.scroll.entry(id).or_default().offset = offset;
        }
        if let Some(x) = sideways.filter(|_| moved) {
            ctx.scroll.entry(x).or_default().offset = scroll.0;
        }
        let caret_rect = Rect::new(
            last.x + inset - scroll.0 + caret_point.0,
            last.y + pad.1 - scroll.1 + caret_point.1,
            CARET,
            line,
        );
        ctx.carets.insert(id, (cursor, caret_rect, ctx.frames));
        let keyed = !ctx.input.widget_keys().is_empty() && cursor != before;
        let composed_on = followed && composition.is_some();
        if multiline && max_rows.is_some() && (response.changed || keyed || composed_on) {
            ctx.reveal_caret = Some((id, caret_rect));
        }
        let typed = !ctx.input.widget_text().is_empty() || !ctx.input.widget_keys().is_empty();
        let collapsed = !cursor.has_selection();
        let keep =
            !collapsed || (!typed && (ctx.touch.long_press == Some(id) || ctx.touch.collapsed));
        if focused && ctx.touch.owner == Some(id) && keep && composition.is_none() {
            let origin = (last.x + inset - scroll.0, last.y + pad.1 - scroll.1);
            let range = cursor.selection();
            let ends = [range.start, range.end].map(|pos| {
                let (x, y) = match pos == cursor.caret {
                    true => editor.caret_point(),
                    false => editor.point(pos),
                };
                let (x, y) = (origin.0 + x, origin.1 + y);
                let inside = x >= last.x - 1.0
                    && x <= last.right() + 1.0
                    && y >= last.y - 1.0
                    && y + line <= last.bottom() + 1.0;
                inside.then_some((x, y, y + line))
            });
            ctx.touch.write(ctx.theme, true, ends, collapsed);
        }

        if response.hovered || response.pressed {
            ui.ctx.cursor = CursorIcon::Text;
        }
        let mut bars = [Some(id), sideways].into_iter().flatten();
        let over_bar = !disabled && bars.any(|bar| ui.ctx.hot == Some(thumb_id(bar)));
        let hover = ui.ctx.animate(id, 0, f32::from(response.hovered || over_bar));
        let ring = ui.ctx.animate(id, 1, if focused { 1.0 } else { 0.0 });
        let invalid = ui.invalid;
        let height = line + advance * (rows - 1) as f32;
        let min_width = match min_text > 0.0 {
            true => min_text + 2.0 * pad.0 + 2.0,
            false => 0.0,
        };
        let framed = |base: Style| {
            let base = base.w(width).min_w(min_width).px(pad.0);
            let base = base.h(tall.unwrap_or(Sizing::Fixed(height + 2.0 * pad.1)));
            let base = match unframed {
                true => base,
                false => (base.rounded(theme.radius).bg(theme.surface)).field_frame(
                    &theme,
                    (hover, ring, ring),
                    invalid,
                ),
            };
            base.dimmed(&theme, disabled)
        };
        let style = if bare {
            Style::default().w(width).h(height)
        } else if grouped {
            Style::default().w(Sizing::FILL).h(height + 2.0 * pad.1).py(pad.1)
        } else {
            framed(Style::default()).py(pad.1)
        };
        let scale = ui.ctx.scale;
        let px = (scroll_px(scroll.0, scale), scroll_px(scroll.1, scale));
        let scroll = (px.0 as f32 / scale, px.1 as f32 / scale);
        let extent = editor.extent();
        let start = composition.as_ref().map(|c| editor.point(c.range.start));
        let shown = (focused, composition.as_ref());
        let (element, text, placeholder_shown, caret) =
            editor.element(ui, (placeholder, highlights), shown, caret_point, scroll);
        let caret = start.map_or(caret, |(x, y)| {
            let (x, y) = ((x - scroll.0).max(0.0), (y - scroll.1).max(0.0));
            Rect::new(x, y, caret.w, caret.h)
        });
        ui.ctx.composed = composed;
        let muted = theme.muted_foreground;
        let glyph = size + 2.0;
        if grouped {
            let outer = ui.open(framed(Style::row().gap(theme.spacing)), Content::Box);
            if !disabled {
                ui.ctx.widgets.push((group, outer));
            }
            if let Some(icon) = icon {
                ui.icon_slot(&icon, glyph, muted);
            }
        }
        let node = ui.open(style, element);
        let n = &mut ui.ctx.tree.nodes[node as usize];
        n.extent = extent;
        n.scroll = px;
        ui.ctx.scrollers.push((id, node, !multiline));
        if let Some(x) = sideways {
            ui.ctx.scrollers.push((x, node, true));
        }
        ui.interactive(id, node);
        if multiline {
            ui.scrollbar(id, state, corner, Scrollbar::Hover);
        }
        if let (Some(x), Some(x_state)) = (sideways, x_state) {
            ui.scrollbar(x, x_state, corner, Scrollbar::Hover);
        }
        ui.ctx.tree.close();
        if focused && !read_only {
            ui.ctx.ime = Some(ImeTarget { id, node, caret });
        }
        ui.ctx.tree.set_baseline(node, crate::paint::baseline_in(&metrics, line));
        if grouped {
            if clearable && !read_only && filled {
                let color = if clear_hover { theme.foreground } else { muted };
                let button = ui.icon_leaf(IconName::Close, glyph, color);
                if !disabled {
                    ui.ctx.widgets.push((clear, button));
                    ui.ctx.focusables.push((clear, button));
                    if clear_hover {
                        ui.ctx.cursor = CursorIcon::Pointer;
                    }
                }
                let label = ui.push_text(ui.ctx.locale().clear);
                let access = ui.describe(clear, button, accesskit::Role::Button);
                (access.label, access.disabled) = (label, disabled);
            }
            if revealable {
                let color = if reveal_hover {
                    theme.foreground
                } else {
                    muted
                };
                let icon = if revealed {
                    IconName::EyeOff
                } else {
                    IconName::Eye
                };
                let button = ui.icon_leaf(icon, glyph, color);
                if !disabled {
                    ui.ctx.widgets.push((reveal, button));
                    ui.ctx.focusables.push((reveal, button));
                    if reveal_hover {
                        ui.ctx.cursor = CursorIcon::Pointer;
                    }
                }
                let locale = ui.ctx.locale();
                let label = if revealed {
                    locale.hide_password
                } else {
                    locale.show_password
                };
                let label = ui.push_text(label);
                let access = ui.describe(reveal, button, accesskit::Role::Button);
                (access.label, access.disabled) = (label, disabled);
                access.toggled = Some(revealed);
            }
            if let Some(icon) = icon_end {
                ui.icon_slot(&icon, glyph, muted);
            }
            ui.ctx.tree.close();
        }
        let role = if bare {
            accesskit::Role::ComboBox
        } else if password {
            accesskit::Role::PasswordInput
        } else if multiline {
            accesskit::Role::MultilineTextInput
        } else {
            accesskit::Role::TextInput
        };
        let access = ui.describe(id, node, role);
        if placeholder_shown {
            access.placeholder = text;
        } else {
            access.value = committed.unwrap_or(text);
        }
        (access.disabled, access.read_only) = (disabled, read_only);
        response
    }
}

/// The focused input whose caret was last brought into view, and the composition it showed.
#[derive(Default)]
pub(crate) struct Followed {
    pub(crate) input: Option<Id>,
    preedit: String,
    /// Where the caret was in the text while composing.
    at: usize,
}

impl Followed {
    /// Records what `id` shows, and returns whether that calls for bringing its caret into view:
    /// the focus arrived other than by a press, or the composition changed.
    fn update(&mut self, id: Id, (preedit, at): (&str, usize), pressed: bool) -> bool {
        let arrived = self.input != Some(id) && !pressed;
        let composed = self.preedit != preedit || self.at != at;
        (self.input, self.at) = (Some(id), at);
        self.preedit.clear();
        self.preedit.push_str(preedit);
        arrived || composed
    }
}

/// Whether `key` moves the caret, which shows it even where the key leaves it in place.
fn moves_caret(key: Key) -> bool {
    matches!(
        key,
        Key::Left
            | Key::Right
            | Key::Up
            | Key::Down
            | Key::WordLeft
            | Key::WordRight
            | Key::Home
            | Key::End
    )
}

#[cfg(test)]
mod tests {
    use crate::app::App;
    use crate::context::Context;
    use crate::offscreen::Offscreen;
    use crate::theme::Theme;
    use crate::ui::Ui;

    #[test]
    fn clearable_and_revealable_are_keyboard_focusable() {
        let mut target = Offscreen::new(400.0, 200.0, 1.0).unwrap();
        let mut ctx = Context::new(Theme::light());
        struct Harness(String);
        impl App for Harness {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                ui.text_input(&mut self.0).password().clearable().revealable();
            }
        }
        let mut app = Harness("secret".to_owned());
        ctx.frame(&mut target, &mut app);
        let buttons: Vec<_> = ctx
            .access
            .iter()
            .filter(|a| a.role == accesskit::Role::Button)
            .map(|a| a.id)
            .collect();
        assert_eq!(buttons.len(), 2, "expected clear and reveal buttons");
        for id in buttons {
            assert!(
                ctx.focusables.iter().any(|&(f, _)| f == id),
                "button {id:?} missing from focusables"
            );
        }
    }
}
