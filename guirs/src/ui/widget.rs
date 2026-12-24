//! Widget responses, the [`Widget`] trait and [`Element`], which places widgets.

use std::fmt::Display;
use std::ops::Range;

use guirs_render::Rect;

use super::{Kind, Ui};
use crate::id::Id;
use crate::input::Shortcut;
use crate::style::{Align, Edges, Inset, Length, Style};

documented! {
    "A widget's interaction result."; ""; "let save = ui.button(\"Save\").response();\nif save.hovered() {\n    ui.set_cursor(CursorIcon::Pointer);\n}\nif save.clicked() {\n    // Save.\n}";
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Response {
        pub(crate) id: Id,
        pub(crate) last_rect: Rect,
        pub(crate) hovered: bool,
        pub(crate) pressed: bool,
        pub(crate) clicked: bool,
        /// A mouse press began on the widget in this pass.
        pub(crate) press_started: bool,
        pub(crate) clicks: u32,
        pub(crate) secondary_clicked: bool,
        pub(crate) middle_clicked: bool,
        pub(crate) focused: bool,
        pub(crate) lost_focus: bool,
        pub(crate) released: bool,
        /// Strength of the focus ring, 0 to 1: it fades in while focus is visible.
        pub(crate) ring: f32,
        pub(crate) changed: bool,
        pub(crate) submitted: bool,
        pub(crate) pasted: bool,
        /// The close button of an alert or a badge was pressed.
        pub(crate) closed: bool,
    }
}

impl Response {
    documented! {
        "The widget's id."; "let a = ui.button(\"A\").response();\nlet b = ui.button(\"B\").response();\nassert_ne!(a.id(), b.id());";
        pub fn id(&self) -> Id {
            self.id
        }
    }

    documented! {
        "The widget's rectangle from last frame's layout, empty in the first frame."; ""; "let help = ui.button(\"Help\").response();\nui.overlay(Place::Below(help.rect())).children(|ui| {\n    ui.text(\"Shown below the button\");\n});";
        pub fn rect(&self) -> Rect {
            self.last_rect
        }
    }

    documented! {
        "The widget, or a part of it, as the input of a combobox, has keyboard focus."; "# let mut name = String::new();"; "let input = ui.text_input(&mut name).response();\nif input.focused() {\n    ui.text(\"Press Enter to save\").muted();\n}";
        pub fn focused(&self) -> bool {
            self.focused
        }
    }

    documented! {
        "How strongly a [focusable canvas](crate::Canvas::focusable) shows its focus ring, from 0\nto 1: above 0 only while it has focus from the keyboard, fading in. Built-in widgets draw\ntheir own ring and report 0. For a ring inside the drawing, or with\n[`Style::focus_ring`](crate::Style::focus_ring) on a box around it."; "let dial = ui.canvas(40, 40).focusable().paint(|_| {});\nassert!((0.0..=1.0).contains(&dial.focus_ring()));";
        pub fn focus_ring(&self) -> f32 {
            self.ring
        }
    }

    documented! {
        "The mouse pointer is over the widget. A touch does not hover; see\n[`pressed`](Response::pressed)."; ""; "if ui.button(\"Open\").hovered() {\n    ui.set_cursor(CursorIcon::Pointer);\n}";
        pub fn hovered(&self) -> bool {
            self.hovered
        }
    }

    documented! {
        "The keyboard has left the widget this frame, by Tab, a press elsewhere or the app: the\nmoment to check or keep what was typed. Moving between the parts of a built-in widget,\ninto its own popup, as the calendar of a date picker, or into its edit menu does not\ncount."; "# let mut name = String::new();"; "let field = ui.text_input(&mut name).response();\nif field.submitted() || field.lost_focus() {\n    // Rename the file.\n}";
        pub fn lost_focus(&self) -> bool {
            self.lost_focus
        }
    }

    documented! {
        "A press on the widget has ended this frame, wherever the pointer was by then, or was\ncancelled: the end of a drag, as of a [slider](crate::Ui::slider), whose\n[`changed`](Self::changed) is true all the way."; "# let mut quality = 80.0;"; "let slider = ui.slider(&mut quality, 0.0..=100.0).response();\n// Dragged, once let go; changed with the keyboard, at once.\nif slider.released() || (slider.changed() && !slider.pressed()) {\n    // Encode the image anew.\n}";
        pub fn released(&self) -> bool {
            self.released
        }
    }

