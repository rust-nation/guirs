//! Accordions: sections under one another, one open at a time unless told otherwise.

use std::fmt::Display;
use std::ops::Range;

use super::collapsible::{ARROW, REVEAL};
use super::{Kind, Spec, Ui};
use crate::element::Content;
use crate::id::Id;
use crate::input::{Key, KeySet};
use crate::style::{Edges, ITEM_PADDING, Style};

documented! {
    "An accordion being declared; created by [`Ui::accordion`]."; "ui.accordion().children(|a| {\n    a.item(\"Is it free?\").children(|ui| {\n        ui.text(\"Yes, under the Apache 2.0 license.\");\n    });\n    a.item(\"Which platforms?\").children(|ui| {\n        ui.text(\"macOS, Windows and Linux.\");\n    });\n});";
    #[must_use = "an accordion is declared by `children`"]
    pub struct Accordion<'u, 'a> {
        ui: &'u mut Ui<'a>,
        multiple: bool,
        value: Option<&'u mut Option<usize>>,
        default_open: Option<usize>,
    }
}

impl<'a> Ui<'a> {
    documented! {
        "A list of sections, each a title that shows or hides its content when clicked, or with\nSpace or Enter while focused. Opening one closes the one that was open; clicking the open\none closes it. All start closed, and the framework keeps which is open.\n\nUp and Down move between the titles, Home and End go to the first and the last. For one\nsection on its own, use [`Ui::collapsible`]."; "ui.accordion().children(|a| {\n    a.item(\"Shipping\").children(|ui| {\n        ui.text(\"Three to five working days.\");\n    });\n    a.item(\"Returns\").children(|ui| {\n        ui.text(\"Within 30 days.\");\n    });\n});";
        pub fn accordion(&mut self) -> Accordion<'_, 'a> {
            Accordion {
                ui: self,
                multiple: false,
                value: None,
                default_open: None,
            }
        }
    }
}

impl<'u, 'a> Accordion<'u, 'a> {
    mut_method! {
        (mut self); doc "Lets several sections be open at once: each opens and closes on its own."; ex "ui.accordion().multiple().children(|a| {\n    a.item(\"Appearance\").children(|ui| {\n        ui.text(\"Follows the system.\");\n    });\n    a.item(\"Language\").children(|ui| {\n        ui.text(\"English\");\n    });\n});";
        multiple() {
            self.multiple = true;
            self
        }
    }

    mut_method! {
        (mut self); doc "Keeps which section is open in `value`, as its position from 0, or `None` for none: the\napplication can read it and set it. Without this the framework keeps it. It has no effect\nwhen several sections may be open."; setup "# let mut open = Some(1);"; ex "ui.accordion().value(&mut open).children(|a| {\n    a.item(\"Account\").children(|ui| {\n        ui.text(\"Signed in\");\n    });\n    a.item(\"Billing\").children(|ui| {\n        ui.text(\"No invoices yet\");\n    });\n});\nif ui.button(\"Close all\").clicked() {\n    open = None;\n}";
        value(value: &'u mut Option<usize>) {
            self.value = Some(value);
            self
        }
    }

    mut_method! {
        (mut self); doc "The section that is open the first time the accordion appears, as its position from 0."; ex "ui.accordion().default_open(0).children(|a| {\n    a.item(\"Overview\").children(|ui| {\n        ui.text(\"Shown at first\");\n    });\n    a.item(\"Details\").children(|ui| {\n        ui.text(\"Closed at first\");\n    });\n});";
        default_open(index: usize) {
            self.default_open = Some(index);
            self
        }
    }

    documented! {
        "Places the accordion; `f` declares its sections with [`AccordionUi::item`]. Returns the\nresult of `f`."; "let count = ui.accordion().children(|a| {\n    a.item(\"First\").children(|ui| {\n        ui.text(\"One\");\n    });\n    a.item(\"Second\").children(|ui| {\n        ui.text(\"Two\");\n    });\n    2\n});\nui.text(format_args!(\"{count} sections\"));";
        pub fn children<R>(self, f: impl FnOnce(&mut AccordionUi<'_, 'a>) -> R) -> R {
            let Accordion {
                ui,
                multiple,
                value,
                default_open,
            } = self;
            let group = ui.next_id(Kind::Accordion);
            let kept = ui.local((group, "open"), || default_open);
            let before = match &value {
                Some(value) => **value,
                None => kept,
            };
            let node = ui.open(Style::column().w_fill(), Content::Box);
            let (result, open, count, focused) = ui.nested(group, |ui| {
                let mut sections = AccordionUi {
                    ui,
                    multiple,
                    default_open,
                    open: before,
                    count: 0,
                    focused: None,
                };
                let result = f(&mut sections);
                (result, sections.open, sections.count, sections.focused)
            });
            ui.ctx.tree.close();
            ui.describe(group, node, accesskit::Role::Group);
            if open != before {
                match value {
                    Some(value) => *value = open,
                    None => ui.local_mut((group, "open"), || default_open, |kept| *kept = open),
                }
            }
            if let Some(at) = focused {
                let mut to = at;
                for &key in ui.ctx.input.widget_keys() {
                    to = match key {
                        Key::Up => to.saturating_sub(1),
                        Key::Down => (to + 1).min(count - 1),
                        Key::Home => 0,
                        Key::End => count - 1,
                        _ => to,
                    };
                }
                if to != at {
                    let ctx = &mut *ui.ctx;
                    ctx.focus = Some(header_id(group, to));
                    (ctx.focus_visible, ctx.reveal_focus) = (true, true);
                }
            }
            result
        }
    }
}

