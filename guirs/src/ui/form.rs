//! Forms and fields.

use std::fmt::Display;
use std::ops::Range;

use guirs_render::{Color, Font, FontWeight};

use super::{Kind, TextSpec, Ui};
use crate::access::Access;
use crate::element::Content;
use crate::id::Id;
use crate::style::{Align, Sizing, Style};

/// Gap between a label and the required asterisk, in logical pixels.
const STAR_GAP: f32 = 2.0;

documented! {
    "A form field made by [`Ui::field`]."; "# let mut email = String::new();"; "ui.field(\"Email\").description(\"For receipts.\").children(|ui| {\n    ui.text_input(&mut email);\n});";
    #[must_use = "a field is placed by `children`"]
    pub struct Field<'u, 'a> {
        ui: &'u mut Ui<'a>,
        label: Range<u32>,
        description: Option<Range<u32>>,
        error: Option<Range<u32>>,
        /// An error also frames the control in the danger color.
        error_frame: bool,
        required: bool,
    }
}

/// Whether two controls are choices of one set.
fn alike(a: &Access, b: &Access) -> bool {
    match a.owner {
        Some(owner) => b.owner == Some(owner),
        None => a.role == accesskit::Role::RadioButton && b.role == a.role,
    }
}

impl<'a> Ui<'a> {
    documented! {
        "A labelled field for the control declared by its `children`. The label names the control\nfor assistive technology and focuses it on click. It sits above the control, or beside it\nin a [`form`](Ui::form)."; "# let mut name = String::new();"; "ui.field(\"Name\").children(|ui| {\n    ui.text_input(&mut name).placeholder(\"Ada Lovelace\");\n});";
        pub fn field(&mut self, label: impl Display) -> Field<'_, 'a> {
            let label = self.push_text(label);
            Field {
                ui: self,
                label,
                description: None,
                error: None,
                error_frame: true,
                required: false,
            }
        }
    }

    documented! {
        "A form whose [`field`](Ui::field) labels form a right-aligned column, as wide as the\nwidest, beside the controls."; "# let (mut name, mut sound) = (String::new(), true);"; "ui.form().children(|ui| {\n    ui.field(\"Name\").children(|ui| {\n        ui.text_input(&mut name);\n    });\n    ui.field(\"Sound\").children(|ui| {\n        ui.switch(&mut sound, \"Play sounds\");\n    });\n});";
        pub fn form(&mut self) -> Form<'_, 'a> {
            Form { ui: self }
        }
    }
}

