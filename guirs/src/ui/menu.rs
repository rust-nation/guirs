//! The menu row shared by context menus, menu bar menus, popovers and select lists.

use std::fmt::Display;
use std::ops::Range;
use std::time::Duration;

use super::collapsible::ARROW;
use super::{Element, IconSource, Kind, OverlayPlace, Register, Response, Spec, Ui, Widget};
use crate::action::{Action, ActionKey};
use crate::element::Content;
use crate::id::Id;
use crate::input::{Key, KeySet, Shortcut};
use crate::layout::{FLOAT_GAP, Place, Side};
use crate::style::{Align, Style};

documented! {
    "A menu item, declared with [`Ui::menu_item`] and set up through [`Element`]."; ""; "let target = ui.button(\"report.txt\").ghost().response();\nui.context_menu(&target).children(|ui| {\n    ui.menu_item(\"Copy\").icon(IconName::Copy).shortcut(Shortcut::command('c'));\n    ui.menu_separator();\n    ui.menu_item(\"Delete\").icon(IconName::Trash).danger();\n});";
    #[derive(Debug, Clone, Default)]
    pub struct MenuItem {
        row: MenuRow,
    }
}

/// The submenus of a menu panel, kept between frames.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct MenuState {
    /// The row whose submenu is open.
    open: Option<Id>,
    /// The row under the pointer that has already opened or closed a submenu.
    acted: Option<Id>,
}

/// The menu panel being declared.
#[derive(Debug, Clone, Copy)]
pub(super) struct MenuScope {
    state: MenuState,
    /// The row under the pointer this pass.
    hovered: Option<Id>,
    /// Whether a submenu in this panel took Left or Right this pass.
    left_consumed: bool,
    right_consumed: bool,
}

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct MenuOutcome {
    pub(super) chosen: bool,
    pub(super) left_consumed: bool,
    pub(super) right_consumed: bool,
}

documented! {
    "A submenu in a menu, declared with [`Ui::submenu`]."; "let file = ui.button(\"report.txt\").ghost().response();\nui.context_menu(&file).children(|ui| {\n    ui.menu_item(\"Open\");\n    ui.submenu(\"Export\").children(|ui| {\n        ui.menu_item(\"PDF\");\n        ui.menu_item(\"PNG\");\n    });\n});";
    #[must_use = "a submenu is declared by `children`"]
    pub struct Submenu<'u, 'a> {
        ui: &'u mut Ui<'a>,
        row: MenuRow,
        disabled: bool,
    }
}

#[derive(Debug, Clone, Default)]
pub(super) struct MenuRow {
    pub(super) text: Range<u32>,
    /// Whether a select option is current; `None` for menu items.
    pub(super) checked: Option<bool>,
    /// Whether an item that is switched on and off is on; `None` for the others.
    pub(super) toggled: Option<bool>,
    /// A second, quieter line under the text.
    pub(super) description: Option<Range<u32>>,
    pub(super) icon: Option<IconSource>,
    pub(super) shortcut: Option<Shortcut>,
    pub(super) danger: bool,
    pub(super) action: Option<ActionKey>,
    /// Whether this row opens a submenu, and whether it is currently open.
    pub(super) submenu: Option<bool>,
}

/// The least width of a menu, in logical pixels.
pub(super) const MENU_MIN_WIDTH: f32 = 192.0;
/// Space kept between an item's text and its shortcut or arrow, beyond the row's gap.
const SHORTCUT_GAP: f32 = 16.0;
/// Size of the check at the end of a chosen row.
const CHECK: (f32, f32) = (10.0, 8.0);
/// How long the pointer rests on another row before it takes over from an open submenu, so that
/// moving across rows toward the submenu keeps it open.
const SWITCH_DELAY: Duration = Duration::from_millis(300);

/// The check at the end of a chosen or switched-on row, in the accent color, a part of the row.
pub(super) fn check_mark(ui: &mut Ui<'_>) {
    let (w, h) = CHECK;
    ui.canvas(w, h).paint(|p| {
        let c = p.theme().accent;
        p.line((1.0, 4.0), (4.0, 7.0), 1.5, c);
        p.line((4.0, 7.0), (9.0, 1.0), 1.5, c);
    });
    ui.part_of_parent();
}

