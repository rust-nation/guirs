//! Accessibility: describes the interface as an AccessKit tree and performs requested actions.
//!
//! Widgets record [`Access`]; the tree is built only while assistive technology is on.

use std::ops::Range;

use accesskit::{
    Action, ActionData, ActionRequest, Affine, Node, NodeId, Rect, Role, Toggled, TreeId, TreeInfo,
    TreeUpdate,
};

use crate::context::Context;
use crate::edit::Cursor;
use crate::id::{Id, IdSet};
use crate::input::{Key, Shortcut};
use crate::layout::NONE;

const ROOT: NodeId = NodeId(u64::MAX);

/// A widget visible to assistive technology.
#[derive(Debug, Clone)]
pub(crate) struct Access {
    pub(crate) id: Id,
    pub(crate) node: u32,
    pub(crate) role: Role,
    /// Name, as a range in `strings` (as are the next four).
    pub(crate) label: Range<u32>,
    /// Text content, input text or selected option.
    pub(crate) value: Range<u32>,
    pub(crate) placeholder: Range<u32>,
    /// What the app says the control does, or a form field's help and error text.
    pub(crate) description: Range<u32>,
    /// Describes the control where `description` is empty, unless it only repeats the name.
    pub(crate) tooltip: Range<u32>,
    /// The widget this node stands for where their ids differ, as a combobox's input does: what
    /// is said of the widget goes here.
    pub(crate) owner: Option<Id>,
    pub(crate) invalid: bool,
    pub(crate) required: bool,
    pub(crate) toggled: Option<bool>,
    /// `toggled` reports neither on nor off.
    pub(crate) mixed: bool,
    pub(crate) selected: Option<bool>,
    /// The current item of a set, such as the page a navigation link leads to.
    pub(crate) current: Option<accesskit::AriaCurrent>,
    pub(crate) expanded: Option<bool>,
    /// (value, min, max, step) of sliders and progress bars.
    pub(crate) numeric: Option<(f64, f64, f64, Option<f64>)>,
    pub(crate) modal: bool,
    /// Focusable and selectable but not editable.
    pub(crate) read_only: bool,
    /// Announced when it appears or changes.
    pub(crate) live: Option<accesskit::Live>,
    pub(crate) disabled: bool,
    /// A disabled control that still accepts focus, but no activation.
    pub(crate) focus_only: bool,
    pub(crate) shortcut: Option<Shortcut>,
    pub(crate) sort: Option<accesskit::SortDirection>,
    /// Tree level, from 0 (accesskit is zero-based, unlike `aria-level`).
    pub(crate) level: Option<usize>,
    /// For a list: how many items it has, including those not built.
    pub(crate) size_of_set: Option<usize>,
    /// For a list item: its index among all, from 0.
    pub(crate) position_in_set: Option<usize>,
    /// Bounds from its own hit areas rather than its node: a link inside a paragraph.
    pub(crate) own_rect: bool,
    /// Speaks for its text, as a button does whatever its role: the text in it is not listed.
    pub(crate) speaks: bool,
}

impl Access {
    /// Whether this node is where widget `id` is described.
    pub(crate) fn is_of(&self, id: Id) -> bool {
        self.id == id || self.owner == Some(id)
    }

    pub(crate) fn new(id: Id, node: u32, role: Role) -> Access {
        Access {
            id,
            node,
            role,
            label: 0..0,
            value: 0..0,
            placeholder: 0..0,
            description: 0..0,
            tooltip: 0..0,
            owner: None,
            invalid: false,
            required: false,
            toggled: None,
            mixed: false,
            selected: None,
            current: None,
            expanded: None,
            numeric: None,
            modal: false,
            read_only: false,
            live: None,
            disabled: false,
            focus_only: false,
            shortcut: None,
            sort: None,
            level: None,
            size_of_set: None,
            position_in_set: None,
            own_rect: false,
            speaks: false,
        }
    }

