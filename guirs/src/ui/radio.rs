use std::fmt::Display;
use std::ops::Range;

use super::{Element, Kind, Register, Response, Spec, Ui, Widget};
use crate::element::Content;
use crate::id::Id;
use crate::input::{Key, KeySet};
use crate::style::Style;

/// The keys that move within a radio group, and with `ENDS` within a toggle group.
const ARROWS: KeySet = KeySet::of(&[Key::Up, Key::Down, Key::Left, Key::Right]);
const ENDS: KeySet = ARROWS.union(KeySet::of(&[Key::Home, Key::End]));

/// What a radio group knows of its radios, for arrow keys and its one Tab stop. Radios are
/// declared one by one, so it learns their order as they are, and moves by last pass's.
#[derive(Debug, Default)]
struct Group {
    /// The pass `items` belongs to.
    pass: u64,
    /// Enabled radios in declaration order, this pass so far and the previous one.
    items: Vec<Id>,
    last: Vec<Id>,
    /// An enabled radio was selected, this pass so far and the previous one.
    selected: bool,
    was_selected: bool,
    /// The radio the arrow keys moved to this pass, selected when declared.
    target: Option<Id>,
}

impl Ui<'_> {
    /// Moves focus among `items`, last pass's enabled members of a group, while one has it:
    /// arrows step back and forward, wrapping, and with `ends` Home and End go to the ends.
    /// Returns the item it moved to.
    pub(super) fn roving_focus(&mut self, items: &[Id], ends: bool) -> Option<Id> {
        let ctx = &mut *self.ctx;
        let mut at = items.iter().position(|&id| Some(id) == ctx.focus)?;
        ctx.claim_keys(if ends { ENDS } else { ARROWS });
        let (n, start) = (items.len(), at);
        for &key in ctx.input.widget_keys() {
            at = match key {
                Key::Up | Key::Left => (at + n - 1) % n,
                Key::Down | Key::Right => (at + 1) % n,
                Key::Home if ends => 0,
                Key::End if ends => n - 1,
                _ => continue,
            };
        }
        if at == start {
            return None;
        }
        (ctx.focus, ctx.focus_visible, ctx.reveal_focus) = (Some(items[at]), true, true);
        Some(items[at])
    }
}

documented! {
    "A radio button, declared with [`Ui::radio`]."; "# #[derive(PartialEq)]\n# enum Size { Small, Large }\n# let mut size = Size::Small;"; "ui.radio(&mut size, Size::Large, \"Large\").disabled(true);";
    #[derive(Debug)]
    pub struct Radio<'v, V> {
        current: &'v mut V,
        value: V,
        text: Range<u32>,
    }
}

impl<'a> Ui<'a> {
    /// A radio button that sets `current` to `value` when clicked, selected while they are equal.
    ///
    /// Buttons sharing `current` form a group, told apart by where `current` is stored, so keep
    /// it in one place across frames, such as a field of the app. The group is one Tab stop: the
    /// selected button, or the first without a selection. Up and Left select the previous
    /// button, Down and Right the next, wrapping at the ends and skipping disabled ones.
    ///
    /// # Examples
    ///
    /// ```
    /// #[derive(PartialEq, Clone, Copy)]
    /// enum Quality {
    ///     Low,
    ///     High,
    /// }
    /// # let mut quality = Quality::Low;
    /// # guirs::doctest::show(move |ui| {
    /// ui.radio(&mut quality, Quality::Low, "Low");
    /// ui.radio(&mut quality, Quality::High, "High");
    /// # });
    /// ```
    pub fn radio<'u, V: PartialEq>(
        &'u mut self,
        current: &'u mut V,
        value: V,
        text: impl Display,
    ) -> Element<'u, 'a, Radio<'u, V>> {
        let text = self.push_text(text);
        Element::new(
            self,
            Radio {
                current,
                value,
                text,
            },
        )
    }
}