    documented! {
        "The primary button is held after a press on the widget, or a finger rests on it without\nscrolling or tapped it a moment ago."; "let held = ui.button(\"Hold\").response().pressed();\nui.text(if held { \"Held\" } else { \"Released\" });";
        pub fn pressed(&self) -> bool {
            self.pressed
        }
    }

    documented! {
        "A click completed this frame.\n\nSpace or Enter on a focused button or menu item also counts."; "# let mut count = 0;"; "if ui.button(\"Add\").response().clicked() {\n    count += 1;\n}";
        pub fn clicked(&self) -> bool {
            self.clicked
        }
    }

    documented! {
        "How many clicks in a row this frame's click completes: 1 for a single click, 2 for a double\nclick, 3 for a triple click and so on, or 0 without a click.\n\nA run goes on while each press follows the last one soon and close by. Space or Enter on a\nfocused button or menu item, and a click from assistive technology, count as 1."; "let editor = ui.canvas(320, 120).paint(|_| {});\nmatch editor.clicks() {\n    1 => {}   // Place the caret.\n    2 => {}   // Select the word.\n    3.. => {} // Select the paragraph.\n    _ => {}\n}";
        pub fn clicks(&self) -> u32 {
            self.clicks
        }
    }

    /// Counts an activation as a single click, unless the pointer clicked: by keyboard, or by
    /// letting go on a menu row after the press that opened the menu.
    pub(crate) fn activate(&mut self) {
        self.clicked = true;
        self.clicks = self.clicks.max(1);
    }

    /// Takes in a click on a part of the widget, such as a table row.
    pub(crate) fn merge_clicks(&mut self, other: &Response) {
        self.clicked |= other.clicked;
        self.clicks = self.clicks.max(other.clicks);
    }

    documented! {
        "This frame's click is a double click."; "if ui.button(\"report.txt\").ghost().response().double_clicked() {\n    // Open the file.\n}";
        pub fn double_clicked(&self) -> bool {
            self.clicks() == 2
        }
    }

    documented! {
        "The secondary (right) button was pressed on the widget this frame."; "if ui.button(\"photo.png\").ghost().response().secondary_clicked() {\n    // Select the item before its context menu opens.\n}";
        pub fn secondary_clicked(&self) -> bool {
            self.secondary_clicked
        }
    }

    documented! {
        "A middle-button click completed on the widget this frame, such as one that closes a tab."; "if ui.button(\"main.rs\").ghost().response().middle_clicked() {\n    // Close the tab.\n}";
        pub fn middle_clicked(&self) -> bool {
            self.middle_clicked
        }
    }

    documented! {
        "The widget's value changed this frame."; "# let mut query = String::new();"; "if ui.text_input(&mut query).response().changed() {\n    // Search again.\n}";
        pub fn changed(&self) -> bool {
            self.changed
        }
    }

    documented! {
        "Enter was pressed in a single-line text input.\n\nA tree item also reports it on a double click or Enter."; "# let mut message = String::new();"; "if ui.text_input(&mut message).response().submitted() {\n    message.clear();\n}";
        pub fn submitted(&self) -> bool {
            self.submitted
        }
    }

    documented! {
        "The user pasted into the text input this frame, with the keyboard or the touch menu,\nwhether or not the clipboard held text. Read an image it held with\n[`Ui::clipboard_image`](crate::Ui::clipboard_image)."; "# let mut message = String::new();"; "let input = ui.textarea(&mut message).response();\nif input.pasted()\n    && let Some(image) = ui.clipboard_image()\n{\n    // Upload `image.png()`, then link it in the message.\n#   let _ = image;\n}";
        pub fn pasted(&self) -> bool {
            self.pasted
        }
    }

