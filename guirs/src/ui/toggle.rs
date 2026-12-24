//! Toggle: a button that stays pressed.

use std::fmt::Display;
use std::ops::Range;

use super::{Element, IconSource, Kind, Register, Response, Size, Spec, Ui, Widget};
use crate::style::Style;

documented! {
    "A toggle, declared with [`Ui::toggle`] and set up through [`Element`]."; "# let mut starred = false;"; "ui.toggle(&mut starred, \"Starred\").icon(IconName::Star).outline();";
    #[derive(Debug)]
    pub struct Toggle<'v> {
        pressed: &'v mut bool,
        text: Range<u32>,
        outline: bool,
        size: Size,
        icon: Option<IconSource>,
        icon_only: bool,
    }
}

impl<'a> Ui<'a> {
    documented! {
        "A button that stays pressed: a click, Space or Enter flips `pressed`. For an option that\napplies at once and reads as a state of what is shown, such as bold text or a pinned\npanel; a [`switch`](Ui::switch) suits a setting, and [`tabs`](Ui::tabs) a choice of one."; "# let mut bold = false;"; "if ui.toggle(&mut bold, \"Bold\").changed() {\n    // Apply the style to the selection.\n}";
        pub fn toggle<'u>(
            &'u mut self,
            pressed: &'u mut bool,
            text: impl Display,
        ) -> Element<'u, 'a, Toggle<'u>> {
            let text = self.push_text(text);
            let toggle = Toggle {
                pressed,
                text,
                outline: false,
                size: Size::Medium,
                icon: None,
                icon_only: false,
            };
            Element::new(self, toggle)
        }
    }
}

impl Element<'_, '_, Toggle<'_>> {
    self_method! { (self); doc "A border around it, for a toggle that stands alone."; setup "# let mut pinned = false;"; ex "ui.toggle(&mut pinned, \"Pinned\").outline();";
        outline() {
            self.with(|t| t.outline = true)
        }
    }

    self_method! { (self); doc "The small size."; setup "# let mut wrap = true;"; ex "ui.toggle(&mut wrap, \"Wrap lines\").small();";
        small() {
            self.with(|t| t.size = Size::Small)
        }
    }

    self_method! { (self); doc "The large size."; setup "# let mut wrap = true;"; ex "ui.toggle(&mut wrap, \"Wrap lines\").large();";
        large() {
            self.with(|t| t.size = Size::Large)
        }
    }

    self_method! { (self); doc "The icon before the text."; setup "# let mut locked = false;"; ex "ui.toggle(&mut locked, \"Locked\").icon(IconName::Lock);";
        icon(icon: impl Into<IconSource>) {
            self.with(|t| t.icon = Some(icon.into()))
        }
    }

    self_method! { (self); doc "Shows only the icon, in a square. The text still names the toggle to screen readers; add\na [tooltip](Element::tooltip) for everyone else."; setup "# let mut starred = false;"; ex "ui.toggle(&mut starred, \"Star\").icon(IconName::Star).icon_only().tooltip(\"Star\");";
        icon_only() {
            self.with(|t| t.icon_only = true)
        }
    }
}

impl Widget for Toggle<'_> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let face = Face {
            text: self.text,
            icon: self.icon,
            icon_only: self.icon_only,
            outline: self.outline,
            size: self.size,
            inside: false,
            tab_stop: true,
        };
        face.show(ui, |clicked| {
            *self.pressed ^= clicked;
            *self.pressed
        })
    }
}

/// How a toggle looks, alone or in a [group](Ui::toggle_group).
pub(super) struct Face {
    pub(super) text: Range<u32>,
    pub(super) icon: Option<IconSource>,
    pub(super) icon_only: bool,
    pub(super) outline: bool,
    pub(super) size: Size,
    /// Inside a group's border: it fills the height the group leaves, with smaller corners and
    /// no border of its own.
    pub(super) inside: bool,
    /// Takes a place in the Tab order; a group keeps one for all its toggles.
    pub(super) tab_stop: bool,
}

impl Face {
    /// Declares the toggle. `press` is told whether it was clicked or activated by a key, and
    /// returns whether it is pressed now. The response reports that as its change.
    pub(super) fn show(self, ui: &mut Ui<'_>, press: impl FnOnce(bool) -> bool) -> Response {
        let t = ui.ctx.theme;
        let (height, font) = (self.size.height(&t), self.size.font(&t));
        let icon_only = self.icon_only && self.icon.is_some();
        debug_assert!(
            !icon_only || ui.tooltip_pending,
            "an icon-only toggle needs a tooltip"
        );
        let mut style = Style::row()
            .px(self.size.padding(&t) * 10.0 / 14.0)
            .gap(t.spacing * 0.75)
            .center();
        style = match self.inside {
            true => style.h_fill().rounded(t.radius_sm),
            false => style.h(height).rounded(t.radius),
        };
        if icon_only {
            let side = if self.inside {
                height - 2.0 * INSET
            } else {
                height
            };
            style = style.w(side).p(0);
        }
        if self.outline && !self.inside {
            style = style.border(1, t.border_strong);
        }
        style = style.dimmed(&t, ui.disabled);
        let spec = Spec::idle().register(Register::Item {
            stop: self.tab_stop,
        });
        let mut c = ui.chrome_with(spec, Kind::Button, accesskit::Role::Button, style);
        c.response.changed = c.response.clicked || c.activated;
        let pressed = press(c.response.changed);
        let on = ui.anim(&mut c, f32::from(pressed));
        let hovered = c.response.hovered;
        let hover = ui.anim(&mut c, f32::from(hovered));
        let rest = t.muted.alpha(hover);
        let background = rest.mix(t.secondary, on);
        let color = t.muted_foreground.mix(t.foreground, hover.max(on));
        ui.restyle(&c, style.bg(background).focus_ring(&t, c.ring));
        if let Some(icon) = self.icon {
            ui.icon_slot(&icon, font + 2.0, color);
        }
        if !icon_only {
            ui.text_leaf_range(self.text.clone(), font, color, false);
        }
        ui.end(c, |a| {
            (a.label, a.toggled) = (self.text, Some(pressed));
        })
    }
}

/// Space between a group's border and its toggles, in logical pixels.
pub(super) const INSET: f32 = 3.0;
