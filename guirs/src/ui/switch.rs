use std::fmt::Display;
use std::ops::Range;

use super::{Element, Kind, Response, Ui, Widget};
use crate::element::Content;
use crate::style::{Length, Style};

const TRACK_WIDTH: f32 = 36.0;
const LABEL_GAP: f32 = 8.0;

documented! {
    "A switch, declared with [`Ui::switch`]."; "# let mut sync = true;"; "ui.switch(&mut sync, \"Sync\").tooltip(\"Keep this device in sync\");";
    #[derive(Debug)]
    pub struct Switch<'v> {
        on: &'v mut bool,
        text: Range<u32>,
        min_width: f32,
        min_height: f32,
    }
}

impl<'a> Ui<'a> {
    documented! {
        "A switch that toggles `on` when clicked, or with Space while focused."; "# let mut autosave = true;"; "if ui.switch(&mut autosave, \"Autosave\").changed() {\n    // Store the new setting.\n}";
        pub fn switch<'u>(
            &'u mut self,
            on: &'u mut bool,
            text: impl Display,
        ) -> Element<'u, 'a, Switch<'u>> {
            let text = self.push_text(text);
            let switch = Switch {
                on,
                text,
                min_width: 0.0,
                min_height: 0.0,
            };
            Element::new(self, switch)
        }
    }
}

impl Element<'_, '_, Switch<'_>> {
    self_method! { (self); doc "Sets the minimum layout and pointer-target width in logical pixels, including any label.\nEnlarging a switch without a label centers the track horizontally without resizing it.\nA non-positive or non-finite width removes the minimum."; setup "# let mut sync = true;"; ex "ui.switch(&mut sync, \"\").min_w(72).min_h(40).aria_label(\"Sync\");";
        min_w(width: impl Length) {
            self.with(|switch| switch.min_width = target_min(width))
        }
    }

    self_method! { (self); doc "Sets the minimum layout and pointer-target height in logical pixels. The track and any\nlabel stay vertically centered without growing. A non-positive or non-finite height\nremoves the minimum."; setup "# let mut autosave = true;"; ex "ui.switch(&mut autosave, \"Autosave\").min_h(40);";
        min_h(height: impl Length) {
            self.with(|switch| switch.min_height = target_min(height))
        }
    }
}

fn target_min(size: impl Length) -> f32 {
    let size = size.px();
    if size.is_finite() { size.max(0.0) } else { 0.0 }
}

impl Widget for Switch<'_> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let theme = ui.ctx.theme;
        let mut style = Style::row()
            .gap(LABEL_GAP)
            .min_w(self.min_width)
            .min_h(self.min_height)
            .dimmed(&theme, ui.disabled);
        if self.text.is_empty() && self.min_width > TRACK_WIDTH + LABEL_GAP {
            style = style.gap(0).justify_center();
        }
        let mut c = ui.chrome(Kind::Switch, accesskit::Role::Switch, style);
        if c.response.clicked || c.activated {
            *self.on = !*self.on;
            c.response.changed = true;
        }
        let on = ui.anim(&mut c, if *self.on { 1.0 } else { 0.0 });
        let hovered = c.response.hovered && !c.disabled;
        let hover = ui.fade(&mut c, hovered);
        let pressed = c.response.pressed && !c.disabled;
        let press = ui.fade(&mut c, pressed);
        let track = ui.leaf(
            Style::default().w(TRACK_WIDTH).h(20).rounded(10).focus_ring(&theme, c.ring),
            (0.0, 0.0),
            Content::Switch { on, hover, press },
        );
        ui.text_leaf_range(self.text.clone(), theme.font_size, theme.foreground, false);
        // An enlarged switch shows the ring around the track alone, so Tab rests on it.
        if self.min_width > 0.0 || self.min_height > 0.0 {
            ui.stop_at(&mut c, track);
        }
        let on = *self.on;
        ui.end(c, |a| {
            (a.label, a.toggled) = (self.text, Some(on));
        })
    }
}