    documented! {
        "Whether the [close button](Element::closable) of an alert or a badge was pressed, which is\nnot a [click](Self::clicked) on it."; "# let mut open = true;"; "let alert = ui.alert(\"3 files were skipped.\").closable().response();\nif alert.clicked() {\n    // Show which ones.\n}\nopen = !alert.closed();";
        pub fn closed(&self) -> bool {
            self.closed
        }
    }

    documented! {
        "Marks the value as changed. For custom widgets."; "# let mut on = false;"; "let mut response = ui.canvas(20, 20).paint(|_| {});\nif response.clicked() {\n    on = !on;\n    response.mark_changed();\n}";
        pub fn mark_changed(&mut self) {
            self.changed = true;
        }
    }
}

/// A widget that [`Ui::add`] can place.
///
/// # Examples
///
/// ```
/// use guirs::{Response, Ui, Widget};
///
/// struct Tag(&'static str);
///
/// impl Widget for Tag {
///     fn show(self, ui: &mut Ui<'_>) -> Response {
///         ui.button(self.0).outline().small().response()
///     }
/// }
///
/// # guirs::doctest::show(|ui| {
/// ui.add(Tag("Draft")).tooltip("Not published yet");
/// # });
/// ```
pub trait Widget {
    /// Declares the widget and returns its response.
    fn show(self, ui: &mut Ui<'_>) -> Response;
}

documented! {
    "A widget being declared, returned by the widget methods of [`Ui`].\n\nChain settings; reading a result such as [`clicked`](Element::clicked), or ending the statement,\nplaces it."; "# let mut name = String::new();"; "ui.text(\"Placed when the statement ends\").muted();\nif ui.button(\"Save\").primary().disabled(name.is_empty()).clicked() {\n    // Save.\n}\nui.button(\"Refresh\").icon(IconName::Refresh).icon_only().tooltip(\"Refresh\");";
    pub struct Element<'u, 'a, W: Widget> {
        pub(crate) ui: &'u mut Ui<'a>,
        widget: Option<W>,
        disabled: bool,
        /// Tab passes over it.
        skip_tab: bool,
        /// The window's maximize button.
        maximize: bool,
        /// A range of `strings`.
        pub(super) tooltip: Option<Range<u32>>,
        /// The shortcut shown after the tooltip.
        pub(super) tooltip_key: Option<Shortcut>,
        /// The accessible name, a range of `strings`.
        label: Option<Range<u32>>,
        aria_description: Option<Range<u32>>,
        /// What assistive technology is told the widget is and holds, where set.
        role: Option<accesskit::Role>,
        value: Option<Range<u32>>,
        range: Option<(f64, f64, f64, Option<f64>)>,
        /// Declared under its own id, so ids and `Ui::local` keys inside differ between instances.
        scoped: bool,
        /// Cross-axis alignment, and horizontal alignment in a stack.
        align_self: Option<Align>,
        justify_self: Option<Align>,
        /// Layout priority, grid column span and offset.
        layout_priority: Option<f32>,
        col_span: Option<u32>,
        offset: Option<(f32, f32)>,
        margin: Edges,
        absolute: bool,
        inset: Inset,
    }
}

/// Forwards margin and absolute position methods to [`Style`], kept for the widget's box.
macro_rules! placed {
    ($($name:ident($($arg:ident: $ty:ty),*) => $example:literal;)*) => {
        $(
            #[doc = concat!("Same as [`Style::", stringify!($name), "`], for this widget.")]
            ///
            /// # Examples
            ///
            /// ```
            #[doc = concat!("# guirs::doctest::show(move |ui| {\nui.row().size(120, 40).children(|ui| {\n    ui.badge(3)", $example, ";\n});\n# });")]
            /// ```
            pub fn $name(mut self, $($arg: $ty),*) -> Self {
                let style = Style {
                    margin: self.margin,
                    absolute: self.absolute,
                    inset: self.inset,
                    ..Style::default()
                }
                .$name($($arg),*);
                (self.margin, self.absolute, self.inset) = (style.margin, style.absolute, style.inset);
                self
            }
        )*
    };
}

impl<'u, 'a, W: Widget> Element<'u, 'a, W> {
    pub(crate) fn new(ui: &'u mut Ui<'a>, widget: W) -> Element<'u, 'a, W> {
        Element {
            ui,
            widget: Some(widget),
            disabled: false,
            skip_tab: false,
            maximize: false,
            tooltip: None,
            tooltip_key: None,
            label: None,
            aria_description: None,
            role: None,
            value: None,
            range: None,
            scoped: false,
            align_self: None,
            justify_self: None,
            layout_priority: None,
            col_span: None,
            offset: None,
            margin: Edges::default(),
            absolute: false,
            inset: Inset::default(),
        }
    }