impl<V: PartialEq> Widget for Radio<'_, V> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        // The group's bookkeeping comes first: it decides which item holds the Tab stop, and it
        // moves the focus with the arrows. The id is only peeked at, since the seam allocates it.
        let id = ui.peek_id(Kind::Radio);
        let address = std::ptr::from_ref::<V>(self.current).addr();
        let key = Id::ROOT.with(("radio-group", address, std::any::type_name::<V>()));
        let pass = ui.ctx.frames;
        let mut group = match ui.ctx.locals.remove(&key) {
            Some((kept, _)) => kept.downcast::<Group>().unwrap_or_default(),
            None => Box::default(),
        };
        if group.pass != pass {
            group.pass = pass;
            std::mem::swap(&mut group.items, &mut group.last);
            group.items.clear();
            group.was_selected = std::mem::take(&mut group.selected);
            group.target = ui.roving_focus(&group.last, false);
        }
        let t = ui.ctx.theme;
        let style = Style::row().gap(8).dimmed(&t, ui.disabled);
        let spec = Spec::default().register(Register::None);
        let mut c = ui.chrome_with(spec, Kind::Radio, accesskit::Role::RadioButton, style);
        let mut selected = *self.current == self.value;
        let target = group.target == Some(id) && !c.disabled;
        if (c.response.clicked || c.activated || target) && !selected {
            *self.current = self.value;
            (selected, c.response.changed) = (true, true);
        }
        let on = ui.anim(&mut c, if selected { 1.0 } else { 0.0 });
        let hovered = c.response.hovered;
        let hover = ui.anim(&mut c, if hovered { 1.0 } else { 0.0 });
        let size = t.font_size + 2.0;
        let first = !group.was_selected && group.target.is_none() && group.items.is_empty();
        ui.register_item(&c, c.focused || selected || first);
        if !c.disabled {
            group.items.push(id);
            group.selected |= selected;
        }
        ui.ctx.locals.insert(key, (group as Box<dyn std::any::Any>, pass));
        ui.leaf(
            Style::default().w(size).h(size).rounded(size / 2.0).focus_ring(&t, c.ring),
            (0.0, 0.0),
            Content::Radio { on, hover },
        );
        ui.text_leaf_range(self.text.clone(), t.font_size, t.foreground, false);
        ui.end(c, |a| {
            (a.label, a.toggled) = (self.text, Some(selected));
        })
    }
}

documented! {
    "A radio group being declared, created by [`Ui::radio_group`]."; "# let mut plan = 0;"; "ui.radio_group(&mut plan).horizontal().children(|group| {\n    group.item(0, \"Free\");\n    group.item(1, \"Pro\");\n});";
    #[must_use = "a radio group is declared by `children`"]
    pub struct RadioGroup<'u, 'a, V> {
        ui: &'u mut Ui<'a>,
        value: &'u mut V,
        horizontal: bool,
        label: Option<Range<u32>>,
        aria_description: Option<Range<u32>>,
    }
}

/// Declares the radios of a [`RadioGroup`], passed to the closure of [`RadioGroup::children`].
pub struct RadioGroupUi<'u, 'a, 'v, V> {
    ui: &'u mut Ui<'a>,
    value: &'v mut V,
    changed: bool,
}

/// One radio of a group, declared with [`RadioGroupUi::item`] and set up through [`Element`].
pub struct RadioItem<'g, V> {
    current: &'g mut V,
    changed: &'g mut bool,
    value: V,
    text: Range<u32>,
}

impl<V> std::fmt::Debug for RadioGroup<'_, '_, V> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RadioGroup").finish_non_exhaustive()
    }
}

impl<V> std::fmt::Debug for RadioGroupUi<'_, '_, '_, V> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RadioGroupUi").finish_non_exhaustive()
    }
}

impl<V> std::fmt::Debug for RadioItem<'_, V> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RadioItem").finish_non_exhaustive()
    }
}

