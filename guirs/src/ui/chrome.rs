//! The part every interactive widget shares.
//!
//! A control is not just its pixels. Before it draws anything it needs an identity, a
//! [`Response`], a claim on the keyboard, a node in the tree, a place in the pointer and Tab
//! orders, and a description for assistive technology. Those are seven steps with an order, and
//! each one used to be a separate [`Ui`] method that every widget called for itself: the same
//! thirteen lines in thirty-six files, with the eleventh line (a Tab stop) forgotten in most of
//! them.
//!
//! [`Ui::chrome`] does all seven in one call and returns a [`Chrome`], the widget's handle for
//! the rest of its life: [`Ui::anim`], [`Ui::fade`] and [`Ui::end`]. A widget keeps only what is
//! its own — the state it changes and what it draws.
//!
//! ```ignore
//! fn show(self, ui: &mut Ui<'_>) -> Response {
//!     let mut c = ui.chrome(Kind::Check, Role::CheckBox, style);
//!     if c.response.clicked || c.activated {
//!         self.checked = !self.checked;
//!         c.response.changed = true;
//!     }
//!     let box_ = ui.track(&mut c, 0, f32::from(self.checked));
//!     let hover = ui.fade(&mut c, c.response.hovered);
//!     ui.leaf(inner_style, (0.0, 0.0), Content::Check { checked: box_, hover });
//!     ui.end(c, |a| a.toggled = Some(self.checked))
//! }
//! ```

use accesskit::Role;

use super::{Access, Content, Id, Kind, Response, Ui};
use crate::input::KeySet;
use crate::style::Style;

/// What a widget does with the keyboard focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Focus {
    /// Takes focus when pressed, and claims its keys while focused: a control.
    #[default]
    Take,
    /// Reads the focus without taking it from a press, for a control that cannot be pressed,
    /// such as a disabled one that still accepts focus.
    Read,
    /// No focus at all: what only shows something, such as the current page of a breadcrumb.
    None,
}

/// Where a widget goes in the pointer and Tab orders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Register {
    /// Presses reach it and Tab enters it once: the usual control.
    #[default]
    Control,
    /// Presses reach it, but Tab enters only the stop of its group: an item of a segmented
    /// control, a radio or a menu.
    Item { stop: bool },
    /// It takes the presses, but they pass through it to the widget behind: a disabled control
    /// whose focus still shows what it does.
    Passive,
    /// It only shows something, inside a widget that takes the presses of that area.
    Decoration,
    /// Nothing: the widget registers its own parts, as a menu item does with its submenu.
    None,
}

/// How [`Ui::chrome`] makes the widget. The defaults suit a control that takes presses.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Spec {
    /// The keys it claims while focused.
    pub(crate) keys: KeySet,
    pub(crate) focus: Focus,
    pub(crate) register: Register,
    /// Whether it can hold the focus at all; `None` follows the enclosing scope, which lets a
    /// disabled control hold none.
    pub(crate) focusable: Option<bool>,
}

impl Default for Spec {
    fn default() -> Spec {
        Spec {
            keys: KeySet::ACTIVATE,
            focus: Focus::Take,
            register: Register::Control,
            focusable: None,
        }
    }
}

impl Spec {
    /// A widget that takes no keys while focused: one that owns no command of its own.
    pub(crate) fn idle() -> Spec {
        Spec {
            keys: KeySet::default(),
            ..Spec::default()
        }
    }

    pub(crate) fn focus(mut self, focus: Focus) -> Spec {
        self.focus = focus;
        self
    }

    pub(crate) fn register(mut self, register: Register) -> Spec {
        self.register = register;
        self
    }

    /// Whether it can hold the focus even while disabled, which a [`Focus::Read`] control wants.
    pub(crate) fn focusable(mut self, focusable: bool) -> Spec {
        self.focusable = Some(focusable);
        self
    }

    /// The keys it claims while focused, when they are not just Space and Enter: a menu item
    /// with a submenu also takes Right.
    pub(crate) fn keys(mut self, keys: KeySet) -> Spec {
        self.keys = keys;
        self
    }
}

/// A widget that has started: its identity, response, focus, node and place for assistive
/// technology. Made by [`Ui::chrome`], finished by [`Ui::end`].
#[derive(Debug)]
pub(crate) struct Chrome {
    pub(crate) id: Id,
    /// The node the widget declared, which its children and leaves go in.
    pub(crate) node: u32,
    /// The widget's interaction result, which it fills as it runs.
    pub(crate) response: Response,
    /// Strength of the focus ring, 0 to 1.
    pub(crate) ring: f32,
    /// Whether it holds the focus.
    pub(crate) focused: bool,
    /// Whether Space or Enter activated it while focused, which also tells the framework that a
    /// key press was spent on a widget rather than on the app.
    pub(crate) activated: bool,
    /// Whether an enclosing scope disabled it.
    pub(crate) disabled: bool,
    /// The next animation slot it has not used; see [`Ui::anim`].
    slot: u8,
    /// Its entry in `Context::access`, which [`Ui::end`] fills.
    access: usize,
    /// Its place in the Tab order, if it has one, so that a widget whose focus target is one of
    /// its leaves can move it there.
    stop: Option<usize>,
}

impl Chrome {
    /// The next animation slot, so that two animations of one widget never share state.
    fn next_slot(&mut self) -> u8 {
        let slot = self.slot;
        self.slot = self.slot.wrapping_add(1);
        slot
    }
}