    pub(crate) fn scoped(ui: &'u mut Ui<'a>, widget: W) -> Element<'u, 'a, W> {
        let mut element = Element::new(ui, widget);
        element.scoped = true;
        element
    }

    pub(crate) fn spec(&mut self) -> &mut W {
        self.widget.as_mut().expect("an element is placed once")
    }

    /// Changes the widget being declared. This is how a widget defined outside GUIRS gets settings
    /// that chain like the built-in ones, through a trait on its element.
    ///
    /// # Examples
    ///
    /// ```
    /// use guirs::{Element, Response, Ui, Widget};
    ///
    /// struct Stars {
    ///     count: u32,
    /// }
    ///
    /// impl Widget for Stars {
    ///     fn show(self, ui: &mut Ui<'_>) -> Response {
    ///         ui.text("★".repeat(self.count as usize)).response()
    ///     }
    /// }
    ///
    /// trait StarsExt {
    ///     fn count(self, count: u32) -> Self;
    /// }
    ///
    /// impl StarsExt for Element<'_, '_, Stars> {
    ///     fn count(self, count: u32) -> Self {
    ///         self.with(|stars| stars.count = count)
    ///     }
    /// }
    ///
    /// # guirs::doctest::show(|ui| {
    /// ui.add(Stars { count: 3 }).count(5);
    /// # });
    /// ```
    pub fn with(mut self, f: impl FnOnce(&mut W)) -> Self {
        f(self.spec());
        self
    }

    mut_method! {
        (mut self); doc "Disables the widget when `disabled` is true.\n\nIt is dimmed, ignores activation, and Tab skips it unless a button explicitly\n[stays focusable while disabled](Element::focusable_when_disabled)."; setup "# let name = String::new();"; ex "ui.button(\"Submit\").primary().disabled(name.is_empty());";
        disabled(disabled: bool) {
            self.disabled |= disabled;
            self
        }
    }

    mut_method! {
        (mut self); doc "Sets whether Tab stops at the widget (`true` by default). One it passes over still takes\nfocus when pressed or [focused by the app](Ui::focus), and Tab goes on from it to its\nneighbors. For the window buttons of a title bar of the app's own, which keyboard users\nreach through the window's shortcuts instead."; setup ""; ex "let close = ui.button(\"Close\").icon(IconName::Close).icon_only().tooltip(\"Close\");\nif close.tab_stop(false).clicked() {\n    ui.request_close();\n}";
        tab_stop(tab_stop: bool) {
            self.skip_tab = !tab_stop;
            self
        }
    }

    mut_method! {
        (mut self); doc "Marks the widget as the window's maximize button, in a title bar of the app's own: on\nWindows 11, the pointer resting on it opens Snap Layouts, as on the system's button. It\nstill takes its clicks, so maximize or restore the window when it is clicked. Ignored\nelsewhere."; setup ""; ex "let maximized = ui.window_maximized();\nlet maximize = ui.button(\"Maximize\").icon(IconName::WindowMaximize).icon_only();\nif maximize.tooltip(\"Maximize\").maximize_button().clicked() {\n    ui.set_window_maximized(!maximized);\n}";
        maximize_button() {
            self.maximize = true;
            self
        }
    }

    mut_method! {
        (mut self); doc "Shows `text` in a tooltip when the pointer rests on the widget, or while it has the\nkeyboard focus. Escape closes it, before an open dialog, and so does activating the widget,\nuntil both the pointer and the focus have left it. For another side, alignment or delay,\nuse [`Ui::tooltip_with`]."; setup ""; ex "ui.button(\"Undo\").icon(IconName::Undo).tooltip(\"Revert the last rename\");";
        tooltip(text: impl Display) {
            self.tooltip = Some(self.ui.push_text(text));
            self.tooltip_key = None;
            self
        }
    }