    fn actions(&self) -> impl Iterator<Item = Action> + '_ {
        let base = actions(self.role);
        // A section offers expanding while collapsed and collapsing while expanded.
        let expandable = self.role == Role::Button && self.expanded.is_some();
        let opens_menu = base.contains(&Action::Click) || base.contains(&Action::Focus);
        let editable = matches!(self.role, Role::TextInput | Role::MultilineTextInput);
        base.iter()
            .copied()
            .chain((!base.is_empty()).then_some(Action::ScrollIntoView))
            .chain(opens_menu.then_some(Action::ShowContextMenu))
            .chain(editable.then_some(Action::SetTextSelection))
            .chain((expandable && self.expanded != Some(true)).then_some(Action::Expand))
            .chain((expandable && self.expanded == Some(true)).then_some(Action::Collapse))
            .filter(|&action| {
                (!self.disabled || self.focus_only && action == Action::Focus)
                    && (!self.read_only || action != Action::SetValue)
            })
    }
}

fn node_id(id: Id) -> NodeId {
    NodeId(id.0)
}

/// Roles whose text children form their name or value and are not listed.
fn speaks_for_children(role: Role) -> bool {
    matches!(
        role,
        Role::Button
            | Role::CheckBox
            | Role::RadioButton
            | Role::Switch
            | Role::ComboBox
            | Role::ListBoxOption
            | Role::MenuItem
            | Role::MenuItemCheckBox
            | Role::Tab
            | Role::Link
            | Role::ColumnHeader
            | Role::TreeItem
            | Role::TextInput
            | Role::MultilineTextInput
            | Role::PasswordInput
            | Role::SpinButton
            | Role::Label
            | Role::Alert
    )
}

impl Context {
    /// Whether `a` is a link inside text that nothing shows, such as one an ellipsis cuts off.
    /// It is left out: its text stays in the paragraph's, and nobody can act on what is unseen.
    fn cut(&self, a: &Access) -> bool {
        a.own_rect && self.rects_of(a.id).is_none()
    }

    fn access_target(&self, id: Id, action: Action) -> Option<&Access> {
        let floor = self.modal_floor();
        self.access
            .iter()
            .find(|a| a.id == id && self.layers[a.node as usize] >= floor && !self.cut(a))
            .filter(|a| a.actions().any(|supported| supported == action))
    }

    /// Resolves assistive focus after the current layout has established availability and scope.
    pub(super) fn apply_assistive_focus(&mut self) -> Option<Id> {
        let id = self.assistive_focus.take()?;
        self.access_target(id, Action::Focus)?;
        self.request_focus(id, true);
        self.entry_focus = None;
        self.settle |= !self.focus_visible;
        self.focus_visible = true;
        self.reveal_focus = true;
        Some(id)
    }