impl<'a> Ui<'a> {
    documented! {
        "A menu item for [`Ui::context_menu`] and [`Ui::popover`]. The up and down arrows move\nbetween items and Enter chooses one. Choosing an item closes the menu."; "let item = ui.button(\"report.txt\").ghost().response();\nui.context_menu(&item).children(|ui| {\n    if ui.menu_item(\"Open\").clicked() {\n        // Open the file.\n    }\n});";
        pub fn menu_item(&mut self, text: impl Display) -> Element<'_, 'a, MenuItem> {
            let text = self.push_text(text);
            let row = MenuRow {
                text,
                ..MenuRow::default()
            };
            Element::new(self, MenuItem { row })
        }
    }

    documented! {
        "A submenu inside a [menu bar menu](Ui::menu), [context menu](Ui::context_menu),\n[dropdown menu](Ui::dropdown_menu), [popover](Ui::popover) or another submenu.\n\nHovering, clicking, or pressing Right, Enter or Space while focused opens it beside the\nrow. Left or Escape closes only the deepest open submenu and returns focus to its row;\nchoosing an item inside it closes the whole menu chain."; "ui.menu_bar().children(|ui| {\n    ui.menu(\"File\").children(|ui| {\n        ui.submenu(\"Open Recent\").children(|ui| {\n            ui.menu_item(\"main.rs\");\n            ui.menu_item(\"lib.rs\");\n        });\n    });\n});";
        pub fn submenu(&mut self, text: impl Display) -> Submenu<'_, 'a> {
            let text = self.push_text(text);
            Submenu {
                ui: self,
                row: MenuRow {
                    text,
                    submenu: Some(false),
                    ..MenuRow::default()
                },
                disabled: false,
            }
        }
    }

    documented! {
        "A line between groups of menu items."; "let item = ui.button(\"photo.png\").ghost().response();\nui.context_menu(&item).children(|ui| {\n    ui.menu_item(\"Open\");\n    ui.menu_separator();\n    ui.menu_item(\"Delete\").danger();\n});";
        pub fn menu_separator(&mut self) {
            self.open(Style::column().w_fill().py(4), Content::Box);
            self.separator();
            self.ctx.tree.close();
        }
    }

    documented! {
        "A small heading over a group of menu items."; "let item = ui.button(\"photo.png\").ghost().response();\nui.context_menu(&item).children(|ui| {\n    ui.menu_label(\"Share\");\n    ui.menu_item(\"Copy link\");\n});";
        pub fn menu_label(&mut self, text: impl Display) {
            let style = Style::row().w_fill().px(crate::style::ITEM_PADDING).pt(6).pb(4);
            self.open(style, Content::Box);
            self.widget_text(text).text_sm().muted().font_medium().truncate();
            self.ctx.tree.close();
        }
    }

