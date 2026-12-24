//! Buttons.

use std::fmt::Display;
use std::ops::Range;

use super::{Element, Focus, IconSource, Kind, Register, Response, Size, Spec, Ui, Widget};
use crate::action::{Action, ActionKey};
use crate::input::Shortcut;
use crate::style::{Sizing, Style};

documented! {
    "The look of a button."; "# let destructive = true;"; "let variant = if destructive {\n    ButtonVariant::Danger\n} else {\n    ButtonVariant::Primary\n};\nui.button(\"Apply\").variant(variant);";
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    pub enum ButtonVariant {
        /// The main action: accent background.
        Primary,
        /// An ordinary action: [`Theme::secondary`](crate::Theme::secondary) background.
        #[default]
        Secondary,
        /// A transparent button with a border.
        Outline,
        /// No background until hovered.
        Ghost,
        /// A destructive action: red background.
        Danger,
        /// Accent text without a background.
        Link,
    }
}

documented! {
    "A button made by [`Ui::button`], set up through [`Element`]."; ""; "ui.button(\"Save\").primary().w_fill();\nui.button(\"Cancel\").outline().small();\nui.button(\"Delete\").icon(IconName::Trash).danger().disabled(true);";
    #[derive(Debug, Clone)]
    pub struct Button {
        text: Range<u32>,
        width: Sizing,
        variant: ButtonVariant,
        size: Size,
        icon: Option<IconSource>,
        icon_end: Option<IconSource>,
        icon_only: bool,
        loading: bool,
        focusable_when_disabled: bool,
        /// The action triggered on click and its first key.
        action: Option<(ActionKey, Option<Shortcut>)>,
    }
}

impl<'a> Ui<'a> {
    documented! {
        "A button showing `text`. It is neutral unless a variant such as\n[`primary`](Element::primary) is set."; "# let mut count = 0;"; "if ui.button(\"Add one\").clicked() {\n    count += 1;\n}\nui.text(format_args!(\"Clicked {count} times\"));";
        pub fn button(&mut self, text: impl Display) -> Element<'_, 'a, Button> {
            let text = self.push_text(text);
            self.button_from(text)
        }
    }

    pub(crate) fn button_from(&mut self, text: Range<u32>) -> Element<'_, 'a, Button> {
        let button = Button {
            text,
            width: Sizing::Fit,
            variant: ButtonVariant::default(),
            size: Size::Medium,
            icon: None,
            icon_end: None,
            icon_only: false,
            loading: false,
            focusable_when_disabled: false,
            action: None,
        };
        Element::new(self, button)
    }
}

impl Element<'_, '_, Button> {
    self_method! { (self); doc "The look."; setup ""; ex "ui.button(\"Cancel\").variant(ButtonVariant::Ghost);";
        variant(variant: ButtonVariant) {
            self.with(|b| b.variant = variant)
        }
    }

    self_method! { (self); doc "The main action: accent background."; ex "ui.button(\"Save\").primary();";
        primary() {
            self.variant(ButtonVariant::Primary)
        }
    }

    self_method! { (self); doc "A transparent button with a border."; ex "ui.button(\"Export\").outline();";
        outline() {
            self.variant(ButtonVariant::Outline)
        }
    }

    self_method! { (self); doc "No background until hovered."; ex "ui.button(\"More\").ghost();";
        ghost() {
            self.variant(ButtonVariant::Ghost)
        }
    }

    self_method! { (self); doc "A destructive action."; ex "ui.button(\"Delete account\").danger();";
        danger() {
            self.variant(ButtonVariant::Danger)
        }
    }

    self_method! { (self); doc "Accent text without a background."; ex "ui.row().children(|ui| {\n    ui.text(\"No account yet?\");\n    ui.button(\"Sign up\").link();\n});";
        link() {
            self.variant(ButtonVariant::Link)
        }
    }

