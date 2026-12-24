//! Checkbox.

use std::fmt::Display;
use std::ops::Range;

use super::{Element, Kind, Response, Ui, Widget};
use crate::element::Content;
use crate::style::Style;

documented! {
    "A checkbox, declared with [`Ui::checkbox`] and set up through [`Element`]."; "# let mut remember = true;"; "ui.checkbox(&mut remember, \"Remember me\").disabled(true);";
    #[derive(Debug)]
    pub struct Checkbox<'v> {
        checked: &'v mut bool,
        text: Range<u32>,
        indeterminate: bool,
    }
}

impl<'a> Ui<'a> {
    documented! {
        "A checkbox that toggles `checked` when clicked, or with Space while focused."; "# let mut agreed = false;"; "ui.checkbox(&mut agreed, \"I accept the terms\");\nui.button(\"Continue\").primary().disabled(!agreed);";
        pub fn checkbox<'u>(
            &'u mut self,
            checked: &'u mut bool,
            text: impl Display,
        ) -> Element<'u, 'a, Checkbox<'u>> {
            let text = self.push_text(text);
            let checkbox = Checkbox {
                checked,
                text,
                indeterminate: false,
            };
            Element::new(self, checkbox)
        }
    }
}

impl Element<'_, '_, Checkbox<'_>> {
    self_method! { (self); doc "Shows a dash instead of the check mark while `indeterminate` is true.\n\nThe box is then neither checked nor unchecked, like a \"select all\" box when only some of\nits items are selected. Clicking an indeterminate checkbox checks it."; setup "# let mut items = [true, false, true];"; ex "let count = items.iter().filter(|on| **on).count();\nlet mut all = count == items.len();\nlet some = count > 0 && !all;\nif ui.checkbox(&mut all, \"Select all\").indeterminate(some).changed() {\n    items.fill(all);\n}";
        indeterminate(indeterminate: bool) {
            self.with(|c| c.indeterminate = indeterminate)
        }
    }
}

impl Widget for Checkbox<'_> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let theme = ui.ctx.theme;
        let style = Style::row().gap(8).dimmed(&theme, ui.disabled);
        let mut c = ui.chrome(Kind::Check, accesskit::Role::CheckBox, style);
        if c.response.clicked || c.activated {
            *self.checked = self.indeterminate || !*self.checked;
            c.response.changed = true;
        }
        let mixed = self.indeterminate && !c.response.changed;
        let filled = *self.checked || mixed;
        let checked = ui.anim(&mut c, if filled { 1.0 } else { 0.0 });
        let mixed_t = ui.anim(&mut c, if mixed { 1.0 } else { 0.0 });
        let hovered = c.response.hovered && !c.disabled;
        let hover = ui.fade(&mut c, hovered);
        let size = theme.font_size + 2.0;
        ui.leaf(
            Style::default()
                .w(size)
                .h(size)
                .rounded(theme.radius_sm)
                .focus_ring(&theme, c.ring),
            (0.0, 0.0),
            Content::Check {
                checked,
                mixed: mixed_t,
                hover,
            },
        );
        ui.text_leaf_range(self.text.clone(), theme.font_size, theme.foreground, false);
        let on = *self.checked;
        ui.end(c, |a| {
            (a.label, a.toggled) = (self.text, Some(on));
            a.mixed = mixed;
        })
    }
}