    mut_method! {
        (mut self); doc "Names the widget for assistive technology without drawing anything.\n\nFor a control whose label is separate. A control in [`Ui::field`] is already named."; setup "# let mut volume = 40.0;"; ex "ui.row().gap(8).children(|ui| {\n    ui.text(\"Volume\");\n    ui.slider(&mut volume, 0.0..=100.0).aria_label(\"Volume\");\n});";
        aria_label(text: impl Display) {
            self.label = Some(self.ui.push_text(text));
            self
        }
    }

    mut_method! {
        (mut self); doc "Tells assistive technology more about the widget than its name does, such as what a\nsetting changes, without drawing anything. It takes the place of the tooltip there, and\nthe error of a [field](Ui::field) takes its place."; setup "# let mut sync = true;"; ex "ui.switch(&mut sync, \"Sync\").aria_description(\"Keeps this folder up to date\");";
        aria_description(text: impl Display) {
            self.aria_description = Some(self.ui.push_text(text));
            self
        }
    }

    mut_method! {
        (mut self); doc "What assistive technology is told the widget is, for a widget drawn on a\n[canvas](Ui::canvas) or built from others. A canvas given a role, a name or a value is\ndescribed as an image unless given another role."; setup ""; ex "# struct Gauge;\n# impl guirs::Widget for Gauge {\n#     fn show(self, ui: &mut guirs::Ui<'_>) -> guirs::Response { ui.canvas(80, 16).paint(|_| {}) }\n# }\nuse guirs::accesskit::Role;\nui.add(Gauge).aria_role(Role::Meter).aria_label(\"Disk\").aria_range(0.4, 0.0, 1.0);";
        aria_role(role: accesskit::Role) {
            self.role = Some(role);
            self
        }
    }

    mut_method! {
        (mut self); doc "The value assistive technology reads, as text: \"3 of 5 stars\", \"Monday 4 March\"."; setup "# let stars = 3;"; ex "# struct Rating;\n# impl guirs::Widget for Rating {\n#     fn show(self, ui: &mut guirs::Ui<'_>) -> guirs::Response { ui.canvas(100, 20).paint(|_| {}) }\n# }\nuse guirs::accesskit::Role;\nui.add(Rating).aria_role(Role::Slider).aria_value(format_args!(\"{stars} of 5 stars\"));";
        aria_value(text: impl Display) {
            self.value = Some(self.ui.push_text(text));
            self
        }
    }

    mut_method! {
        (mut self); doc "A numeric value between `min` and `max`, for sliders, meters and progress. Assistive\ntechnology steps it with the arrow keys, so handle those while focused."; setup ""; ex "# struct Rating;\n# impl guirs::Widget for Rating {\n#     fn show(self, ui: &mut guirs::Ui<'_>) -> guirs::Response { ui.canvas(100, 20).paint(|_| {}) }\n# }\nuse guirs::accesskit::Role;\nui.add(Rating).aria_role(Role::Slider).aria_label(\"Quality\").aria_range(3.0, 0.0, 5.0);";
        aria_range(value: f64, min: f64, max: f64) {
            self.range = Some((value, min, max, None));
            self
        }
    }

    mut_method! {
        (mut self); doc "Aligns to the cross-axis start (top in a [stack](Ui::stack)), overriding the container."; ex "ui.row().h(80).gap(8).children(|ui| {\n    ui.text(\"Centered like the others\");\n    ui.button(\"Top\").self_start();\n});";
        self_start() {
            self.align_self = Some(Align::Start);
            self
        }
    }

    mut_method! {
        (mut self); doc "Centers this widget on the cross axis (vertically in a stack)."; ex "ui.column().w(240).children(|ui| {\n    ui.text(\"Left like the others\");\n    ui.button(\"Centered\").self_center();\n});";
        self_center() {
            self.align_self = Some(Align::Center);
            self
        }
    }

