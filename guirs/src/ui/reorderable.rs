//! Reorderable lists: items the user drags, or moves with the keyboard, into a new order.

use std::hash::Hash;

use super::collapsible::REVEAL;
use super::drag::ActiveDrag;
use super::{Kind, Response, Ui};
use crate::element::Content;
use crate::id::Id;
use crate::input::{CursorIcon, Key, KeyCode, KeySet};
use crate::layout::Place;
use crate::style::{Length, Style};
use guirs_render::Corners;

/// The payload of a drag that moves an item within the list `0`.
struct Lifted(Id);

/// An item carried by the pointer.
#[derive(Debug, Clone, Copy)]
struct Lift {
    item: Id,
    /// Its index when picked up, and the one it would take if let go now.
    from: usize,
    to: usize,
    /// Where the pointer holds it, from its start along the list.
    grab: f32,
    /// Where it is drawn, from the start of the list.
    at: f32,
}

/// An item as laid out: its size along the list, and its start and size across it.
#[derive(Debug, Clone, Copy)]
struct Laid {
    item: Id,
    size: f32,
    cross: f32,
    width: f32,
}

/// What a list keeps from pass to pass.
#[derive(Debug, Default)]
struct Order {
    /// The items in the order shown last pass, as laid out.
    items: Vec<Laid>,
    /// This pass's items in their own order, and the order they are shown in: buffers kept so
    /// that steady frames allocate nothing.
    laid: Vec<Laid>,
    shown: Vec<usize>,
    lift: Option<Lift>,
    /// The item let go or put back, sliding into its place over the others.
    landing: Option<Id>,
    /// The item the pointer was over or pressed last pass, its controls included.
    hovered: Option<Id>,
    pressed: Option<Id>,
    /// Items are sliding to new places, after the order changed.
    settling: bool,
}

documented! {
    "A reorderable list being declared, created by [`Ui::reorderable`]."; "# let mut tasks = vec![\"Write\", \"Review\", \"Ship\"];"; "ui.reorderable(&mut tasks, |task| *task).gap(4).show(|ui, task, _| {\n    ui.text(*task);\n});";
    #[must_use = "a reorderable list is declared by `show`"]
    pub struct Reorderable<'u, 'a, T, K> {
        ui: &'u mut Ui<'a>,
        items: &'u mut [T],
        key: K,
        row: bool,
        gap: f32,
        fill: bool,
    }
}

impl<T, K> std::fmt::Debug for Reorderable<'_, '_, T, K> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Reorderable").finish_non_exhaustive()
    }
}

impl<'a> Ui<'a> {
    /// A list of `items` the user reorders: an item dragged along the list lifts, its neighbors
    /// slide out of its way, and letting go moves it there in `items`. Each item is told apart by
    /// `key`, which must stay the same as it moves, such as an id.
    ///
    /// A drag starts from any part of an item that is not a control of its own, such as a button
    /// or a text input, which keep working, a few pixels after the press, or from a long press on
    /// a touch screen; near the edge of a scroll area, the area scrolls. Escape puts the item back. Each item takes focus, and Alt (Option on
    /// macOS) with the arrow keys moves the focused one. Items also slide when added or removed.
    /// Every item is built, so the list suits tens of items, not thousands.
    ///
    /// # Examples
    ///
    /// ```
    /// struct Task {
    ///     id: u32,
    ///     title: &'static str,
    /// }
    /// # let mut tasks = vec![Task { id: 1, title: "Write" }, Task { id: 2, title: "Ship" }];
    /// # guirs::doctest::show(move |ui| {
    /// let moved = ui.reorderable(&mut tasks, |task| task.id).w_fill().show(|ui, task, _| {
    ///     ui.card().children(|ui| {
    ///         ui.text(task.title);
    ///     });
    /// });
    /// if let Some((from, to)) = moved {
    ///     // Save the new order; the task at `from` is now at `to`.
    ///     let _ = (from, to);
    /// }
    /// # });
    /// ```
    pub fn reorderable<'u, T, H: Hash, K: Fn(&T) -> H>(
        &'u mut self,
        items: &'u mut [T],
        key: K,
    ) -> Reorderable<'u, 'a, T, K> {
        Reorderable {
            ui: self,
            items,
            key,
            row: false,
            gap: 0.0,
            fill: false,
        }
    }
}