    fenced! {
        "Returns this frame's accessibility tree as a full AccessKit tree update."; "use guirs::{App, Context, Offscreen, Theme, Ui};\n\nstruct Form;\n\nimpl App for Form {\n    fn ui(&mut self, ui: &mut Ui<'_>) {\n        ui.button(\"Submit\");\n    }\n}\n\n# fn main() -> Result<(), guirs::Error> {\nlet mut target = Offscreen::new(200.0, 100.0, 1.0)?;\nlet mut ctx = Context::new(Theme::light());\nctx.frame(&mut target, &mut Form);\n\nlet tree = ctx.accessibility();\nassert!(tree.nodes.iter().any(|(_, node)| node.label() == Some(\"Submit\")));\n# Ok(())\n# }";
        pub fn accessibility(&self) -> TreeUpdate {
            let text = |r: &Range<u32>| &self.strings[r.start as usize..r.end as usize];
            let nodes = &self.tree.nodes;
            let floor = self.modal_floor();
            let mut owner = vec![usize::MAX; nodes.len()];
            for (i, a) in self.access.iter().enumerate() {
                let slot = &mut owner[a.node as usize];
                if *slot == usize::MAX && self.layers[a.node as usize] >= floor {
                    *slot = i;
                }
            }
            let parent_of = |i: usize| {
                let mut p = nodes[self.access[i].node as usize].parent;
                while p != NONE {
                    let k = owner[p as usize];
                    if k != usize::MAX && k != i {
                        return Some(k);
                    }
                    p = nodes[p as usize].parent;
                }
                None
            };
            let parents: Vec<Option<usize>> = (0..self.access.len()).map(parent_of).collect();
            let mut seen = IdSet::default();
            let hidden: Vec<bool> = self
                .access
                .iter()
                .map(|a| self.layers[a.node as usize] < floor || self.cut(a) || !seen.insert(a.id))
                .collect();
            let shown: Vec<bool> = (0..self.access.len())
                .map(|i| {
                    if hidden[i] {
                        return false;
                    }
                    let a = &self.access[i];
                    if matches!(a.role, Role::Label | Role::Heading)
                        && text(&a.label).trim().is_empty()
                        && text(&a.value).trim().is_empty()
                    {
                        return false;
                    }
                    let button = self.access[i].role == Role::Button;
                    let mut ancestor = parents[i];
                    while let Some(p) = ancestor {
                        let role = self.access[p].role;
                        let listed = button && matches!(role, Role::Alert | Role::Label);
                        if hidden[p] || (speaks_for_children(role) || self.access[p].speaks) && !listed
                        {
                            return false;
                        }
                        ancestor = parents[p];
                    }
                    true
                })
                .collect();
            let mut children = vec![Vec::new(); self.access.len()];
            let mut top = Vec::new();
            for i in (0..self.access.len()).filter(|&i| shown[i]) {
                let id = node_id(self.access[i].id);
                match parents[i] {
                    Some(p) => children[p].push(id),
                    None => top.push(id),
                }
            }

            let mut update = Vec::with_capacity(self.access.len() + 1);
            for (i, a) in self.access.iter().enumerate() {
                if !shown[i] {
                    continue;
                }
                let mut node = Node::new(a.role);
                let r = nodes[a.node as usize].rect;
                let r = (self.rects_of(a.id).map(|(_, full)| full)).filter(|_| a.own_rect).unwrap_or(r);
                node.set_bounds(Rect {
                    x0: f64::from(r.x),
                    y0: f64::from(r.y),
                    x1: f64::from(r.right()),
                    y1: f64::from(r.bottom()),
                });
                if !a.label.is_empty() {
                    node.set_label(text(&a.label));
                }
                let editable = matches!(
                    a.role,
                    Role::TextInput | Role::MultilineTextInput | Role::PasswordInput | Role::SpinButton
                );
                if !a.value.is_empty() || editable {
                    node.set_value(text(&a.value));
                }
                if !a.placeholder.is_empty() {
                    node.set_placeholder(text(&a.placeholder));
                }
                if !a.description.is_empty() {
                    node.set_description(text(&a.description));
                } else if !a.tooltip.is_empty() && text(&a.tooltip) != text(&a.label) {
                    node.set_description(text(&a.tooltip));
                }
                if let Some(shortcut) = a.shortcut {
                    node.set_keyboard_shortcut(shortcut.to_string());
                }
                if a.invalid {
                    node.set_invalid(accesskit::Invalid::True);
                }
                if a.required {
                    node.set_required();
                }
                if let Some(on) = a.toggled {
                    node.set_toggled(if a.mixed {
                        Toggled::Mixed
                    } else {
                        Toggled::from(on)
                    });
                }
                if let Some(selected) = a.selected {
                    node.set_selected(selected);
                }
                if let Some(current) = a.current {
                    node.set_aria_current(current);
                }
                if let Some(expanded) = a.expanded {
                    node.set_expanded(expanded);
                }
                if let Some((value, min, max, step)) = a.numeric {
                    node.set_numeric_value(value);
                    node.set_min_numeric_value(min);
                    node.set_max_numeric_value(max);
                    if let Some(step) = step {
                        node.set_numeric_value_step(step);
                    }
                }
                if a.read_only {
                    node.set_read_only();
                }
                if a.modal {
                    node.set_modal();
                }
                if let Some(sort) = a.sort {
                    node.set_sort_direction(sort);
                }
                if let Some(level) = a.level {
                    node.set_level(level);
                }
                if let Some(size) = a.size_of_set {
                    node.set_size_of_set(size);
                }
                if let Some(position) = a.position_in_set {
                    node.set_position_in_set(position);
                }
                if let Some(live) = a.live {
                    node.set_live(live);
                }
                if a.disabled {
                    node.set_disabled();
                }
                for action in a.actions() {
                    node.add_action(action);
                }
                node.set_children(std::mem::take(&mut children[i]));
                update.push((node_id(a.id), node));
            }
            let mut root = Node::new(Role::Window);
            root.set_transform(Affine::scale(f64::from(self.scale)));
            root.set_children(top);
            update.push((ROOT, root));

            let focus = (self.focus)
                .filter(|id| (0..self.access.len()).any(|i| shown[i] && self.access[i].id == *id));
            TreeUpdate {
                nodes: update,
                tree: Some(TreeInfo {
                    root: ROOT,
                    toolkit_name: Some("GUIRS".to_owned()),
                    toolkit_version: Some(env!("CARGO_PKG_VERSION").to_owned()),
                }),
                tree_id: TreeId::ROOT,
                focus: focus.map_or(ROOT, node_id),
            }
        }
    }