    self_method! { (self); doc "The small size."; ex "ui.button(\"Edit\").outline().small();";
        small() {
            self.with(|b| b.size = Size::Small)
        }
    }

    self_method! { (self); doc "The large size."; ex "ui.button(\"Get started\").primary().large();";
        large() {
            self.with(|b| b.size = Size::Large)
        }
    }

    /// The size of the widget this button belongs to.
    pub(crate) fn control_size(self, size: Size) -> Self {
        self.with(|b| b.size = size)
    }

    self_method! { (self); doc "The width; a plain length is a fixed width."; ex "ui.button(\"OK\").w(120);";
        w(width: impl Into<Sizing>) {
            let width = width.into();
            self.with(|b| b.width = width)
        }
    }

    self_method! { (self); doc "Takes the remaining width."; ex "ui.column().w(240).children(|ui| {\n    ui.button(\"Sign in\").primary().w_fill();\n});";
        w_fill() {
            self.w(Sizing::FILL)
        }
    }

    self_method! { (self); doc "Shows the icon `icon` before the text."; setup ""; ex "ui.button(\"New\").icon(IconName::Plus).primary();\nui.button(\"Delete\").icon(IconName::Trash).danger();";
        icon(icon: impl Into<IconSource>) {
            self.with(|b| b.icon = Some(icon.into()))
        }
    }

    self_method! { (self); doc "Shows the icon `icon` after the text."; setup ""; ex "ui.button(\"Next\").icon_end(IconName::ChevronRight);";
        icon_end(icon: impl Into<IconSource>) {
            self.with(|b| b.icon_end = Some(icon.into()))
        }
    }

    self_method! { (self); doc "Shows only the icon; the text stays the accessible name. Without an icon the text shows.\n\nAdd a [`tooltip`](Element::tooltip): debug builds check for one."; setup ""; ex "ui.button(\"Refresh\").icon(IconName::Refresh).ghost().icon_only().tooltip(\"Refresh\");";
        icon_only() {
            self.with(|b| b.icon_only = true)
        }
    }

    self_method! { (self); doc "While `loading`, shows a spinner in place of the icon and ignores clicks."; setup "# let saving = true;"; ex "ui.button(\"Save\").primary().loading(saving);";
        loading(loading: bool) {
            self.with(|b| b.loading = loading).disabled(loading)
        }
    }

    self_method! { (self); doc "Keeps this button focusable while disabled, without allowing activation. Use this when\nthe user needs to find an unavailable action and read its explanation. A tooltip still\nshows on keyboard focus, and [`tab_stop(false)`](Element::tab_stop) still skips it.\nA disabled enclosing container still prevents focus."; ex "ui.button(\"Stop reading\")\n    .disabled(true)\n    .focusable_when_disabled(true)\n    .tooltip(\"Nothing is playing\");";
        focusable_when_disabled(on: bool) {
            self.with(|button| button.focusable_when_disabled = on)
        }
    }

    /// Triggers `action` on click; handle it in [`Ui::action`], together with the action's keys.
    /// The button is disabled while the action is ([`Ui::set_action_enabled`]).
    ///
    /// The tooltip shows the action's first key, using the button's text if it has none. A later
    /// [`tooltip`](Element::tooltip) replaces both.
    ///
    /// # Examples
    ///
    /// ```
    /// # use guirs::IconName;
    /// guirs::actions! {
    ///     enum Command {
    ///         Rescan = "rescan",
    ///     }
    /// }
    ///
    /// # guirs::doctest::show(move |ui| {
    /// if ui.action(Command::Rescan) {
    ///     // Scan again.
    /// }
    /// ui.button("Rescan").icon(IconName::Refresh).action(Command::Rescan);
    /// # });
    /// ```
    pub fn action<A: Action>(mut self, action: A) -> Self {
        let action = ActionKey::of(action);
        let key = self.ui.ctx.keymap().first_key(action);
        let enabled = self.ui.ctx.action_enabled(action);
        if key.is_some() && self.tooltip.is_none() {
            self.tooltip = Some(self.spec().text.clone());
        }
        self.tooltip_key = key;
        self.with(|b| b.action = Some((action, key))).disabled(!enabled)
    }
}