    mut_method! {
        (mut self); doc "Aligns this widget to the end of the cross axis (the bottom in a stack)."; ex "ui.column().w(240).gap(8).children(|ui| {\n    ui.text(\"A form\");\n    ui.button(\"Save\").primary().self_end();\n});";
        self_end() {
            self.align_self = Some(Align::End);
            self
        }
    }

    mut_method! {
        (mut self); doc "Stretches this widget on the cross axis if it has no fixed size there."; ex "ui.column().w(240).gap(8).children(|ui| {\n    ui.button(\"As wide as its text\");\n    ui.button(\"As wide as the column\").self_stretch();\n});";
        self_stretch() {
            self.align_self = Some(Align::Stretch);
            self
        }
    }

    mut_method! {
        (mut self); doc "Sets the priority for keeping width when a row is too narrow.\n\nText that can wrap or shorten narrows lowest first; the default is 0."; ex "ui.row().w(200).gap(8).children(|ui| {\n    // The path is shortened before the name is.\n    ui.text(\"report-final.pdf\").truncate().layout_priority(1.0);\n    ui.text(\"/Users/ada/Documents/work\").truncate().muted();\n});";
        layout_priority(priority: f32) {
            self.layout_priority = Some(priority);
            self
        }
    }

    mut_method! {
        (mut self); doc "Spans `columns` columns of the [grid](Ui::grid_cols)."; setup "# let mut note = String::new();"; ex "ui.grid_cols(2).gap(8).children(|ui| {\n    ui.button(\"Cancel\");\n    ui.button(\"Save\").primary();\n    ui.text_input(&mut note).col_span(2);\n});";
        col_span(columns: u32) {
            self.col_span = Some(columns.max(1));
            self
        }
    }

    mut_method! {
        (mut self); doc "Draws this widget `x` right and `y` down of its layout position, moving nothing else."; ex "ui.stack().children(|ui| {\n    ui.row().size(40, 40).rounded(20).bg_muted().children(|_| {});\n    // Half outside the corner.\n    ui.badge(3).justify_self_end().offset(6, -6);\n});";
        offset(x: impl Length, y: impl Length) {
            self.offset = Some((x.px(), y.px()));
            self
        }
    }

    placed! {
        m(margin: impl Length) => ".m(8)";
        mx(margin: impl Length) => ".mx(8)";
        my(margin: impl Length) => ".my(8)";
        mt(margin: impl Length) => ".mt(8)";
        mr(margin: impl Length) => ".mr(8)";
        mb(margin: impl Length) => ".mb(8)";
        ml(margin: impl Length) => ".ml(8)";
        absolute() => ".absolute().top(0).right(0)";
        top(distance: impl Length) => ".absolute().top(-4)";
        right(distance: impl Length) => ".absolute().right(-4)";
        bottom(distance: impl Length) => ".absolute().bottom(0)";
        left(distance: impl Length) => ".absolute().left(0)";
        inset(distance: impl Length) => ".absolute().inset(4)";
        inset_x(distance: impl Length) => ".absolute().inset_x(0).bottom(0)";
        inset_y(distance: impl Length) => ".absolute().inset_y(0).left(0)";
    }

    mut_method! {
        (mut self); doc "In a [stack](Ui::stack), aligns to the left."; ex "ui.stack().size(200, 80).center().children(|ui| {\n    ui.text(\"Centered\");\n    ui.badge(\"Left\").justify_self_start();\n});";
        justify_self_start() {
            self.justify_self = Some(Align::Start);
            self
        }
    }

    mut_method! {
        (mut self); doc "In a [stack](Ui::stack), centers horizontally."; ex "ui.stack().size(200, 80).children(|ui| {\n    ui.badge(\"Top center\").justify_self_center();\n});";
        justify_self_center() {
            self.justify_self = Some(Align::Center);
            self
        }
    }

    mut_method! {
        (mut self); doc "In a [stack](Ui::stack), aligns to the right."; ex "ui.stack().children(|ui| {\n    ui.row().size(40, 40).rounded(20).bg_muted().children(|_| {});\n    ui.badge(3).justify_self_end();\n});";
        justify_self_end() {
            self.justify_self = Some(Align::End);
            self
        }
    }