impl<'a> Ui<'a> {
    documented! {
        "Radio buttons stacked in a column, of which one is chosen: it sets `value` to the value of\nthe one clicked. Screen readers read them as one named group, which a\n[`field`](Ui::field) around it names too.\n\nThe keyboard works as for [`radio`](Ui::radio), which also stands alone. Use the group\nfor the layout and the name of the whole set."; "# let mut theme = 0;"; "let changed = ui.radio_group(&mut theme).children(|group| {\n    group.item(0, \"System\");\n    group.item(1, \"Light\");\n    group.item(2, \"Dark\");\n});\nif changed {\n    // Apply the theme.\n}";
        pub fn radio_group<'u, V: PartialEq>(&'u mut self, value: &'u mut V) -> RadioGroup<'u, 'a, V> {
            RadioGroup {
                ui: self,
                value,
                horizontal: false,
                label: None,
                aria_description: None,
            }
        }
    }
}

impl<'a, V: PartialEq> RadioGroup<'_, 'a, V> {
    mut_method! {
        (mut self); doc "Lays the radios out in a row, wrapping when it is full, instead of a column."; setup "# let mut size = 1;"; ex "ui.radio_group(&mut size).horizontal().children(|group| {\n    group.item(0, \"Small\");\n    group.item(1, \"Medium\");\n    group.item(2, \"Large\");\n});";
        horizontal() {
            self.horizontal = true;
            self
        }
    }

    mut_method! {
        (mut self); doc "Names the group for screen readers, as a form label would."; setup "# let mut plan = 0;"; ex "ui.radio_group(&mut plan).aria_label(\"Plan\").children(|group| {\n    group.item(0, \"Free\");\n    group.item(1, \"Pro\");\n});";
        aria_label(text: impl Display) {
            self.label = Some(self.ui.push_text(text));
            self
        }
    }

    mut_method! {
        (mut self); doc "Tells assistive technology more than the name does, without drawing anything."; setup "# let mut plan = 0;"; ex "ui.radio_group(&mut plan).aria_description(\"Billed monthly\").children(|group| {\n    group.item(0, \"Free\");\n});";
        aria_description(text: impl Display) {
            self.aria_description = Some(self.ui.push_text(text));
            self
        }
    }

    documented! {
        "Declares the radios with `f`, and returns whether one was chosen this frame."; "# let mut plan = 0;"; "ui.radio_group(&mut plan).children(|group| {\n    group.item(0, \"Free\");\n    group.item(1, \"Pro\").disabled(true);\n});";
        pub fn children(self, f: impl FnOnce(&mut RadioGroupUi<'_, 'a, '_, V>)) -> bool {
            let Self {
                ui,
                value,
                horizontal,
                label,
                aria_description,
            } = self;
            let t = ui.ctx.theme;
            let style = match horizontal {
                true => Style::row().flex_wrap().gap(t.spacing * 2.0),
                false => Style::column().gap(t.spacing),
            };
            let node = ui.open(style, Content::Box);
            let id = ui.next_id(Kind::Container);
            let items = ui.ctx.access.len();
            let mut group = RadioGroupUi {
                ui,
                value,
                changed: false,
            };
            f(&mut group);
            let RadioGroupUi { ui, changed, .. } = group;
            ui.ctx.tree.close();
            for access in &mut ui.ctx.access[items..] {
                access.owner.get_or_insert(id);
            }
            let access = ui.describe(id, node, accesskit::Role::RadioGroup);
            access.label = label.unwrap_or_default();
            access.description = aria_description.unwrap_or_default();
            changed
        }
    }
}

impl<'a, 'v, V: PartialEq> RadioGroupUi<'_, 'a, 'v, V> {
    documented! {
        "A radio for `value`, named by `text`."; "# let mut plan = 0;"; "ui.radio_group(&mut plan).children(|group| {\n    group.item(0, \"Free\");\n    group.item(1, \"Team\").disabled(true);\n});";
        pub fn item(&mut self, value: V, text: impl Display) -> Element<'_, 'a, RadioItem<'_, V>> {
            let text = self.ui.push_text(text);
            let item = RadioItem {
                current: &mut *self.value,
                changed: &mut self.changed,
                value,
                text,
            };
            Element::new(&mut *self.ui, item)
        }
    }
}

impl<V: PartialEq> Widget for RadioItem<'_, V> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let radio = Radio {
            current: self.current,
            value: self.value,
            text: self.text,
        };
        let response = radio.show(ui);
        *self.changed |= response.changed;
        response
    }
}