impl<'a> Field<'_, 'a> {
    mut_method! {
        (mut self); doc "A note below the control."; setup "# let mut find = String::new();"; ex "ui.field(\"Find\").description(\"Matches are case-sensitive.\").children(|ui| {\n    ui.text_input(&mut find);\n});";
        description(text: impl Display) {
            self.description = Some(self.ui.push_text(text));
            self
        }
    }

    mut_method! {
        (mut self); doc "An error in the danger color below the control, whose value is reported as invalid. Text\ninputs, selects, comboboxes and pickers in the field also take the danger color in their\nborder and focus ring, unless [`error_frame`](Field::error_frame) turns that off. Pass it\nonly while there is one, as with [`when_some`](Field::when_some)."; setup "# let mut email = String::from(\"ada\");"; ex "let problem = (!email.contains('@')).then_some(\"Enter an email address.\");\nui.field(\"Email\").when_some(problem, |f, p| f.error(p)).children(|ui| {\n    ui.text_input(&mut email);\n});";
        error(text: impl Display) {
            self.error = Some(self.ui.push_text(text));
            self
        }
    }

    mut_method! {
        (mut self); doc "Whether an [`error`](Field::error) also frames the control in the danger color; on by\ndefault. Off, only the message below the control shows the error."; setup "# let mut email = String::from(\"ada\");"; ex "let problem = (!email.contains('@')).then_some(\"Enter an email address.\");\nlet field = ui.field(\"Email\").error_frame(false);\nfield.when_some(problem, |f, p| f.error(p)).children(|ui| {\n    ui.text_input(&mut email);\n});";
        error_frame(on: bool) {
            self.error_frame = on;
            self
        }
    }

    mut_method! {
        (mut self); doc "Adds an asterisk to the label and reports the control as required. The application still\nchecks the value."; setup "# let mut name = String::new();"; ex "let problem = name.is_empty().then_some(\"Enter a name.\");\nui.field(\"Name\").required().when_some(problem, |f, p| f.error(p)).children(|ui| {\n    ui.text_input(&mut name);\n});";
        required() {
            self.required = true;
            self
        }
    }

    self_method! { (self); doc "Applies `f` when `condition` is true."; setup "# let mut email = String::new();\n# let checkout = true;"; ex "ui.field(\"Email\").when(checkout, |f| f.required()).children(|ui| {\n    ui.text_input(&mut email);\n});";
        when(condition: bool, f: impl FnOnce(Self) -> Self) {
            if condition { f(self) } else { self }
        }
    }

    documented! {
        "Applies `f` to the value when there is one."; "# let mut age = 20_u32;"; "let hint = (age < 18).then_some(\"Parental consent needed.\");\nui.field(\"Age\").when_some(hint, |f, h| f.description(h)).children(|ui| {\n    ui.number_input(&mut age, 0..=120);\n});";
        pub fn when_some<T>(self, value: Option<T>, f: impl FnOnce(Self, T) -> Self) -> Self {
            match value {
                Some(v) => f(self, v),
                None => self,
            }
        }
    }

    documented! {
        "Places the field with the control declared by `f`, and returns the result of `f`."; "# let mut plan = 0;"; "let changed = ui.field(\"Plan\").children(|ui| {\n    ui.select(&mut plan, &[(0, \"Free\"), (1, \"Pro\")]).changed()\n});";
        pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
            let Field {
                ui,
                label,
                description,
                error,
                error_frame,
                required,
            } = self;
            let t = ui.ctx.theme;
            let id = ui.next_id(Kind::Field);
            let size = ui.text_size.unwrap_or(t.font_size);
            let form = ui.form;
            let gap = t.spacing * 0.75;
            let outer = match form {
                Some(_) => Style::row().w_fill().gap(t.spacing * 1.5).items_start(),
                None => Style::column().w_fill().gap(gap),
            };
            ui.open(outer, Content::Box);
            let result = ui.nested(id, |ui| {
                let label_id = ui.next_id(Kind::Text);
                let clicked = ui.respond(label_id).clicked;
                let label_node = match form {
                    Some((width, _)) => {
                        let text = &ui.ctx.strings[label.start as usize..label.end as usize];
                        let mut measured = ui.label_width(text, size);
                        if required {
                            measured += STAR_GAP + ui.label_width("*", size);
                        }
                        if let Some(form) = &mut ui.form {
                            form.1 = form.1.max(measured);
                        }
                        let top = ((t.control_height - ui.glyph_height(size)) / 2.0).max(0.0);
                        let column = Style::row().w(width.max(measured)).justify_end().pt(top);
                        ui.open(column, Content::Box);
                        let node = ui.field_label(label.clone(), size, required);
                        ui.ctx.tree.close();
                        node
                    }
                    None => ui.field_label(label.clone(), size, required),
                };
                ui.ctx.widgets.push((label_id, label_node));
                ui.open(Style::column().w_fill().gap(gap), Content::Box);
                let (focusables, accesses) = (ui.ctx.focusables.len(), ui.ctx.access.len());
                ui.ctx.first_control = None;
                let invalid = std::mem::replace(&mut ui.invalid, error.is_some() && error_frame);
                let result = f(ui);
                ui.invalid = invalid;
                let stop = (ui.ctx.focusables[focusables..].iter())
                    .map(|&(id, _)| id)
                    .find(|id| !ui.ctx.tab_skipped.contains(id));
                let first = ui.ctx.first_control;
                let muted = t.muted_foreground;
                if let Some(text) = description.clone() {
                    ui.text_from(text).text_sm().text_color(muted);
                }
                if let Some(text) = error.clone() {
                    ui.text_from(text).text_sm().text_color(t.danger);
                }
                ui.ctx.tree.close();
                let declared = &ui.ctx.access[accesses..];
                let find = |id: Option<Id>| declared.iter().position(|a| Some(a.id) == id);
                let at = match (find(first), find(stop)) {
                    (Some(first), Some(stop)) if alike(&declared[first], &declared[stop]) => Some(stop),
                    (first, stop) => first.or(stop),
                };
                let target = at.map_or(stop, |at| Some(declared[at].id));
                let usable =
                    |id: &Id| ui.ctx.focusables[focusables..].iter().any(|(stop, _)| stop == id);
                if clicked
                    && at.is_none_or(|i| !declared[i].disabled)
                    && let Some(target) = target.filter(usable)
                {
                    ui.ctx.focus = Some(target);
                    ui.ctx.focus_visible = true;
                }
                let declared = &mut ui.ctx.access[accesses..];
                if let Some(at) = at {
                    let owner = declared[at].owner;
                    let whole = declared.iter().position(|a| Some(a.id) == owner);
                    let named = &mut declared[whole.unwrap_or(at)];
                    if named.label.is_empty() {
                        named.label = label.clone();
                    }
                    let access = &mut declared[at];
                    let help = description.clone().filter(|_| access.description.is_empty());
                    if let Some(text) = error.clone().or(help) {
                        access.description = text;
                    }
                    access.invalid = error.is_some();
                    access.required = required;
                }
                result
            });
            ui.ctx.tree.close();
            result
        }
    }
}