impl<'a, T, H: Hash, K: Fn(&T) -> H> Reorderable<'_, 'a, T, K> {
    mut_method! {
        (mut self); doc "Lays the items out in a row, as tabs are, instead of a column."; setup "# let mut tabs = vec![\"main.rs\", \"lib.rs\"];"; ex "ui.reorderable(&mut tabs, |tab| *tab).row().gap(2).show(|ui, tab, item| {\n    // The item is the tab: a click chooses it, a drag moves it.\n    let color = if item.hovered() { ui.theme().foreground } else { ui.theme().muted_foreground };\n    ui.row().px(8).h(28).children(|ui| {\n        ui.text(*tab).text_color(color);\n    });\n});";
        row() {
            self.row = true;
            self
        }
    }

    mut_method! {
        (mut self); doc "The space between items."; setup "# let mut tasks = vec![\"Write\", \"Ship\"];"; ex "ui.reorderable(&mut tasks, |task| *task).gap(8).show(|ui, task, _| {\n    ui.text(*task);\n});";
        gap(gap: impl Length) {
            self.gap = gap.px();
            self
        }
    }

    mut_method! {
        (mut self); doc "Takes the available width."; setup "# let mut tasks = vec![\"Write\", \"Ship\"];"; ex "ui.reorderable(&mut tasks, |task| *task).w_fill().show(|ui, task, _| {\n    ui.text(*task);\n});";
        w_fill() {
            self.fill = true;
            self
        }
    }

    documented! {
        "Declares each item with `f`, in order, and returns the move made this frame, if any: the\nitem that was at the first index is now at the second.\n\n`f` also gets the item's [`Response`], which answers as one control for the whole item,\nits own controls included: hovered, pressed, and clicked by the pointer or, while it has\nfocus, by Space and Enter. An item such as a tab is so chosen by a click and moved by a\ndrag.\n\nThe item the pointer carries floats over the others with a shadow shaped by its surface,\nthe first part of it drawn with a fill or a border; one without an opaque fill lies on\nthe theme's surface color while it floats."; "# let mut tasks = vec![\"Write\", \"Ship\"];"; "if let Some((from, to)) = ui.reorderable(&mut tasks, |task| *task).show(|ui, task, _| {\n    ui.text(*task);\n}) {\n    let _ = (from, to);\n}";
        pub fn show(self, mut f: impl FnMut(&mut Ui<'_>, &mut T, &Response)) -> Option<(usize, usize)> {
            let Reorderable {
                ui,
                items,
                key,
                row,
                gap,
                fill,
            } = self;
            let id = ui.next_id(Kind::List);
            let state_key = id.with("order");
            let mut order = match ui.ctx.locals.remove(&state_key) {
                Some((kept, _)) => kept.downcast::<Order>().unwrap_or_default(),
                None => Box::default(),
            };
            let mut moved = None;
            if let Some(lift) = order.lift {
                let ours =
                    |d: &ActiveDrag| d.payload.downcast_ref::<Lifted>().is_some_and(|l| l.0 == id);
                match ui.ctx.drag.as_ref().filter(|d| ours(d)).map(|d| d.dropped) {
                    Some(false) => {}
                    dropped => {
                        if dropped == Some(true) {
                            (ui.ctx.drag, ui.ctx.settle) = (None, true);
                            if lift.from != lift.to {
                                move_item(items, lift.from, lift.to);
                                moved = Some((lift.from, lift.to));
                            }
                        }
                        (order.lift, order.landing, order.settling) = (None, Some(lift.item), true);
                    }
                }
            }
            let origin = ui.ctx.full_rect_of(id).map(|r| (r.x, r.y));
            let along = |(x, y): (f32, f32)| if row { x } else { y };
            let mut laid = std::mem::take(&mut order.laid);
            laid.clear();
            for entry in items.iter() {
                let item = id.with(("item", key(entry)));
                ui.ctx.check_key(item);
                let carried = order.lift.is_some_and(|l| l.item == item);
                laid.push(match (ui.ctx.full_rect_of(item), origin) {
                    (Some(r), Some((x, y))) if !carried => match row {
                        true => Laid {
                            item,
                            size: r.w,
                            cross: r.y - y,
                            width: r.h,
                        },
                        false => Laid {
                            item,
                            size: r.h,
                            cross: r.x - x,
                            width: r.w,
                        },
                    },
                    _ => {
                        let kept = order.items.iter().find(|l| l.item == item).copied();
                        kept.unwrap_or(Laid {
                            item,
                            size: 0.0,
                            cross: 0.0,
                            width: 0.0,
                        })
                    }
                });
            }
            if let Some(lift) = order.lift {
                match laid.iter().position(|l| l.item == lift.item) {
                    Some(from) => order.lift = Some(Lift { from, ..lift }),
                    None => order.lift = None,
                }
            }
            if let (Some(lift), Some(pointer), Some(o)) =
                (order.lift.as_mut(), ui.ctx.input.pointer, origin)
            {
                let others = || laid.iter().filter(|l| l.item != lift.item).map(|l| l.size);
                let count = others().count();
                let size = laid.iter().find(|l| l.item == lift.item).map_or(0.0, |l| l.size);
                let total = others().sum::<f32>() + size + gap * count as f32;
                lift.at = (along(pointer) - along(o) - lift.grab).clamp(0.0, (total - size).max(0.0));
                let start = |k: usize| others().take(k).map(|s| s + gap).sum::<f32>();
                let middle = |k: usize| others().nth(k).map_or(0.0, |s| s / 2.0);
                let mut to = lift.to.min(count);
                while to < count && lift.at + size > start(to) + size + gap + middle(to) {
                    to += 1;
                }
                while to > 0 && lift.at < start(to - 1) + middle(to - 1) {
                    to -= 1;
                }
                lift.to = to;
            }
            let mut shown = std::mem::take(&mut order.shown);
            shown.clear();
            shown.extend(0..items.len());
            if let Some(lift) = order.lift {
                move_item(&mut shown, lift.from, lift.to);
            }
            let changed = !order.items.is_empty()
                && !shown.iter().map(|&i| laid[i].item).eq(order.items.iter().map(|l| l.item));
            order.settling |= changed;

            let t = ui.ctx.theme;
            let disabled = ui.disabled;
            let style = if row { Style::row() } else { Style::column() }.gap(gap).items_stretch();
            let node = ui.open(if fill { style.w_fill() } else { style }, Content::Box);
            ui.ctx.widgets.push((id, node));
            let (mut slot, mut sliding, mut step, mut floating) = (0.0, false, None, None);
            let (hovered, pressed) = (order.hovered.take(), order.pressed.take());
            for (place, &index) in shown.iter().enumerate() {
                let Laid { item, size, .. } = laid[index];
                let carried = order.lift.filter(|l| l.item == item).map(|l| l.at);
                if carried.is_some() || order.landing == Some(item) {
                    let at = match carried {
                        Some(at) => {
                            ui.ctx.hold_length(item, 0, at);
                            at
                        }
                        None => ui.ctx.animate_length(item, 0, slot, REVEAL),
                    };
                    let landed = carried.is_none() && (at - slot).abs() <= 0.5;
                    sliding |= carried.is_none() && !landed;
                    if landed {
                        order.landing = None;
                    }
                    let raised = ui.ctx.animate_slower(item, 1, f32::from(carried.is_some()), REVEAL);
                    let empty = if row {
                        Style::default().w(size)
                    } else {
                        Style::default().h(size)
                    };
                    ui.leaf(empty, (0.0, 0.0), Content::Box);
                    floating = Some((index, place, at, raised));
                    slot += size + gap;
                    continue;
                }
                let at = match order.settling {
                    true => ui.ctx.animate_length(item, 0, slot, REVEAL),
                    false => {
                        ui.ctx.hold_length(item, 0, slot);
                        slot
                    }
                };
                sliding |= (at - slot).abs() > 0.5;
                let mut response = ui.respond(item);
                let (focused, ring) = ui.take_focus(item, KeySet::ACTIVATE);
                response.hovered |= !disabled && hovered == Some(item);
                response.pressed |= !disabled && pressed == Some(item);
                response.clicked |= ui.activated(focused);
                if !disabled && ui.ctx.hovered() == Some(item) && order.lift.is_none() {
                    ui.ctx.cursor = CursorIcon::Grab;
                }
                let (dx, dy) = if row {
                    (at - slot, 0.0)
                } else {
                    (0.0, at - slot)
                };
                let wrapper = Style::column().offset(dx, dy).focus_ring(&t, ring);
                let item_node = ui.open(wrapper, Content::Box);
                if !disabled {
                    ui.ctx.widgets.push((item, item_node));
                    ui.focus_order(item, item_node);
                }
                let widgets = ui.ctx.widgets.len();
                ui.nested(item, |ui| f(ui, &mut items[index], &response));
                if !disabled {
                    if ui.within(item, widgets, ui.ctx.hovered()) {
                        order.hovered = Some(item);
                    }
                    if ui.within(item, widgets, ui.ctx.active.or(ui.ctx.touched)) {
                        order.pressed = Some(item);
                    }
                }
                ui.ctx.tree.close();
                ui.describe(item, item_node, accesskit::Role::ListItem).position_in_set = Some(place);
                let press_at = (ui.ctx.pending_drag)
                    .filter(|pending| pending.source == item)
                    .map(|pending| pending.origin);
                if order.lift.is_none() && ui.drag_source(&response, || Lifted(id)) {
                    let grab = press_at.zip(origin).map_or(0.0, |(p, o)| along(p) - along(o) - slot);
                    let (from, to) = (index, index);
                    order.lift = Some(Lift {
                        item,
                        from,
                        to,
                        grab,
                        at: slot,
                    });
                }
                if focused {
                    let to = index.checked_add_signed(keyboard_step(ui, row));
                    step = to.filter(|&to| to != index && to < items.len()).map(|to| (index, to));
                }
                slot += size + gap;
            }
            ui.ctx.tree.close();
            ui.describe(id, node, accesskit::Role::List).size_of_set = Some(items.len());
            if let (Some((index, shown_at, at, raised)), Some((x, y))) = (floating, origin) {
                let Laid {
                    item,
                    size,
                    cross,
                    width,
                } = laid[index];
                let place = match row {
                    true => Place::At(x + at, y + cross),
                    false => Place::At(x + cross, y + at),
                };
                let (w, h) = if row { (size, width) } else { (width, size) };
                let response = ui.respond(item);
                let (_, _, node) = ui.float_layer(place, Style::column().w(w).h(h), false, |ui| {
                    ui.nested(item, |ui| f(ui, &mut items[index], &response));
                });
                ui.describe(item, node, accesskit::Role::ListItem).position_in_set = Some(shown_at);
                let nodes = &mut ui.ctx.tree.nodes;
                let (first, end) = (node as usize + 1, nodes[node as usize].end as usize);
                let drawn = |k: &usize| {
                    nodes[*k].style.background.is_some() || nodes[*k].style.border.is_some()
                };
                let surface = (first..end).find(drawn).or((first < end).then_some(first));
                let surface = surface.map(|k| nodes[k].style);
                let radius = surface.map_or(Corners::default(), |style| style.radius);
                let opaque = surface.and_then(|style| style.background).is_some_and(|c| c.a >= 1.0);
                let shadow = t.shadow.alpha(t.shadow.a * raised);
                let style = &mut nodes[node as usize].style;
                *style = Style {
                    radius,
                    ..style.shadow(12, 2, shadow)
                };
                if !opaque {
                    *style = style.bg(t.surface.alpha(raised));
                }
            }
            if floating.is_none() {
                order.landing = None;
            }
            order.settling = sliding;
            order.items.clear();
            order.items.extend(shown.iter().map(|&i| laid[i]));
            (order.laid, order.shown) = (laid, shown);
            if let Some((from, to)) = step.filter(|_| moved.is_none()) {
                move_item(items, from, to);
                moved = Some((from, to));
            }
            let frame = ui.ctx.frames;
            ui.ctx.locals.insert(state_key, (order as Box<dyn std::any::Any>, frame));
            moved
        }
    }
}

/// Moves the element at `from` to `to`, shifting those between.
fn move_item<T>(items: &mut [T], from: usize, to: usize) {
    if from < to {
        items[from..=to].rotate_left(1);
    } else {
        items[to..=from].rotate_right(1);
    }
}

/// -1 or 1 for Alt with an arrow back or forward along the list, claiming it; else 0.
fn keyboard_step(ui: &mut Ui<'_>, row: bool) -> isize {
    let (back, forward) = if row {
        (Key::Left, Key::Right)
    } else {
        (Key::Up, Key::Down)
    };
    let ctx = &mut *ui.ctx;
    let step = (ctx.input.shortcuts.iter())
        .filter(|s| s.mods.alt)
        .map(|s| match s.key {
            KeyCode::Named(key) if key == back => -1,
            KeyCode::Named(key) if key == forward => 1,
            _ => 0,
        })
        .sum::<isize>()
        .signum();
    if step != 0 {
        ctx.claim_keys(KeySet::of(&[back, forward]));
    }
    step
}