impl Widget for Button {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let t = ui.ctx.theme;
        let disabled = ui.disabled;
        let focus_only = disabled && !ui.disabled_by_parent && self.focusable_when_disabled;
        let spec = match focus_only {
            true => Spec::default().focus(Focus::Read).focusable(true).register(Register::Passive),
            false => Spec::default(),
        };
        let mut style = Style::row()
            .w(self.width)
            .h(self.size.height(&t))
            .px(match self.variant {
                ButtonVariant::Link => 2.0,
                _ => self.size.padding(&t),
            })
            .rounded(t.radius)
            .center();
        style = style.dimmed(&t, disabled && !self.loading);
        let mut c = ui.chrome_with(spec, Kind::Button, accesskit::Role::Button, style);
        if focus_only {
            ui.keep_tab_stop(&c);
        }
        if c.activated {
            c.response.activate();
        }
        if c.response.clicked
            && let Some((action, _)) = self.action
        {
            ui.ctx.trigger(action);
        }
        let hovered = c.response.hovered;
        let hover = ui.anim(&mut c, if hovered { 1.0 } else { 0.0 });
        let clear = t.muted.alpha(0.0);
        let (bg, over, down, text, border) = match self.variant {
            ButtonVariant::Primary => (
                t.accent,
                t.accent_hover,
                t.accent_active,
                t.accent_foreground,
                None,
            ),
            ButtonVariant::Danger => (
                t.danger,
                t.danger_hover,
                t.danger_active,
                t.danger_foreground,
                None,
            ),
            ButtonVariant::Secondary => (
                t.secondary,
                t.secondary.mix(t.secondary_foreground, 0.05),
                t.secondary.mix(t.secondary_foreground, 0.1),
                t.secondary_foreground,
                None,
            ),
            ButtonVariant::Outline => (
                t.surface,
                t.muted,
                t.muted.mix(t.foreground, 0.06),
                t.foreground,
                Some(t.border_strong),
            ),
            ButtonVariant::Ghost => (
                clear,
                t.muted,
                t.muted.mix(t.foreground, 0.06),
                t.foreground,
                None,
            ),
            ButtonVariant::Link => (
                clear,
                clear,
                clear,
                t.accent.mix(t.accent_hover, hover),
                None,
            ),
        };
        let background = if c.response.pressed {
            down
        } else {
            bg.mix(over, hover)
        };
        let (height, px, size) = (
            self.size.height(&t),
            self.size.padding(&t),
            self.size.font(&t),
        );
        let icon_size = size + 2.0;
        let icon = if self.loading { None } else { self.icon };
        let has_icon = self.loading || icon.is_some();
        let icon_only = self.icon_only && has_icon;
        debug_assert!(
            !icon_only || ui.tooltip_pending,
            "an icon-only button needs a tooltip"
        );
        let mut style = style.bg(background).focus_ring(&t, c.ring);
        if let Some(border) = border {
            style = style.border(1, border);
        }
        if icon_only {
            style = style.w(height).p(0);
        } else if has_icon || self.icon_end.is_some() {
            style = style.gap(t.spacing * 0.75).px(px);
        }
        ui.restyle(&c, style);
        if self.loading {
            ui.spinner_leaf(icon_size, text);
        } else if let Some(icon) = icon {
            ui.icon_slot(&icon, icon_size, text);
        }
        if !icon_only {
            ui.text_leaf_range(self.text.clone(), size, text, false);
            if let Some(icon) = self.icon_end {
                ui.icon_slot(&icon, icon_size, text);
            }
        }
        let shortcut = self.action.and_then(|(_, key)| key);
        ui.end(c, |a| {
            a.label = self.text;
            a.focus_only = focus_only;
            a.shortcut = shortcut;
        })
    }
}