    self_method! { (self); doc "Applies `f` when `condition` is true."; setup "# let blocked = 2;"; ex "let danger = ui.theme().danger;\nui.text(format_args!(\"{blocked} problems\")).when(blocked > 0, |t| t.text_color(danger));";
        when(condition: bool, f: impl FnOnce(Self) -> Self) {
            if condition { f(self) } else { self }
        }
    }

    documented! {
        "Applies `f` to the value when there is one."; "# let width: Option<f32> = Some(120.0);"; "ui.button(\"OK\").when_some(width, |b, w| b.w(w));";
        pub fn when_some<T>(self, value: Option<T>, f: impl FnOnce(Self, T) -> Self) -> Self {
            match value {
                Some(v) => f(self, v),
                None => self,
            }
        }
    }

    documented! {
        "Places the widget and returns its full interaction result."; "let more = ui.button(\"More\").response();\nui.popover(&more).children(|ui| {\n    ui.text(\"Shown after clicking More\");\n});";
        pub fn response(mut self) -> Response {
            self.place()
        }
    }

    documented! {
        "Places the widget and returns whether it was clicked this frame.\n\nSpace or Enter on buttons and menu items also counts."; "# let mut count = 0;"; "if ui.button(\"Add one\").clicked() {\n    count += 1;\n}";
        pub fn clicked(self) -> bool {
            self.response().clicked
        }
    }

    documented! {
        "Places the widget and returns how many clicks in a row this frame's click completes, or 0;\nsee [`Response::clicks`]."; "if ui.button(\"Chapter 3\").ghost().clicks() == 3 {\n    // Select the whole chapter.\n}";
        pub fn clicks(self) -> u32 {
            self.response().clicks()
        }
    }

    documented! {
        "Places the widget and returns whether it was double-clicked this frame."; "if ui.button(\"notes.txt\").ghost().double_clicked() {\n    // Open the file.\n}";
        pub fn double_clicked(self) -> bool {
            self.response().double_clicked()
        }
    }

    documented! {
        "Places the widget and returns whether it got a secondary (right) button press this frame."; "if ui.button(\"photo.png\").ghost().secondary_clicked() {\n    // Select it.\n}";
        pub fn secondary_clicked(self) -> bool {
            self.response().secondary_clicked
        }
    }

    documented! {
        "Places the widget and returns whether a middle-button click completed on it this frame."; "if ui.button(\"main.rs\").ghost().middle_clicked() {\n    // Close the tab.\n}";
        pub fn middle_clicked(self) -> bool {
            self.response().middle_clicked
        }
    }

    documented! {
        "Places the widget and returns whether the mouse pointer is over it. A touch does not hover."; ""; "if ui.button(\"Open\").hovered() {\n    ui.set_cursor(CursorIcon::Pointer);\n}";
        pub fn hovered(self) -> bool {
            self.response().hovered
        }
    }

    documented! {
        "Places the widget and returns [`Response::lost_focus`]."; "# let mut port = String::new();"; "if ui.text_input(&mut port).lost_focus() {\n    // Check the port.\n}";
        pub fn lost_focus(self) -> bool {
            self.response().lost_focus
        }
    }

    documented! {
        "Places the widget and returns [`Response::released`]."; "# let mut volume = 0.5;"; "if ui.slider(&mut volume, 0.0..=1.0).released() {\n    // Play a sample.\n}";
        pub fn released(self) -> bool {
            self.response().released
        }
    }

    documented! {
        "Places the widget and returns whether its value changed this frame."; "# let mut dark = false;"; "if ui.switch(&mut dark, \"Dark mode\").changed() {\n    // Apply the setting.\n}";
        pub fn changed(self) -> bool {
            self.response().changed
        }
    }

    documented! {
        "Places the widget and returns [`Response::submitted`]."; "# let mut query = String::new();"; "if ui.text_input(&mut query).placeholder(\"Search\").submitted() {\n    // Search.\n}";
        pub fn submitted(self) -> bool {
            self.response().submitted
        }
    }

