//! Toggle group: toggles for one choice, or several, among a few.

use std::fmt::Display;
use std::ops::Range;

use super::toggle::{Face, INSET};
use super::{Element, IconSource, Response, Size, Ui, Widget};
use crate::element::Content;
use crate::id::Id;
use crate::style::Style;

/// A group's one Tab stop and the toggles it moves among, kept from pass to pass.
#[derive(Debug, Default)]
struct Roving {
    /// Enabled toggles in order, of the previous pass and this one so far.
    last: Vec<Id>,
    items: Vec<Id>,
    /// The first enabled toggle pressed, of the previous pass and this one so far.
    was_pressed: Option<Id>,
    pressed: Option<Id>,
    /// The toggle Tab stops at, `None` before the group was first declared.
    stop: Option<Id>,
}

/// What the application keeps: one value or none, or several in the order they were pressed.
#[derive(Debug)]
enum Chosen<'v, V> {
    One(&'v mut Option<V>),
    Many(&'v mut Vec<V>),
}

documented! {
    "A toggle group being declared, created by [`Ui::toggle_group`] or\n[`Ui::multi_toggle_group`]."; "# let mut view = Some(\"list\");"; "ui.toggle_group(&mut view).outline().children(|group| {\n    group.item(\"list\", \"List\");\n    group.item(\"grid\", \"Grid\");\n});";
    #[must_use = "a toggle group is declared by `children`"]
    pub struct ToggleGroup<'u, 'a, V> {
        ui: &'u mut Ui<'a>,
        chosen: Chosen<'u, V>,
        outline: bool,
        size: Size,
        label: Option<Range<u32>>,
        aria_description: Option<Range<u32>>,
    }
}

/// Declares the toggles of a [`ToggleGroup`], passed to the closure of
/// [`ToggleGroup::children`].
pub struct ToggleGroupUi<'u, 'a, 'v, V> {
    ui: &'u mut Ui<'a>,
    chosen: &'u mut Chosen<'v, V>,
    outline: bool,
    size: Size,
    changed: bool,
    roving: Box<Roving>,
}

/// One toggle of a group, declared with [`ToggleGroupUi::item`] and set up through
/// [`Element`].
pub struct ToggleItem<'g, 'v, V> {
    chosen: &'g mut Chosen<'v, V>,
    changed: &'g mut bool,
    roving: &'g mut Roving,
    value: V,
    face: Face,
}

impl<V> std::fmt::Debug for ToggleItem<'_, '_, V> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ToggleItem").finish_non_exhaustive()
    }
}

impl<V> std::fmt::Debug for ToggleGroupUi<'_, '_, '_, V> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ToggleGroupUi").finish_non_exhaustive()
    }
}

impl<V> std::fmt::Debug for ToggleGroup<'_, '_, V> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ToggleGroup").finish_non_exhaustive()
    }
}

impl<'a> Ui<'a> {
    documented! {
        "Toggles of which one is pressed, or none: pressing one sets `value` to its value and\nreleases the others, and pressing it again sets `None`. For a few options shown side by\nside, such as a text alignment; [`tabs`](Ui::tabs) suit pages, where one is always\nchosen.\n\nThe group is one Tab stop: the pressed toggle, or the first. Arrows move focus to the\nprevious or next toggle, wrapping, and Home and End to the ends; Space and Enter press."; "# let mut align = Some(0);"; "let changed = ui.toggle_group(&mut align).children(|group| {\n    group.item(0, \"Left\");\n    group.item(1, \"Center\");\n    group.item(2, \"Right\");\n});\nif changed {\n    // Align the paragraph.\n}";
        pub fn toggle_group<'u, V: PartialEq>(
            &'u mut self,
            value: &'u mut Option<V>,
        ) -> ToggleGroup<'u, 'a, V> {
            ToggleGroup {
                ui: self,
                chosen: Chosen::One(value),
                outline: false,
                size: Size::Medium,
                label: None,
                aria_description: None,
            }
        }
    }

    documented! {
        "Toggles of which any number are pressed. `values` holds their values in the order they\nwere pressed.\n\nThe keyboard works as in [`toggle_group`](Ui::toggle_group); Tab stops at the first\npressed toggle."; "# let mut styles = vec![\"bold\"];"; "ui.multi_toggle_group(&mut styles).children(|group| {\n    group.item(\"bold\", \"Bold\");\n    group.item(\"italic\", \"Italic\");\n});";
        pub fn multi_toggle_group<'u, V: PartialEq>(
            &'u mut self,
            values: &'u mut Vec<V>,
        ) -> ToggleGroup<'u, 'a, V> {
            ToggleGroup {
                ui: self,
                chosen: Chosen::Many(values),
                outline: false,
                size: Size::Medium,
                label: None,
                aria_description: None,
            }
        }
    }
}

