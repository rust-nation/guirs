//! In-window menu bar.

use std::fmt::Display;
use std::ops::Range;

use super::menu::MENU_MIN_WIDTH;
use super::{Kind, Spec, Ui};
use crate::element::Content;
use crate::input::{Key, KeySet};
use crate::layout::Place;
use crate::style::Style;

#[derive(Debug, Clone, Copy, Default)]
struct BarState {
    /// Index of the open menu.
    open: Option<usize>,
    /// Title under the pointer last pass; switching happens only when it moves to another.
    hovered: Option<usize>,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct BarScope {
    index: usize,
    /// The menu open at the end of this pass.
    open: Option<usize>,
    /// Titles under the pointer, last pass and this one.
    hovered_before: Option<usize>,
    hovered: Option<usize>,
    disabled: u64,
    /// Whether an open submenu handled Left or Right this pass.
    left_consumed: bool,
    right_consumed: bool,
}

documented! {
    "A menu bar made by [`Ui::menu_bar`]."; "ui.menu_bar().children(|ui| {\n    ui.menu(\"File\").children(|ui| {\n        ui.menu_item(\"New\");\n        ui.menu_item(\"Open…\");\n    });\n    ui.menu(\"Help\").children(|ui| {\n        ui.menu_item(\"About\");\n    });\n});";
    #[must_use = "a menu bar is declared by `children`"]
    pub struct MenuBar<'u, 'a> {
        ui: &'u mut Ui<'a>,
    }
}

documented! {
    "A menu in a [`MenuBar`], made by [`Ui::menu`]."; "ui.menu_bar().children(|ui| {\n    ui.menu(\"Edit\").children(|ui| {\n        ui.menu_item(\"Undo\");\n        ui.menu_separator();\n        ui.menu_item(\"Select All\");\n    });\n});";
    #[must_use = "a menu is declared by `children`"]
    pub struct Menu<'u, 'a> {
        ui: &'u mut Ui<'a>,
        title: Range<u32>,
    }
}

impl<'a> Ui<'a> {
    documented! {
        "A full-width menu bar, usually the first row. [`MenuBar::children`] declares its menus\nwith [`Ui::menu`].\n\nClicking a title opens its menu. While one is open, hovering another title switches to it,\nand Left and Right move between menus, passing over disabled ones. Choosing an item, Escape\nor an outside press closes it. A focused title opens with Space, Enter or Down, and Up and\nDown move between items.\n\nItems with an [`action`](crate::Element::action) show its key, which works even while the\nmenu is closed."; "# guirs::actions! { enum Command { Save = \"save\", Quit = \"quit\" } }"; "ui.menu_bar().children(|ui| {\n    ui.menu(\"File\").children(|ui| {\n        ui.menu_item(\"Save\").action(Command::Save);\n        ui.menu_separator();\n        ui.menu_item(\"Quit\").action(Command::Quit);\n    });\n});\nif ui.action(Command::Save) {\n    // Save, from the menu or the key.\n}";
        pub fn menu_bar(&mut self) -> MenuBar<'_, 'a> {
            MenuBar { ui: self }
        }
    }

    documented! {
        "A menu in the current [menu bar](Ui::menu_bar). [`Menu::children`] declares its items with\n[`Ui::menu_item`], [`Ui::menu_separator`] and [`Ui::menu_label`].\n\n# Panics\n\nIn debug builds, when declared outside [`MenuBar::children`]."; "# let mut wrap = true;"; "ui.menu_bar().children(|ui| {\n    ui.menu(\"View\").children(|ui| {\n        if ui.menu_item(if wrap { \"Don't Wrap\" } else { \"Wrap Lines\" }).clicked() {\n            wrap = !wrap;\n        }\n    });\n});";
        pub fn menu(&mut self, title: impl Display) -> Menu<'_, 'a> {
            let title = self.push_text(title);
            Menu { ui: self, title }
        }
    }
}

impl<'a> MenuBar<'_, 'a> {
    documented! {
        "Places the menu bar with the menus declared by `f`, and returns the result of `f`."; "ui.column().fill().children(|ui| {\n    ui.menu_bar().children(|ui| {\n        ui.menu(\"File\").children(|ui| {\n            ui.menu_item(\"Close Window\");\n        });\n    });\n    ui.column().fill().p(16).children(|ui| {\n        ui.text(\"Content\");\n    });\n});";
        pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
            let ui = self.ui;
            let t = ui.ctx.theme;
            let id = ui.next_id(Kind::Container);
            let state = ui.local(id, BarState::default);
            let was_open = state.open.is_some();
            if was_open {
                ui.ctx.claim_keys(KeySet::of(&[Key::Left, Key::Right]));
            }
            let node = ui.open(Style::column().w_fill().bg(t.background), Content::Box);
            ui.describe(id, node, accesskit::Role::MenuBar);
            ui.open(Style::row().w_fill().gap(2).px(4).py(2), Content::Box);
            let scope = BarScope {
                index: 0,
                open: state.open,
                hovered_before: state.hovered,
                hovered: None,
                disabled: 0,
                left_consumed: false,
                right_consumed: false,
            };
            let outer = ui.menu_bar.replace(scope);
            let result = ui.nested(id, f);
            let mut scope = std::mem::replace(&mut ui.menu_bar, outer).unwrap_or(scope);
            ui.ctx.tree.close();
            let line = Style::default().w_fill().h(1).bg(t.border);
            ui.leaf(line, (0.0, 0.0), Content::Rule);
            ui.ctx.tree.close();
            if was_open && let Some(mut open) = scope.open {
                let count = scope.index;
                let next = |from: usize, back: bool| {
                    (1..count)
                        .map(|n| {
                            if back {
                                (from + count - n) % count
                            } else {
                                (from + n) % count
                            }
                        })
                        .find(|&i| i >= 64 || scope.disabled & (1 << i) == 0)
                        .unwrap_or(from)
                };
                for &key in ui.ctx.input.widget_keys() {
                    match key {
                        Key::Left if !scope.left_consumed => open = next(open, true),
                        Key::Right if !scope.right_consumed => open = next(open, false),
                        _ => {}
                    }
                }
                scope.open = Some(open);
            }
            let next_open = scope.open.filter(|&i| i < scope.index);
            if next_open != state.open {
                ui.ctx.settle = true;
            }
            let state = BarState {
                open: next_open,
                hovered: scope.hovered,
            };
            ui.local_mut(id, BarState::default, |s| *s = state);
            result
        }
    }
}