    fenced! {
        "Performs an action requested by assistive technology and returns whether it is supported.\n\nSupports click, focus, setting input text and stepping a slider, expanding and collapsing a\nsection, scrolling a widget into view, opening its context menu and setting a text selection,\napplied next frame in the order they arrived, each to its own target."; "# struct Hello;\n# impl guirs::App for Hello {\n#     fn ui(&mut self, ui: &mut guirs::Ui<'_>) {\n#         ui.button(\"Hello\");\n#     }\n# }\n# fn main() -> Result<(), guirs::Error> {\n# let mut target = guirs::Offscreen::new(200.0, 100.0, 1.0)?;\n# let mut ctx = guirs::Context::new(guirs::Theme::light());\n# let mut app = Hello;\n# ctx.frame(&mut target, &mut app);\nuse guirs::accesskit::{Action, ActionRequest, Role, TreeId};\n\nlet tree = ctx.accessibility();\nlet (button, _) = tree.nodes.iter().find(|(_, node)| node.role() == Role::Button).unwrap();\nlet request = ActionRequest {\n    action: Action::Click,\n    target_tree: TreeId::ROOT,\n    target_node: *button,\n    data: None,\n};\nassert!(ctx.accessibility_action(request));\nctx.frame(&mut target, &mut app);\n# Ok(())\n# }";
        pub fn accessibility_action(&mut self, request: ActionRequest) -> bool {
            let Some(target) = self.access_target(Id(request.target_node.0), request.action) else {
                return false;
            };
            let id = target.id;
            let pending = match request.action {
                Action::Click => AccessRequest::Click,
                Action::Focus => AccessRequest::Focus,
                Action::SetValue => {
                    let value = match request.data {
                        Some(ActionData::Value(text)) => text.into(),
                        Some(ActionData::NumericValue(n))
                            if target.role == Role::SpinButton && n.is_finite() =>
                        {
                            if n.fract() == 0.0 {
                                format!("{n:.0}")
                            } else {
                                n.to_string()
                            }
                        }
                        _ => return false,
                    };
                    AccessRequest::SetValue(value)
                }
                Action::Increment => AccessRequest::Step(Key::Up),
                Action::Decrement => AccessRequest::Step(Key::Down),
                // A section toggles as a click on its title does.
                Action::Expand | Action::Collapse => AccessRequest::Click,
                Action::ScrollIntoView => AccessRequest::ScrollIntoView,
                Action::ShowContextMenu => AccessRequest::ShowContextMenu,
                Action::SetTextSelection => {
                    let Some(ActionData::SetTextSelection(selection)) = request.data else {
                        return false;
                    };
                    // The positions count characters of the target's value; the selection is in
                    // bytes.
                    let value =
                        &self.strings[target.value.start as usize..target.value.end as usize];
                    let at = |index: usize| {
                        value.chars().take(index).map(char::len_utf8).sum::<usize>()
                    };
                    AccessRequest::SetTextSelection(Cursor::span(
                        at(selection.anchor.character_index),
                        at(selection.focus.character_index),
                    ))
                }
                _ => return false,
            };
            self.access_requests.push_back((id, pending));
            true
        }
    }

    /// Applies the oldest request from assistive technology whose target is still shown above any
    /// modal, unless this pass has typed input or a pointer click, which go first. Returns whether
    /// one was applied.
    pub(crate) fn apply_access_request(&mut self) -> bool {
        if !self.input.widget_keys().is_empty()
            || !self.input.widget_text().is_empty()
            || self.input.widget_pasted()
            || self.clicked.is_some()
        {
            return false;
        }
        let (id, request) = loop {
            let Some((id, request)) = self.access_requests.pop_front() else {
                return false;
            };
            if self.access_target(id, request.action()).is_some() {
                break (id, request);
            }
        };
        match request {
            AccessRequest::Click => {
                (self.clicked, self.clicks) = (Some(id), 1);
            }
            AccessRequest::Focus => self.assistive_focus = Some(id),
            AccessRequest::SetValue(text) => self.access_value = Some((id, text)),
            AccessRequest::Step(key) => {
                self.focus = Some(id);
                self.input.keys.push(key);
            }
            AccessRequest::ScrollIntoView => self.reveal = Some(id),
            AccessRequest::ShowContextMenu => {
                let at = self.input.pointer.unwrap_or_else(|| {
                    self.rects_of(id).map_or((0.0, 0.0), |(visible, _)| (visible.x, visible.y))
                });
                self.menus.insert(id, (at, self.frames));
            }
            AccessRequest::SetTextSelection(cursor) => self.text_selection = Some((id, cursor)),
        }
        true
    }
}