impl Ui<'_> {
    fn label_width(&self, text: &str, size: f32) -> f32 {
        self.renderer.font_system().measure(label_font(size), text).ceil()
    }

    /// A required label gets a danger-colored asterisk. Returns the text node.
    fn field_label(&mut self, text: Range<u32>, size: f32, required: bool) -> u32 {
        if !required {
            return self.label_leaf(text, size);
        }
        let danger = self.ctx.theme.danger;
        self.open(Style::row().gap(STAR_GAP), Content::Box);
        let node = self.label_leaf(text, size);
        let star = self.push_text("*");
        self.label_text(star, size, danger, false);
        self.ctx.tree.close();
        node
    }

    fn label_leaf(&mut self, text: Range<u32>, size: f32) -> u32 {
        let color = self.text_color.unwrap_or(self.ctx.theme.foreground);
        self.label_text(text, size, color, false)
    }

    pub(super) fn label_text(
        &mut self,
        text: Range<u32>,
        size: f32,
        color: Color,
        wrap: bool,
    ) -> u32 {
        self.text_node(TextSpec {
            text,
            font: label_font(size),
            color,
            wrap,
            line_clamp: None,
            shrink: false,
            line_height: None,
            align: Align::Start,
            width: Sizing::Fit,
            decorations: Default::default(),
        })
    }
}

/// A label is a little heavier than the text around it, not bold.
fn label_font(size: f32) -> Font {
    Font::ui(size).weight(FontWeight::MEDIUM)
}

documented! {
    "A form made by [`Ui::form`]."; "# let mut city = String::new();"; "ui.form().children(|ui| {\n    ui.field(\"City\").children(|ui| {\n        ui.text_input(&mut city);\n    });\n});";
    #[must_use = "a form is placed by `children`"]
    pub struct Form<'u, 'a> {
        ui: &'u mut Ui<'a>,
    }
}

impl<'a> Form<'_, 'a> {
    documented! {
        "Places the form with the fields declared by `f`, and returns the result of `f`."; "# let (mut user, mut password) = (String::new(), String::new());"; "ui.form().children(|ui| {\n    ui.field(\"User\").children(|ui| {\n        ui.text_input(&mut user);\n    });\n    ui.field(\"Password\").children(|ui| {\n        ui.text_input(&mut password);\n    });\n});";
        pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
            let ui = self.ui;
            let gap = ui.ctx.theme.spacing * 1.5;
            let id = ui.next_id(Kind::Container);
            let frame = ui.ctx.frames;
            let width = ui.ctx.forms.get(&id).map_or(0.0, |&(w, _)| w);
            ui.open(Style::column().w_fill().gap(gap), Content::Box);
            let outer = ui.form.replace((width, 0.0));
            let result = ui.nested(id, f);
            let widest = ui.form.map_or(0.0, |(_, widest)| widest);
            ui.form = outer;
            if widest != width {
                ui.ctx.relayout = true;
            }
            ui.ctx.forms.insert(id, (widest, frame));
            ui.ctx.tree.close();
            result
        }
    }
}