impl<'a> Menu<'_, 'a> {
    documented! {
        "Places the title; `f` declares the items while open. Returns the result of `f`, or `None`\nwhile closed. Closing the bar, it fades out: `f` still runs for those frames to draw it,\nbut nothing in it takes input."; "ui.menu_bar().children(|ui| {\n    let chosen = ui.menu(\"Sort\").children(|ui| {\n        if ui.menu_item(\"By Name\").clicked() {\n            return Some(\"name\");\n        }\n        ui.menu_item(\"By Date\").clicked().then_some(\"date\")\n    });\n    if let Some(Some(order)) = chosen {\n        // Sort by `order`.\n    }\n});";
        pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> Option<R> {
            let ui = self.ui;
            let Some(mut scope) = ui.menu_bar else {
                debug_assert!(false, "`Ui::menu` belongs inside `MenuBar::children`");
                return None;
            };
            let index = scope.index;
            scope.index += 1;
            let t = ui.ctx.theme;
            let id = ui.next_id(Kind::Button);
            let disabled = ui.disabled;
            if disabled && index < 64 {
                scope.disabled |= 1 << index;
            }
            let keys = KeySet::of(&[Key::Space, Key::Enter, Key::Down]);
            let spec = Spec::default().keys(keys);
            let base = Style::row()
                .h(t.control_height_sm)
                .px(crate::style::ITEM_PADDING)
                .rounded(t.radius_sm)
                .dimmed(&t, disabled);
            let mut c = ui.chrome_with(spec, Kind::Button, accesskit::Role::MenuItem, base);
            let down = c.focused && ui.ctx.input.widget_keys().contains(&Key::Down);
            let was_open = scope.open == Some(index);
            let entered =
                c.response.hovered && !ui.ctx.input.down && scope.hovered_before != Some(index);
            if c.response.hovered {
                scope.hovered = Some(index);
            }
            if c.response.clicked || c.activated {
                scope.open = if was_open { None } else { Some(index) };
            } else if down || (entered && scope.open.is_some()) {
                scope.open = Some(index);
            }
            let mut open = scope.open == Some(index);
            let hover = if c.response.hovered { 1.0 } else { 0.0 };
            let lit = ui.anim(&mut c, if open { 1.0 } else { hover });
            let ring = c.ring;
            ui.restyle(
                &c,
                Style::row()
                    .h(t.control_height_sm)
                    .px(crate::style::ITEM_PADDING)
                    .rounded(t.radius_sm)
                    .bg(t.muted.alpha(lit))
                    .focus_ring(&t, ring)
                    .dimmed(&t, disabled),
            );
            ui.nested(id, |ui| {
                ui.text_leaf_range(self.title.clone(), t.font_size, t.foreground, false);
            });
            let expanded = open;
            let response = ui.end(c, |a| {
                (a.label, a.expanded) = (self.title, Some(expanded));
            });
            let mut result = None;
            ui.nested(id, |ui| {
                if open {
                    let panel = ui.peek_id(Kind::Overlay);
                    if !response.clicked && ui.dismissed(panel, response.last_rect) {
                        scope.open = None;
                        open = false;
                        if !ui.ctx.input.pressed {
                            ui.ctx.focus = Some(id);
                            ui.ctx.focus_visible = true;
                        }
                    }
                }
                let shown = match open || scope.open.is_none() {
                    true => ui.float_shown(id, open),
                    false => 0.0,
                };
                if shown <= 0.0 {
                    return;
                }
                if open {
                    ui.ctx.claim_keys(KeySet::of(&[Key::Up, Key::Down]));
                }
                let place = Place::Below(response.last_rect).following(response.id);
                let style = |s: Style| s.min_w(MENU_MIN_WIDTH).opacity(shown);
                let outer = ui.menu_bar.take();
                let (value, outcome) = ui.inert_unless(open, |ui| {
                    ui.menu_panel(place, style, accesskit::Role::Menu, f)
                });
                ui.menu_bar = outer;
                if !open {
                    return;
                }
                scope.left_consumed |= outcome.left_consumed;
                scope.right_consumed |= outcome.right_consumed;
                if outcome.chosen {
                    scope.open = None;
                    ui.ctx.focus = None;
                }
                result = Some(value);
            });
            ui.menu_bar = Some(scope);
            result
        }
    }
}