/// An action from assistive technology waiting for its pass.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum AccessRequest {
    Click,
    Focus,
    SetValue(String),
    /// A key the target steps with.
    Step(Key),
    /// A widget to scroll into view.
    ScrollIntoView,
    /// The context menu of a widget to open.
    ShowContextMenu,
    /// The selection to set, from the anchor to the caret, in bytes.
    SetTextSelection(Cursor),
}

impl AccessRequest {
    fn action(&self) -> Action {
        match self {
            Self::Click => Action::Click,
            Self::Focus => Action::Focus,
            Self::SetValue(_) => Action::SetValue,
            Self::Step(Key::Up) => Action::Increment,
            Self::Step(_) => Action::Decrement,
            Self::ScrollIntoView => Action::ScrollIntoView,
            Self::ShowContextMenu => Action::ShowContextMenu,
            Self::SetTextSelection(_) => Action::SetTextSelection,
        }
    }
}

fn actions(role: Role) -> &'static [Action] {
    match role {
        Role::Button
        | Role::CheckBox
        | Role::RadioButton
        | Role::Switch
        | Role::ListBoxOption
        | Role::MenuItem
        | Role::MenuItemCheckBox
        | Role::Tab
        | Role::Link
        | Role::ColumnHeader
        | Role::TreeItem => &[Action::Click, Action::Focus],
        Role::Row => &[Action::Click],
        Role::Table => &[Action::Focus],
        Role::ComboBox => &[Action::Click, Action::Focus],
        Role::TextInput | Role::MultilineTextInput | Role::PasswordInput => {
            &[Action::Focus, Action::SetValue]
        }
        Role::Slider => &[
            Action::Focus,
            Action::SetValue,
            Action::Increment,
            Action::Decrement,
        ],
        Role::SpinButton => &[
            Action::Focus,
            Action::SetValue,
            Action::Increment,
            Action::Decrement,
        ],
        Role::TabList | Role::Splitter | Role::TitleBar => &[Action::Focus],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Theme;

    /// A context with one shown widget whose value is `text`, as `set` adjusts it.
    fn context(node: u32, role: Role, text: &str, set: impl FnOnce(&mut Access)) -> Context {
        let mut ctx = Context::new(Theme::light());
        let mut a = Access::new(Id(u64::from(node)), node, role);
        ctx.strings.push_str(text);
        a.value = 0..ctx.strings.len() as u32;
        set(&mut a);
        ctx.access.push(a);
        while ctx.layers.len() <= node as usize {
            ctx.layers.push(0);
        }
        ctx
    }

    fn request(action: Action, node: u32, data: Option<ActionData>) -> ActionRequest {
        ActionRequest {
            action,
            target_tree: TreeId::ROOT,
            target_node: NodeId(u64::from(node)),
            data,
        }
    }

    #[test]
    fn a_collapsed_section_advertises_expand_and_routes_it_to_the_toggle() {
        let mut ctx = context(3, Role::Button, "", |a| a.expanded = Some(false));
        assert!(ctx.access[0].actions().any(|a| a == Action::Expand));
        assert!(ctx.accessibility_action(request(Action::Expand, 3, None)));
        assert_eq!(
            ctx.access_requests.front().map(|(_, r)| r),
            Some(&AccessRequest::Click)
        );
        assert!(ctx.apply_access_request());
        assert_eq!(ctx.clicked, Some(Id(3)));
        assert_eq!(ctx.clicks, 1);
        // Already collapsed: collapsing again is not offered.
        assert!(!ctx.access[0].actions().any(|a| a == Action::Collapse));
        assert!(!ctx.accessibility_action(request(Action::Collapse, 3, None)));
    }

    #[test]
    fn an_expanded_section_advertises_collapse_and_routes_it_to_the_toggle() {
        let mut ctx = context(3, Role::Button, "", |a| a.expanded = Some(true));
        assert!(ctx.access[0].actions().any(|a| a == Action::Collapse));
        assert!(ctx.accessibility_action(request(Action::Collapse, 3, None)));
        assert_eq!(
            ctx.access_requests.front().map(|(_, r)| r),
            Some(&AccessRequest::Click)
        );
        assert!(ctx.apply_access_request());
        assert_eq!(ctx.clicked, Some(Id(3)));
        // Already expanded: expanding again is not offered.
        assert!(!ctx.access[0].actions().any(|a| a == Action::Expand));
        assert!(!ctx.accessibility_action(request(Action::Expand, 3, None)));
    }

    #[test]
    fn a_plain_or_disabled_button_offers_neither_expand_nor_collapse() {
        let mut ctx = context(3, Role::Button, "", |_| {});
        assert!(!ctx.access[0].actions().any(|a| matches!(a, Action::Expand | Action::Collapse)));
        assert!(!ctx.accessibility_action(request(Action::Expand, 3, None)));
        let mut ctx = context(3, Role::Button, "", |a| {
            a.expanded = Some(false);
            a.disabled = true;
        });
        assert!(!ctx.access[0].actions().any(|a| a == Action::Expand));
        assert!(!ctx.accessibility_action(request(Action::Expand, 3, None)));
    }

    #[test]
    fn a_scroll_into_view_request_reveals_the_widget() {
        let mut ctx = context(3, Role::Button, "", |_| {});
        assert!(ctx.access[0].actions().any(|a| a == Action::ScrollIntoView));
        assert!(ctx.accessibility_action(request(Action::ScrollIntoView, 3, None)));
        assert_eq!(
            ctx.access_requests.front().map(|(_, r)| r),
            Some(&AccessRequest::ScrollIntoView)
        );
        assert!(ctx.apply_access_request());
        assert_eq!(ctx.reveal, Some(Id(3)));
    }

    #[test]
    fn a_show_context_menu_request_opens_the_menu_of_its_target() {
        let mut ctx = context(3, Role::Button, "", |_| {});
        assert!(ctx.access[0].actions().any(|a| a == Action::ShowContextMenu));
        assert!(ctx.accessibility_action(request(Action::ShowContextMenu, 3, None)));
        assert_eq!(
            ctx.access_requests.front().map(|(_, r)| r),
            Some(&AccessRequest::ShowContextMenu)
        );
        assert!(ctx.apply_access_request());
        assert!(ctx.menus.contains_key(&Id(3)));
    }

    #[test]
    fn a_set_text_selection_request_selects_the_text_of_its_target() {
        let mut ctx = context(3, Role::MultilineTextInput, "héllo wörld", |_| {});
        assert!(ctx.access[0].actions().any(|a| a == Action::SetTextSelection));
        let selection = accesskit::TextSelection {
            anchor: accesskit::TextPosition {
                node: NodeId(9),
                character_index: 1,
            },
            focus: accesskit::TextPosition {
                node: NodeId(3),
                character_index: 4,
            },
        };
        assert!(ctx.accessibility_action(request(
            Action::SetTextSelection,
            3,
            Some(ActionData::SetTextSelection(selection))
        )));
        // Character 4 of "héllo wörld" is byte 5, past the two-byte 'é'.
        assert_eq!(
            ctx.access_requests.front().map(|(_, r)| r),
            Some(&AccessRequest::SetTextSelection(Cursor::span(1, 5)))
        );
        assert!(ctx.apply_access_request());
        assert_eq!(ctx.text_selection, Some((Id(3), Cursor::span(1, 5))));
        // Without the selection there is nothing to set.
        assert!(!ctx.accessibility_action(request(Action::SetTextSelection, 3, None)));
    }

    #[test]
    fn a_widget_without_actions_offers_none_of_the_new_ones() {
        let mut ctx = context(3, Role::Window, "", |_| {});
        assert!(!ctx.access[0].actions().any(|_| true));
        assert!(!ctx.accessibility_action(request(Action::ScrollIntoView, 3, None)));
        assert!(!ctx.accessibility_action(request(Action::ShowContextMenu, 3, None)));
    }
}