    fn place(&mut self) -> Response {
        let widget = self.widget.take().expect("an element is placed once");
        let outer = (
            self.ui.disabled,
            self.ui.disabled_by_parent,
            self.ui.tooltip_pending,
        );
        self.ui.disabled_by_parent = self.ui.disabled;
        self.ui.disabled |= self.disabled;
        self.ui.tooltip_pending |= self.tooltip.is_some();
        let described = self.ui.ctx.access.len();
        let first = self.ui.ctx.tree.nodes.len();
        let focusables = self.ui.ctx.focusables.len();
        let parts = self.ui.ctx.widgets.len();
        let around = std::mem::take(&mut self.ui.ctx.composite);
        let mut response = if self.scoped {
            let id = self.ui.next_id(Kind::Widget);
            self.ui.nested(id, |ui| widget.show(ui))
        } else {
            widget.show(self.ui)
        };
        (
            self.ui.disabled,
            self.ui.disabled_by_parent,
            self.ui.tooltip_pending,
        ) = outer;
        if std::mem::replace(&mut self.ui.ctx.composite, around) {
            let from = (parts, focusables);
            self.ui.take_from_parts(&mut response, from, self.disabled);
        }
        if self.skip_tab {
            let ctx = &mut *self.ui.ctx;
            let skipped = ctx.focusables[focusables..].iter().map(|&(id, _)| id);
            ctx.tab_skipped.extend(skipped);
        }
        if let Some(node) = self.ui.ctx.tree.nodes.get_mut(first) {
            if self.align_self.is_some() {
                node.style.align_self = self.align_self;
            }
            if self.justify_self.is_some() {
                node.style.justify_self = self.justify_self;
            }
            if let Some(priority) = self.layout_priority {
                node.style.layout_priority = priority;
            }
            if let Some(columns) = self.col_span {
                node.style.col_span = columns;
            }
            if let Some(offset) = self.offset {
                node.style.offset = offset;
            }
            if self.margin != Edges::default() {
                node.style.margin = self.margin;
            }
            if self.absolute {
                node.style.absolute = true;
            }
            if self.inset != Inset::default() {
                node.style.inset = self.inset;
            }
        }
        if self.maximize {
            self.ui.ctx.maximize_button = Some(response.id);
        }
        self.describe(response.id, described, first);
        let hit = |&(id, _): &(Id, u32)| id == response.id;
        if self.tooltip.is_some() && !self.ui.ctx.widgets[parts..].iter().any(hit) {
            let ctx = &mut *self.ui.ctx;
            ctx.widgets.insert(parts, (response.id, first as u32));
            ctx.decorations.push((response.id, first as u32));
        }
        if let Some(text) = self.tooltip.take() {
            self.ui.tooltip_range(&response, text, self.tooltip_key);
        }
        response
    }
}

impl<W: Widget> Element<'_, '_, W> {
    /// Applies the accessibility settings to the widget's description, from index `described`
    /// of this frame's. A widget without one, such as a canvas, gets one for its first node.
    fn describe(&mut self, id: Id, described: usize, first: usize) {
        let asked = self.label.is_some()
            || self.aria_description.is_some()
            || self.role.is_some()
            || self.value.is_some()
            || self.range.is_some();
        if !asked {
            return;
        }
        let ctx = &mut *self.ui.ctx;
        let found = ctx.access[described..].iter().rposition(|a| a.is_of(id));
        let at = match found {
            Some(at) => described + at,
            None if first < ctx.tree.nodes.len() => {
                let role = self.role.unwrap_or(accesskit::Role::Image);
                let mut access = crate::access::Access::new(id, first as u32, role);
                access.disabled = self.disabled || self.ui.disabled;
                ctx.access.push(access);
                ctx.access.len() - 1
            }
            None => return,
        };
        let access = &mut ctx.access[at];
        if let Some(role) = self.role {
            access.role = role;
        }
        if let Some(label) = self.label.take() {
            access.label = label;
        }
        if let Some(description) = self.aria_description.take() {
            access.description = description;
        }
        if let Some(value) = self.value.take() {
            access.value = value;
        }
        if let Some(range) = self.range {
            access.numeric = Some(range);
        }
    }
}

impl<W: Widget> Drop for Element<'_, '_, W> {
    fn drop(&mut self) {
        if self.widget.is_some() && !std::thread::panicking() {
            self.place();
        }
    }
}