    /// A menu panel at `place`, with `style` adjusting the default. Returns `f`'s result and
    /// whether an item was chosen or Left/Right was handled by a submenu. That choice does not
    /// count for an outer popover or menu unless the caller propagates it.
    pub(super) fn menu_panel<R>(
        &mut self,
        place: impl Into<OverlayPlace>,
        style: impl FnOnce(Style) -> Style,
        role: accesskit::Role,
        f: impl FnOnce(&mut Ui<'a>) -> R,
    ) -> (R, MenuOutcome) {
        let radius = self.ctx.theme.radius;
        let style = style(self.panel_style(4.0).gap(0).rounded(radius));
        let mut slot = None;
        let mut f = Some(f);
        let outcome = self.menu_panel_inner(place.into(), style, role, &mut |ui| {
            if let Some(f) = f.take() {
                slot = Some(f(ui));
            }
        });
        (slot.expect("menu panel body always runs"), outcome)
    }

    fn menu_panel_inner(
        &mut self,
        place: OverlayPlace,
        style: Style,
        role: accesskit::Role,
        f: &mut dyn FnMut(&mut Ui<'a>),
    ) -> MenuOutcome {
        let outer = std::mem::take(&mut self.chosen);
        let panel_id = self.peek_id(Kind::Overlay);
        let key = (panel_id, "icons");
        let reserve = self.local(key, || false);
        let icons = std::mem::replace(&mut self.menu_icons, (reserve, false));
        let (((), id, node), scope) =
            self.menu_scope(panel_id, |ui| ui.panel_layer(place, style, FLOAT_GAP, f));
        let (_, seen) = std::mem::replace(&mut self.menu_icons, icons);
        if seen != reserve {
            self.local_mut(key, || false, |kept| *kept = seen);
            self.ctx.relayout = true;
        }
        self.describe(id, node, role);
        MenuOutcome {
            chosen: std::mem::replace(&mut self.chosen, outer),
            left_consumed: scope.left_consumed,
            right_consumed: scope.right_consumed,
        }
    }

    /// Runs `f` with the submenus of the panel `panel`, kept between frames, and returns what
    /// they did this pass.
    pub(super) fn menu_scope<R>(
        &mut self,
        panel: Id,
        f: impl FnOnce(&mut Ui<'a>) -> R,
    ) -> (R, MenuScope) {
        let key = (panel, "menu");
        let before = self.local(key, MenuState::default);
        let scope = MenuScope {
            state: before,
            hovered: None,
            left_consumed: false,
            right_consumed: false,
        };
        let outer = self.menu.replace(scope);
        let result = f(self);
        let mut scope = std::mem::replace(&mut self.menu, outer).unwrap_or(scope);
        scope.state.acted = scope.state.acted.filter(|&row| scope.hovered == Some(row));
        if scope.state.open != before.open {
            self.ctx.settle = true;
        }
        if scope.state != before {
            self.local_mut(key, MenuState::default, |kept| *kept = scope.state);
        }
        if let Some(outer) = &mut self.menu {
            outer.left_consumed |= scope.left_consumed;
            outer.right_consumed |= scope.right_consumed;
        }
        (result, scope)
    }

    /// Whether the pointer on the row `id` of a menu acts now, opening its submenu or closing the
    /// open one: once each time it comes onto the row, at once while no submenu is open, and
    /// otherwise after [`SWITCH_DELAY`].
    fn menu_hover_acts(&mut self, id: Id) -> bool {
        let (ctx, Some(scope)) = (&mut *self.ctx, &mut self.menu) else {
            return false;
        };
        scope.hovered = Some(id);
        if scope.state.acted == Some(id) || ctx.input.down {
            return false;
        }
        if scope.state.open.is_some_and(|open| open != id)
            && let Some(at) = ctx.hot_since.map(|since| since + SWITCH_DELAY)
            && ctx.now() < at
        {
            ctx.wake_at(at);
            return false;
        }
        scope.state.acted = Some(id);
        true
    }

    pub(super) fn menu_row(&mut self, row: MenuRow) -> Response {
        let ui = self;
        let t = ui.ctx.theme;
        let disabled = ui.disabled;
        let keys = match row.submenu.is_some() {
            true => KeySet::ACTIVATE.union(KeySet::of(&[Key::Right])),
            false => KeySet::ACTIVATE,
        };
        let role = match (row.checked, row.toggled) {
            (Some(_), _) => accesskit::Role::ListBoxOption,
            (None, Some(_)) => accesskit::Role::MenuItemCheckBox,
            (None, None) => accesskit::Role::MenuItem,
        };
        let mut base = Style::item(&t, 0.0).dimmed(&t, disabled);
        if row.description.is_some() {
            base = base.py(6);
        }
        let spec = Spec::default().keys(keys).register(Register::None);
        let mut c = ui.chrome_with(spec, Kind::Button, role, base);
        let id = c.id;
        let focused = c.focused;
        if c.activated || ui.menu_released_on(&c.response) {
            c.response.activate();
        }
        if row.submenu.is_none()
            && !disabled
            && c.response.hovered
            && ui.menu_hover_acts(id)
            && let Some(scope) = &mut ui.menu
        {
            scope.state.open = None;
        }
        let lit = c.response.hovered || focused || row.submenu == Some(true);
        let hover = ui.anim(&mut c, if lit { 1.0 } else { 0.0 });
        let color = if row.danger { t.danger } else { t.foreground };
        let mut style = Style::item(&t, hover).dimmed(&t, disabled);
        if row.description.is_some() {
            style = style.py(6);
        }
        ui.restyle(&c, style);
        if !disabled {
            ui.ctx.widgets.push((id, c.node));
            ui.ctx.menu_items.push((id, c.node));
        }
        ui.nested(id, |ui| {
            let icon_size = t.font_size + 2.0;
            if let Some(icon) = row.icon {
                ui.menu_icons.1 = true;
                ui.icon_slot(&icon, icon_size, color);
            } else if ui.menu_icons.0 {
                ui.leaf(
                    Style::default().w(icon_size).h(icon_size),
                    (0.0, 0.0),
                    Content::Box,
                );
            }
            match row.description.clone() {
                Some(description) => {
                    ui.open(Style::column().gap(1), Content::Box);
                    ui.text_leaf_range(row.text.clone(), t.font_size, color, false);
                    let muted = t.muted_foreground;
                    ui.text_leaf_range(description, t.font_size_sm, muted, false);
                    ui.ctx.tree.close();
                }
                None => {
                    ui.text_leaf_range(row.text.clone(), t.font_size, color, false);
                }
            }
            ui.spacer();
            if let Some(shortcut) = row.shortcut {
                ui.leaf(Style::default().w(SHORTCUT_GAP), (0.0, 0.0), Content::Box);
                let muted = t.muted_foreground;
                ui.text_leaf(shortcut, t.font_size_sm, muted, false);
            }
            if row.submenu.is_some() {
                ui.leaf(Style::default().w(SHORTCUT_GAP), (0.0, 0.0), Content::Box);
                ui.chevron(ARROW, 0.0);
                ui.part_of_parent();
            }
            let check = row.checked == Some(true) || row.toggled == Some(true);
            if check {
                check_mark(ui);
            } else if row.toggled.is_some() {
                let (w, h) = CHECK;
                ui.leaf(Style::default().w(w).h(h), (0.0, 0.0), Content::Box);
            }
        });
        let clicked = c.response.clicked;
        let chosen = ui.end(c, |a| {
            (a.label, a.selected) = (row.text, row.checked);
            a.toggled = row.toggled;
            a.expanded = row.submenu;
            if let Some(description) = row.description {
                a.description = description;
            }
            a.shortcut = row.shortcut;
        });
        if clicked {
            ui.chosen |= row.toggled.is_none() && row.submenu.is_none();
            if let Some(action) = row.action {
                ui.ctx.trigger(action);
            }
        }
        chosen
    }
}

impl<'a> Submenu<'_, 'a> {
    mut_method! {
        (mut self); doc "Shows the icon `icon` before the text."; setup ""; ex "let item = ui.button(\"notes\").ghost().response();\nui.context_menu(&item).children(|ui| {\n    ui.submenu(\"Share\").icon(IconName::Share).children(|ui| {\n        ui.menu_item(\"Copy Link\");\n    });\n});";
        icon(icon: impl Into<IconSource>) {
            self.row.icon = Some(icon.into());
            self
        }
    }

    mut_method! {
        (mut self); doc "A second, quieter line under the text, saying what the submenu holds."; ex "let more = ui.button(\"More\").response();\nui.dropdown_menu(&more).children(|ui| {\n    ui.submenu(\"Export\").description(\"Save in another format\").children(|ui| {\n        ui.menu_item(\"PDF\");\n    });\n});";
        description(text: impl Display) {
            self.row.description = Some(self.ui.push_text(text));
            self
        }
    }

    mut_method! {
        (mut self); doc "Disables the submenu when `disabled` is true, preventing it from opening."; setup "# let has_selection = false;"; ex "let editor = ui.button(\"main.rs\").ghost().response();\nui.context_menu(&editor).children(|ui| {\n    ui.submenu(\"Refactor\").disabled(!has_selection).children(|ui| {\n        ui.menu_item(\"Extract Function\");\n    });\n});";
        disabled(disabled: bool) {
            self.disabled = disabled;
            self
        }
    }

    documented! {
        "Places the submenu row; `f` declares its items while open. Returns the result of `f`, or\n`None` while closed. Closing with its menu, it fades out: `f` still runs for those frames\nto draw it, but nothing in it takes input."; "let item = ui.button(\"report.txt\").ghost().response();\nlet format = ui.context_menu(&item).children(|ui| {\n    ui.submenu(\"Export\").children(|ui| {\n        if ui.menu_item(\"PDF\").clicked() {\n            return Some(\"pdf\");\n        }\n        ui.menu_item(\"PNG\").clicked().then_some(\"png\")\n    })\n});\nif let Some(Some(Some(kind))) = format {\n    // Export as `kind`.\n}";
        pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> Option<R> {
            let mut slot = None;
            let mut f = Some(f);
            self.children_inner(&mut |ui| {
                if let Some(f) = f.take() {
                    slot = Some(f(ui));
                }
            });
            slot
        }
    }

    fn children_inner(mut self, f: &mut dyn FnMut(&mut Ui<'a>)) {
        let ui = self.ui;
        debug_assert!(
            ui.menu.is_some(),
            "a submenu belongs in a menu or a popover"
        );
        let id = ui.peek_id(Kind::Button);
        let disabled = ui.disabled || self.disabled;
        let was_open = !disabled && ui.menu.is_some_and(|scope| scope.state.open == Some(id));
        let row = ui.respond(id);
        let focused = !disabled && ui.ctx.focus == Some(id);
        let right = focused && ui.ctx.input.widget_keys().contains(&Key::Right);
        let key_open = !disabled && (right || ui.activated(focused));
        let hover_opens = !disabled && row.hovered && ui.menu_hover_acts(id);
        let panel = ui.nested(id, |ui| ui.peek_id(Kind::Overlay));

        let mut open = was_open;
        let mut closed_by_key = false;
        if was_open {
            let left =
                ui.ctx.input.widget_keys().contains(&Key::Left) && ui.ctx.is_top_closer(panel);
            let escape = ui.ctx.escape_closes(panel);
            let outside =
                ui.ctx.input.pressed && !ui.ctx.pointer_inside(panel) && ui.ctx.hot != Some(id);
            if left || escape || outside {
                open = false;
                if left || escape {
                    closed_by_key = true;
                    (ui.ctx.focus, ui.ctx.focus_visible) = (Some(id), true);
                }
                if left && let Some(scope) = &mut ui.menu {
                    scope.left_consumed = true;
                }
            }
        }
        if !disabled && !closed_by_key && (row.clicked || key_open || hover_opens) {
            open = true;
            if right && let Some(scope) = &mut ui.menu {
                scope.right_consumed = true;
            }
        }
        if open && !was_open {
            ui.ctx.register_closer(panel);
        }
        if open {
            ui.ctx.claim_keys(KeySet::of(&[Key::Up, Key::Down, Key::Left]));
        }
        if let Some(scope) = &mut ui.menu {
            if open {
                scope.state.open = Some(id);
            } else if scope.state.open == Some(id) {
                scope.state.open = None;
            }
        }

        self.row.submenu = Some(open);
        let enabled = std::mem::replace(&mut ui.disabled, disabled);
        let response = ui.menu_row(self.row);
        ui.disabled = enabled;
        let replaced = ui.menu.as_ref().is_some_and(|scope| scope.state.open.is_some());
        let shown = match open || !replaced {
            true => ui.float_shown(id, open),
            false => 0.0,
        };
        if shown <= 0.0 {
            return;
        }
        ui.nested(id, |ui| {
            let items_before = ui.ctx.menu_items.len();
            let place = Place::Anchored {
                anchor: response.last_rect,
                side: Side::Right,
                align: Align::Start,
            }
            .following(response.id);
            let radius = ui.ctx.theme.radius;
            let style = ui.panel_style(4.0).gap(0).rounded(radius).min_w(MENU_MIN_WIDTH);
            let style = style.opacity(shown);
            let outcome = ui.inert_unless(open, |ui| {
                ui.menu_panel_inner(place, style, accesskit::Role::Menu, f)
            });
            if !open {
                return;
            }
            if key_open && let Some(&(first, _)) = ui.ctx.menu_items[items_before..].first() {
                (ui.ctx.focus, ui.ctx.focus_visible) = (Some(first), true);
                (ui.ctx.reveal_focus, ui.ctx.settle) = (true, true);
            }
            if outcome.chosen {
                if let Some(scope) = &mut ui.menu
                    && scope.state.open == Some(id)
                {
                    scope.state.open = None;
                }
                ui.chosen = true;
            }
        });
    }
}

impl Element<'_, '_, MenuItem> {
    self_method! { (self); doc "Shows the icon `icon` before the text."; setup ""; ex "let item = ui.button(\"notes\").ghost().response();\nui.context_menu(&item).children(|ui| {\n    ui.menu_item(\"Rename\").icon(IconName::Edit);\n});";
        icon(icon: impl Into<IconSource>) {
            self.with(|m| m.row.icon = Some(icon.into()))
        }
    }

    self_method! { (self); doc "Shows the keyboard shortcut of the same command at the end of the item. It does not\nhandle the key; [`action`](Self::action) shows the bound key and handles it as well."; setup ""; ex "let item = ui.button(\"notes\").ghost().response();\nui.context_menu(&item).children(|ui| {\n    ui.menu_item(\"Save\").shortcut(Shortcut::command('s'));\n});";
        shortcut(shortcut: Shortcut) {
            self.with(|m| m.row.shortcut = Some(shortcut))
        }
    }

    /// Triggers `action` when chosen, so [`Ui::action`] handles the item and the action's keys in
    /// one place. The item shows the action's first key and is disabled while the action is (see
    /// [`Ui::set_action_enabled`]).
    ///
    /// # Examples
    ///
    /// ```
    /// guirs::actions! {
    ///     enum Command {
    ///         Rename = "rename",
    ///     }
    /// }
    ///
    /// # guirs::doctest::show(move |ui| {
    /// if ui.action(Command::Rename) {
    ///     // Start renaming.
    /// }
    /// let item = ui.button("notes").ghost().response();
    /// ui.context_menu(&item).children(|ui| {
    ///     ui.menu_item("Rename").action(Command::Rename);
    /// });
    /// # });
    /// ```
    pub fn action<A: Action>(self, action: A) -> Self {
        let action = ActionKey::of(action);
        let key = self.ui.ctx.keymap().first_key(action);
        let enabled = self.ui.ctx.action_enabled(action);
        self.with(|m| {
            m.row.action = Some(action);
            m.row.shortcut = m.row.shortcut.or(key);
        })
        .disabled(!enabled)
    }

    self_method! { (self); doc "A second, quieter line under the text, saying what the item does."; ex "let more = ui.button(\"More\").response();\nui.dropdown_menu(&more).children(|ui| {\n    ui.menu_item(\"New file\").description(\"Create a new file\");\n});";
        description(text: impl Display) {
            let text = self.ui.push_text(text);
            self.with(|m| m.row.description = Some(text))
        }
    }

    self_method! { (self); doc "Makes the item one that is switched on and off, with a check at its end while `checked`.\nChoosing it leaves the menu open, so that several can be changed in a row: switch your\nvalue when it is [clicked](crate::Response::clicked)."; setup "# let mut bold = false;"; ex "let format = ui.button(\"Format\").response();\nui.dropdown_menu(&format).children(|ui| {\n    if ui.menu_item(\"Bold\").checked(bold).clicked() {\n        bold = !bold;\n    }\n});";
        checked(checked: bool) {
            self.with(|m| m.row.toggled = Some(checked))
        }
    }

    self_method! { (self); doc "A destructive command: the text and icon take the danger color."; ex "let item = ui.button(\"notes\").ghost().response();\nui.context_menu(&item).children(|ui| {\n    ui.menu_item(\"Delete\").danger();\n});";
        danger() {
            self.with(|m| m.row.danger = true)
        }
    }
}

impl Widget for MenuItem {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        ui.menu_row(self.row)
    }
}