impl<'a, V: PartialEq> ToggleGroup<'_, 'a, V> {
    mut_method! {
        (mut self); doc "A border around the group."; setup "# let mut view = Some(0);"; ex "ui.toggle_group(&mut view).outline().children(|group| {\n    group.item(0, \"Day\");\n    group.item(1, \"Week\");\n});";
        outline() {
            self.outline = true;
            self
        }
    }

    mut_method! {
        (mut self); doc "The small size."; setup "# let mut view = Some(0);"; ex "ui.toggle_group(&mut view).small().children(|group| {\n    group.item(0, \"Day\");\n    group.item(1, \"Week\");\n});";
        small() {
            self.size = Size::Small;
            self
        }
    }

    mut_method! {
        (mut self); doc "The large size."; setup "# let mut view = Some(0);"; ex "ui.toggle_group(&mut view).large().children(|group| {\n    group.item(0, \"Day\");\n    group.item(1, \"Week\");\n});";
        large() {
            self.size = Size::Large;
            self
        }
    }

    mut_method! {
        (mut self); doc "Names the group for screen readers, as a form label would."; setup "# let mut align = Some(0);"; ex "ui.toggle_group(&mut align).aria_label(\"Alignment\").children(|group| {\n    group.item(0, \"Left\");\n    group.item(1, \"Right\");\n});";
        aria_label(text: impl Display) {
            self.label = Some(self.ui.push_text(text));
            self
        }
    }

    mut_method! {
        (mut self); doc "Tells assistive technology more than the name does, without drawing anything."; setup "# let mut align = Some(0);"; ex "ui.toggle_group(&mut align).aria_description(\"Applies to the paragraph\").children(|group| {\n    group.item(0, \"Left\");\n});";
        aria_description(text: impl Display) {
            self.aria_description = Some(self.ui.push_text(text));
            self
        }
    }

    documented! {
        "Declares the toggles with `f`, and returns whether one was pressed or released this\nframe."; "# let mut marks: Vec<u8> = Vec::new();"; "ui.multi_toggle_group(&mut marks).children(|group| {\n    group.item(0, \"Star\").icon(IconName::Star).icon_only().tooltip(\"Star\");\n    group.item(1, \"Lock\").icon(IconName::Lock).icon_only().tooltip(\"Lock\");\n});";
        pub fn children(mut self, f: impl FnOnce(&mut ToggleGroupUi<'_, 'a, '_, V>)) -> bool {
            let ui = self.ui;
            let t = ui.ctx.theme;
            let height = self.size.height(&t);
            let style = match self.outline {
                true => {
                    let style = Style::row().h(height).p(INSET).gap(2).items_stretch();
                    style.border(1, t.border_strong).rounded(t.radius)
                }
                false => Style::row().gap(2),
            };
            let node = ui.open(style, Content::Box);
            let id = ui.next_id(super::Kind::Container);
            let key = id.with("roving");
            let mut roving = match ui.ctx.locals.remove(&key) {
                Some((kept, _)) => kept.downcast::<Roving>().unwrap_or_default(),
                None => Box::default(),
            };
            std::mem::swap(&mut roving.items, &mut roving.last);
            roving.items.clear();
            roving.was_pressed = roving.pressed.take();
            ui.roving_focus(&roving.last, true);
            let focus = ui.ctx.focus.filter(|f| roving.last.contains(f));
            roving.stop = focus.or(roving.was_pressed).or(roving.last.first().copied());
            let items = ui.ctx.access.len();
            let mut group = ToggleGroupUi {
                ui,
                chosen: &mut self.chosen,
                outline: self.outline,
                size: self.size,
                changed: false,
                roving,
            };
            f(&mut group);
            let ToggleGroupUi {
                ui,
                changed,
                roving,
                ..
            } = group;
            let frame = ui.ctx.frames;
            ui.ctx.locals.insert(key, (roving as Box<dyn std::any::Any>, frame));
            ui.ctx.tree.close();
            for access in &mut ui.ctx.access[items..] {
                access.owner.get_or_insert(id);
            }
            let access = ui.describe(id, node, accesskit::Role::Group);
            access.label = self.label.unwrap_or_default();
            access.description = self.aria_description.unwrap_or_default();
            changed
        }
    }
}