impl<'a> Ui<'a> {
    /// Starts a control: identity, [`Response`], a claim on the keyboard, the framework's
    /// visible node, pointer and Tab registration, and a place in the accessibility tree.
    ///
    /// Finish with [`Ui::end`], which fills that place and closes the node.
    pub(super) fn chrome(&mut self, kind: Kind, role: Role, style: Style) -> Chrome {
        self.chrome_with(Spec::default(), kind, role, style)
    }

    /// As [`Ui::chrome`], for a widget whose focus, keys or registration differ.
    pub(super) fn chrome_with(
        &mut self,
        spec: Spec,
        kind: Kind,
        role: Role,
        style: Style,
    ) -> Chrome {
        let disabled = self.disabled;
        let id = self.next_id(kind);
        let focusable = spec.focusable.unwrap_or(!disabled);
        let response = self.respond_with_focus(id, focusable);
        let (focused, ring) = match spec.focus {
            Focus::Take => self.take_focus(id, spec.keys),
            Focus::Read => self.focus_state(id, spec.keys),
            Focus::None => (false, 0.0),
        };
        let activated = focused && !disabled && self.activated(focused);
        if response.hovered && matches!(spec.register, Register::Control | Register::Item { .. }) {
            self.ctx.cursor = if disabled {
                crate::CursorIcon::NotAllowed
            } else {
                crate::CursorIcon::Pointer
            };
        }
        let node = self.open(style, Content::Box);
        let stops = self.ctx.focusables.len();
        match spec.register {
            Register::Control => self.interactive(id, node),
            Register::Item { stop } => {
                if !disabled {
                    self.ctx.widgets.push((id, node));
                }
                self.focus_item(id, node, stop);
            }
            Register::Passive => self.widget(id, node, true),
            Register::Decoration => self.decoration(id, node),
            Register::None => {}
        }
        let access = self.ctx.access.len();
        self.ctx.access.push(Access::new(id, node, role));
        let stop = match self.ctx.focusables.len() > stops {
            true => Some(self.ctx.focusables.len() - 1),
            false => None,
        };
        Chrome {
            id,
            node,
            response,
            ring,
            focused,
            activated,
            disabled,
            slot: 0,
            access,
            stop,
        }
    }

    /// Restyles the widget's node, where what it looks like depends on animations that needed the
    /// widget's id: the usual case, since the focus ring fades in with its own.
    pub(super) fn restyle(&mut self, c: &Chrome, style: Style) {
        self.ctx.tree.nodes[c.node as usize].style = style;
    }

    /// Registers the widget the way its group asks. A group keeps one Tab stop for all its
    /// items, so only the item the group names takes it, and a disabled item still lies in the
    /// Tab order without being reachable by the pointer.
    pub(super) fn register_item(&mut self, c: &Chrome, stop: bool) {
        if c.disabled {
            self.focus_order(c.id, c.node);
        } else {
            self.ctx.widgets.push((c.id, c.node));
            self.focus_item(c.id, c.node, stop);
        }
    }

    /// Gives a disabled widget a Tab stop anyway: a control that keeps the focus while disabled,
    /// so that its focus can still say what it does.
    pub(super) fn keep_tab_stop(&mut self, c: &Chrome) {
        if !self.ctx.focusables.iter().any(|&(id, _)| id == c.id) {
            self.ctx.focusables.push((c.id, c.node));
        }
    }

    /// Points the widget's Tab stop at one of its leaves rather than at its own node: the track
    /// of a switch, whose box may be wider than the part that shows the ring.
    pub(super) fn stop_at(&mut self, c: &mut Chrome, node: u32) {
        if let Some(index) = c.stop {
            self.ctx.focusables[index].1 = node;
        }
    }

    /// Animates the widget's next free slot towards `target` over the theme's motion, returning
    /// where it is now.
    pub(super) fn anim(&mut self, c: &mut Chrome, target: f32) -> f32 {
        let slot = c.next_slot();
        self.ctx.animate(c.id, slot, target)
    }

    /// As [`Ui::anim`], taking `factor` times the theme's motion: slower for a reveal, whose
    /// height should follow the pointer less closely than a hover does.
    pub(super) fn anim_motion(
        &mut self,
        c: &mut Chrome,
        target: f32,
        motion: crate::motion::Motion,
    ) -> f32 {
        let slot = c.next_slot();
        self.ctx.animate_with(c.id, slot, target, motion)
    }

    /// Fades a slot in or out: a hover, a press, a focus ring of the widget's own.
    pub(super) fn fade(&mut self, c: &mut Chrome, on: bool) -> f32 {
        let slot = c.next_slot();
        self.ctx.fade(c.id, slot, on, 1.0)
    }

    /// Fills the widget's place for assistive technology and closes its node, returning the
    /// response it accumulated.
    ///
    /// `describe` names it and says what it is: the fields it does not set stay as the role's
    /// default. Whether it is disabled is already set from the enclosing scope.
    pub(super) fn end(&mut self, c: Chrome, describe: impl FnOnce(&mut Access)) -> Response {
        if let Some(access) = self.ctx.access.get_mut(c.access) {
            access.disabled = c.disabled;
            describe(access);
        }
        self.ctx.tree.close();
        c.response
    }
}