/// The id of the title of section `index` of the accordion `group`.
fn header_id(group: Id, index: usize) -> Id {
    group.with((Kind::Collapse as u8, index as u32))
}

documented! {
    "Declares the sections of an accordion; passed to the closure of [`Accordion::children`]."; "ui.accordion().children(|a| {\n    for (question, answer) in [(\"Why?\", \"Because.\"), (\"How?\", \"Like this.\")] {\n        a.item(question).children(|ui| {\n            ui.text(answer);\n        });\n    }\n});";
    pub struct AccordionUi<'t, 'a> {
        ui: &'t mut Ui<'a>,
        multiple: bool,
        default_open: Option<usize>,
        /// The open section, unless several may be open.
        open: Option<usize>,
        /// Sections declared so far.
        count: usize,
        /// The section whose title has the keyboard focus.
        focused: Option<usize>,
    }
}

impl<'a> AccordionUi<'_, 'a> {
    documented! {
        "A section titled `title`, closed unless it is the open one."; "ui.accordion().children(|a| {\n    a.item(\"Notes\").children(|ui| {\n        ui.text(\"Nothing yet\");\n    });\n});";
        pub fn item<'s>(&'s mut self, title: impl Display) -> AccordionItem<'s, 'a> {
            let title = self.ui.push_text(title);
            let ui: &'s mut Ui<'a> = &mut *self.ui;
            AccordionItem {
                ui,
                title,
                multiple: self.multiple,
                default_open: self.default_open,
                open: &mut self.open,
                count: &mut self.count,
                focused: &mut self.focused,
            }
        }
    }
}

documented! {
    "A section of an accordion being declared; created by [`AccordionUi::item`]."; "ui.accordion().children(|a| {\n    let shown = a.item(\"Logs\").children(|ui| {\n        ui.text(\"No errors\");\n    });\n    let _ = shown.is_some();\n});";
    #[must_use = "a section is declared by `children`"]
    pub struct AccordionItem<'s, 'a> {
        ui: &'s mut Ui<'a>,
        title: Range<u32>,
        multiple: bool,
        default_open: Option<usize>,
        open: &'s mut Option<usize>,
        count: &'s mut usize,
        focused: &'s mut Option<usize>,
    }
}

impl<'a> AccordionItem<'_, 'a> {
    documented! {
        "Places the section; `f` declares its content while open. Returns the result of `f`, or\n`None` while closed. The height follows the theme's motion when the section opens or\ncloses, and `f` still runs until the closing transition has finished."; "ui.accordion().default_open(0).children(|a| {\n    let lines = a.item(\"Summary\").children(|ui| {\n        ui.text(\"All good\");\n        1\n    });\n    assert!(lines.is_none() || lines == Some(1));\n});";
        pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> Option<R> {
            let ui = self.ui;
            let index = *self.count;
            *self.count += 1;
            let frame = ui.ctx.frames;
            let theme = ui.ctx.theme;
            let disabled = ui.disabled;
            let keys = KeySet::ACTIVATE.union(KeySet::of(&[
                Key::Up,
                Key::Down,
                Key::Home,
                Key::End,
            ]));
            let spec = Spec::default().keys(keys);
            let base = Style::item(&theme, 0.0).dimmed(&theme, disabled);
            let mut c = ui.chrome_with(spec, Kind::Collapse, accesskit::Role::Button, base);
            let id = c.id;
            let mut open = match self.multiple {
                true => {
                    let starts = self.default_open == Some(index);
                    let entry = ui.ctx.toggles.entry(id).or_insert((starts, frame));
                    entry.1 = frame;
                    entry.0
                }
                false => *self.open == Some(index),
            };
            if c.focused {
                *self.focused = Some(index);
            }
            if c.response.clicked || c.activated {
                open = !open;
                match self.multiple {
                    true => {
                        ui.ctx.toggles.insert(id, (open, frame));
                    }
                    false => *self.open = open.then_some(index),
                }
            }
            let turn = match open {
                true => ui.anim_slower(&mut c, 1.0, REVEAL),
                false => ui.anim_slower(&mut c, 0.0, REVEAL),
            };
            let hovered = c.response.hovered;
            let hover = ui.anim(&mut c, if hovered { 1.0 } else { 0.0 });
            if index > 0 {
                ui.separator();
            }
            ui.open(Style::column().w_fill(), Content::Box);
            let ring = c.ring;
            ui.restyle(
                &c,
                Style::item(&theme, hover)
                    .focus_ring(&theme, ring)
                    .dimmed(&theme, disabled),
            );
            ui.nested(id, |ui| {
                ui.text_from(self.title.clone()).font_medium().truncate().w_fill();
                ui.chevron(
                    ARROW,
                    std::f32::consts::FRAC_PI_2 + turn * std::f32::consts::PI,
                );
                ui.part_of_parent();
            });
            let expanded = open;
            ui.end(c, |a| {
                (a.label, a.expanded) = (self.title, Some(expanded));
            });
            ui.ctx.tree.close();
            let body = Style::column().w_fill().gap(theme.spacing).padding(Edges {
                left: ITEM_PADDING,
                right: ITEM_PADDING,
                top: 0.0,
                bottom: 10.0,
            });
            ui.nested(id, |ui| ui.revealed(id.with("body"), (open, turn), body, f))
        }
    }
}