impl<'a, 'v, V: PartialEq> ToggleGroupUi<'_, 'a, 'v, V> {
    documented! {
        "A toggle for `value`, named by `text`."; "# let mut zoom = Some(100);"; "ui.toggle_group(&mut zoom).children(|group| {\n    group.item(50, \"50%\");\n    group.item(100, \"100%\");\n    group.item(200, \"200%\").disabled(true);\n});";
        pub fn item(&mut self, value: V, text: impl Display) -> Element<'_, 'a, ToggleItem<'_, 'v, V>> {
            let text = self.ui.push_text(text);
            let item = ToggleItem {
                chosen: &mut *self.chosen,
                changed: &mut self.changed,
                roving: &mut self.roving,
                value,
                face: Face {
                    text,
                    icon: None,
                    icon_only: false,
                    outline: false,
                    size: self.size,
                    inside: self.outline,
                    tab_stop: true,
                },
            };
            Element::new(&mut *self.ui, item)
        }
    }
}

impl<V: PartialEq> Element<'_, '_, ToggleItem<'_, '_, V>> {
    self_method! { (self); doc "The icon before the text."; setup "# let mut view = Some(0);"; ex "ui.toggle_group(&mut view).children(|group| {\n    group.item(0, \"List\").icon(IconName::List);\n    group.item(1, \"Images\").icon(IconName::Image);\n});";
        icon(icon: impl Into<IconSource>) {
            self.with(|item| item.face.icon = Some(icon.into()))
        }
    }

    self_method! { (self); doc "Shows only the icon, in a square. The text still names the toggle to screen readers; add\na [tooltip](Element::tooltip) for everyone else."; setup "# let mut view = Some(0);"; ex "ui.toggle_group(&mut view).outline().children(|group| {\n    group.item(0, \"List\").icon(IconName::List).icon_only().tooltip(\"List\");\n    group.item(1, \"Images\").icon(IconName::Image).icon_only().tooltip(\"Images\");\n});";
        icon_only() {
            self.with(|item| item.face.icon_only = true)
        }
    }
}

impl<V: PartialEq> Widget for ToggleItem<'_, '_, V> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let ToggleItem {
            chosen,
            changed,
            roving,
            value,
            mut face,
        } = self;
        let id = ui.peek_id(super::Kind::Button);
        let first = roving.stop.is_none() && roving.items.is_empty();
        face.tab_stop = ui.ctx.focus == Some(id) || roving.stop == Some(id) || first;
        let mut pressed = false;
        let response = face.show(ui, |clicked| {
            *changed |= clicked;
            pressed = match chosen {
                Chosen::One(current) => {
                    let pressed = current.as_ref() == Some(&value);
                    if clicked {
                        **current = (!pressed).then_some(value);
                    }
                    pressed != clicked
                }
                Chosen::Many(values) => {
                    let at = values.iter().position(|v| *v == value);
                    match (clicked, at) {
                        (true, Some(at)) => drop(values.remove(at)),
                        (true, None) => values.push(value),
                        (false, _) => {}
                    }
                    at.is_some() != clicked
                }
            };
            pressed
        });
        if ui.disabled {
            return response;
        }
        roving.items.push(id);
        if pressed && roving.pressed.is_none() {
            roving.pressed = Some(id);
        }
        response
    }
}
