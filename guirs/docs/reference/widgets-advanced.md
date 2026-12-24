# Advanced and custom widgets

English

Reference for GUIRS's advanced widgets: canvases and custom drawing, drag and
drop, reorderable lists, resizable splits, scroll areas, popups and dialogs,
floating panels, feedback widgets, toasts and trees — and above all, how to
write a **custom widget** of your own. Basic input widgets are covered by
[widgets-basic.md](widgets-basic.md); text entry, by the text input widgets.

All signatures below are taken from the source in `guirs/src/ui/widget.rs`,
`canvas.rs`, `painter.rs`, `drag.rs`, `reorderable.rs`, `resizable.rs`,
`scroll.rs`, `popup.rs`, `popup_button.rs`, `floating_panel.rs`,
`feedback.rs`, `touch_select.rs`, `chrome.rs`, `text_menu.rs`, `toast.rs` and
`tree.rs`. Items re-exported from the crate root are used as `guirs::…`;
files marked *internal* hold machinery that is not part of the public API.

## Overview

Every widget — built-in or yours — is a value that implements the [`Widget`]
trait, wrapped in an [`Element`] while it is being declared. Chaining settings
on the element and then ending the statement places the widget and returns a
[`Response`]. A custom widget participates in this same protocol:

```rust
use guirs::{Response, Ui, Widget};

struct Tag(&'static str);

impl Widget for Tag {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        ui.button(self.0).outline().small().response()
    }
}

ui.add(Tag("Draft")).tooltip("Not published yet");
```

Types exported by this page:

| Type | From | Role |
| --- | --- | --- |
| `Widget`, `Element`, `Response` | `widget.rs` | The custom-widget protocol. |
| `Canvas`, `Painter`, `Ime`, `CustomArea` | `canvas.rs`, `painter.rs` | Immediate drawing. |
| `DropTarget` | `drag.rs` | Drag-and-drop targets. |
| `Reorderable` | `reorderable.rs` | Draggable, reorderable lists. |
| `Resizable`, `ResizableSecond` | `resizable.rs` | Split panes. |
| `ScrollMetrics`, `Scrollbar` | `scroll.rs` | Scroll state and bar visibility. |
| `Tooltip`, `Popover`, `HoverCard`, `DropdownMenu`, `ContextMenu`, `Dialog`, `Sheet`, `Drawer`, `AlertDialog` | `popup.rs` | Overlays. |
| `FloatingPanel` | `floating_panel.rs` | Movable, resizable panels. |
| `Badge`, `Alert`, `Spinner`, `Kbd`, `Empty`, `Tone` | `feedback.rs` | Feedback widgets. |
| `Toast`, `ToastPosition` | `toast.rs` | Queued notifications. |
| `Tree`, `TreeUi`, `TreeItem` | `tree.rs` | Tree views. |

## Custom widgets

`widget.rs` is the contract every widget obeys, whether built in or written
outside GUIRS.

### The `Widget` trait

```rust
pub trait Widget {
    /// Declares the widget and returns its response.
    fn show(self, ui: &mut Ui<'_>) -> Response;
}
```

A widget is a value, usually a small struct holding its state: `show` declares
it — typically by calling other widgets or a canvas — and returns the
`Response` to report. `Ui::add` places any `Widget`:

```rust
pub fn add<W: Widget>(&mut self, widget: W) -> Element<'_, 'a, W>;
```

The simplest custom widget composes built-ins, as `Tag` above does. One that
draws itself wraps a `canvas` (see [Canvas](#canvas)); one with a part for
assistive technology or a claim on the keyboard uses the chrome steps in
[Chrome](#chrome).

### `Element`: the declaration

`Element<'u, 'a, W: Widget>` is what a `Ui` method returns while the widget is
being declared. Chain settings; ending the statement places the widget. If the
statement drops the element without reading a result, `Drop` places it, so an
unfinished chain never loses the widget.

Methods available on every `Element`, independent of the widget:

| Method | Signature | Effect |
| --- | --- | --- |
| `disabled` | `fn(self, disabled: bool) -> Self` | Disables the widget: dimmed, ignores activation, skipped by Tab. |
| `tab_stop` | `fn(self, tab_stop: bool) -> Self` | Sets whether Tab stops at the widget (`true` by default); a skipped widget still takes focus when pressed or focused by the app. |
| `maximize_button` | `fn(self) -> Self` | Marks it as the window's maximize button for Snap Layouts on Windows 11. |
| `tooltip` | `fn(self, text: impl Display) -> Self` | Shows a tooltip while the pointer rests on it or it has keyboard focus. |
| `aria_label` | `fn(self, text: impl Display) -> Self` | Names the widget for assistive technology without drawing anything. |
| `aria_description` | `fn(self, text: impl Display) -> Self` | Extra description, read after the name; takes the place of the tooltip there. |
| `aria_role` | `fn(self, role: accesskit::Role) -> Self` | What assistive technology is told the widget is; a canvas or custom widget without one is described as an image. |
| `aria_value` | `fn(self, text: impl Display) -> Self` | The value assistive technology reads, as text. |
| `aria_range` | `fn(self, value: f64, min: f64, max: f64) -> Self` | A numeric value between `min` and `max`, steppable with the arrow keys. |
| `self_start` / `self_center` / `self_end` / `self_stretch` | `fn(self) -> Self` | Cross-axis alignment, overriding the container. |
| `layout_priority` | `fn(self, priority: f32) -> Self` | Priority for keeping width when a row is too narrow; default 0. |
| `col_span` | `fn(self, columns: u32) -> Self` | Spans columns of a grid. |
| `offset` | `fn(self, x: impl Length, y: impl Length) -> Self` | Draws the widget `x` right and `y` down of its layout position. |
| `m`, `mx`, `my`, `mt`, `mr`, `mb`, `ml` | `fn(self, margin: impl Length) -> Self` | Margins, as on `Style`. |
| `absolute`, `top`, `right`, `bottom`, `left`, `inset`, `inset_x`, `inset_y` | see `Style` | Places the widget absolutely inside its container. |
| `justify_self_start` / `justify_self_center` / `justify_self_end` | `fn(self) -> Self` | Horizontal alignment in a stack. |
| `when` | `fn(self, condition: bool, f: impl FnOnce(Self) -> Self) -> Self` | Applies `f` when `condition` is true. |
| `when_some` | `fn(self, value: Option<T>, f: impl FnOnce(Self, T) -> Self) -> Self` | Applies `f` to the value when there is one. |

Result methods place the widget and return the answer:

| Method | Signature | Returns |
| --- | --- | --- |
| `response` | `fn(self) -> Response` | The full interaction result. |
| `clicked` | `fn(self) -> bool` | A click completed this frame. |
| `clicks` | `fn(self) -> u32` | How many clicks in a row: 1, 2, 3…, or 0. |
| `double_clicked` | `fn(self) -> bool` | `clicks() == 2`. |
| `secondary_clicked` | `fn(self) -> bool` | A right-button press this frame. |
| `middle_clicked` | `fn(self) -> bool` | A middle-button click completed. |
| `hovered` | `fn(self) -> bool` | The pointer is over it; a touch does not hover. |
| `lost_focus` | `fn(self) -> bool` | The keyboard left it this frame. |
| `released` | `fn(self) -> bool` | A press on it ended, wherever the pointer was. |
| `changed` | `fn(self) -> bool` | Its value changed this frame. |
| `submitted` | `fn(self) -> bool` | Enter was pressed in a single-line input. |

### `Response`

`Response` is a widget's interaction result, returned by `Element::response`
and by `Widget::show`. Key methods:

| Method | Signature | Meaning |
| --- | --- | --- |
| `id` | `fn(&self) -> Id` | The widget's id. |
| `rect` | `fn(&self) -> Rect` | The rectangle from last frame's layout, empty in the first frame. |
| `focused` / `lost_focus` | `fn(&self) -> bool` | Keyboard focus state. |
| `focus_ring` | `fn(&self) -> f32` | Strength of a focusable canvas's ring, 0 to 1; built-in widgets report 0. |
| `hovered` / `pressed` / `released` | `fn(&self) -> bool` | Pointer state. |
| `clicked` / `clicks` / `double_clicked` | see above | Click results. |
| `secondary_clicked` / `middle_clicked` | `fn(&self) -> bool` | Other buttons. |
| `changed` | `fn(&self) -> bool` | The value changed this frame. |
| `submitted` / `pasted` | `fn(&self) -> bool` | Text-input results. |
| `closed` | `fn(&self) -> bool` | A close button of an alert, badge or floating panel was pressed. |
| `mark_changed` | `fn(&mut self)` | Marks the value as changed; for custom widgets. |

```rust
let mut on = false;
let mut response = ui.canvas(20, 20).paint(|_| {});
if response.clicked() {
    on = !on;
    response.mark_changed();
}
```

### Chaining settings onto an outside widget

`Element::with` changes the widget being declared, which is how a widget
defined outside GUIRS gets settings that chain like the built-in ones —
through a trait on its own element:

```rust
use guirs::{Element, Response, Ui, Widget};

struct Stars { count: u32 }

impl Widget for Stars {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        ui.text("★".repeat(self.count as usize)).response()
    }
}

trait StarsExt { fn count(self, count: u32) -> Self; }

impl StarsExt for Element<'_, '_, Stars> {
    fn count(self, count: u32) -> Self {
        self.with(|stars| stars.count = count)
    }
}

ui.add(Stars { count: 3 }).count(5);
```

### Chrome: the machinery behind every control

*Internal — `chrome.rs`.*

A control is more than its pixels: before it draws, it needs an identity, a
`Response`, a claim on the keyboard, a node in the tree, a place in the
pointer and Tab orders, and a description for assistive technology. `Ui::chrome`
does all of these in one call and returns a `Chrome`, the widget's handle for
the rest of its life:

```rust
// pub(super): not part of the public API, shown as the pattern to follow.
fn chrome(&mut self, kind: Kind, role: Role, style: Style) -> Chrome;
fn chrome_with(&mut self, spec: Spec, kind: Kind, role: Role, style: Style) -> Chrome;
```

The `Chrome` value carries `id`, `node`, `response`, `ring`, `focused`,
`activated` and `disabled`, and is finished and animated through `Ui` methods:

| Method | Signature | Effect |
| --- | --- | --- |
| `Ui::restyle` | `fn(&mut self, c: &Chrome, style: Style)` | Restyles the node once animations are known. |
| `Ui::anim` | `fn(&mut self, c: &mut Chrome, target: f32) -> f32` | Animates the next free slot towards `target`. |
| `Ui::anim_slower` | `fn(&mut self, c: &mut Chrome, target: f32, factor: f32) -> f32` | As `anim`, over a longer time. |
| `Ui::fade` | `fn(&mut self, c: &mut Chrome, on: bool) -> f32` | Fades a slot in or out: hover, press, focus ring. |
| `Ui::end` | `fn(&mut self, c: Chrome, describe: impl FnOnce(&mut Access)) -> Response` | Fills the accessibility entry, closes the node and returns the response. |

`Spec` tunes the setup: `Spec::idle()` for a widget that owns no keys,
`.focus(Focus::Take | Read | None)`, `.register(Register::Control | Item { stop } | Passive | Decoration | None)`,
`.focusable(bool)` and `.keys(KeySet)`. The module's own comment sketches the
pattern — take focus, flip the state, animate, draw the leaf, `end` with a
closure describing the control.

## Canvas

Declared with `Ui::canvas`. A fixed-size area drawn immediately with a
[`Painter`](#painter); the recorded commands are drawn at the canvas's position
after layout, and the canvas is not redrawn while the commands match the
previous frame's.

```rust
pub fn canvas(
    &mut self,
    width: impl Into<Sizing>,
    height: impl Into<Sizing>,
) -> Canvas<'_, 'a>;
```

A plain length is fixed; `Sizing::FILL` takes the remaining space.

Builder methods on `Canvas<'_, '_>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `focusable` | `fn(self) -> Self` | Takes keyboard focus: a Tab stop, shows the theme's focus ring. |
| `keys` | `fn(self, keys: &[Key]) -> Self` | Keys handled while focused, read with `Ui::key_pressed_on`; implies `focusable`. |
| `ime` | `fn(self) -> Self` | Takes text while focused: typed, pasted and composed, read with `Ui::ime_on` or `Painter::ime`; also takes the editing keys. |
| `aria_role` | `fn(self, role: accesskit::Role) -> Self` | What assistive technology is told it is; without one, a named or valued canvas is an image. |
| `aria_label` | `fn(self, text: impl Display) -> Self` | The name assistive technology reads. |
| `aria_description` | `fn(self, text: impl Display) -> Self` | Extra description, without drawing anything. |
| `aria_value` | `fn(self, text: impl Display) -> Self` | The value, as text: "3 of 5 stars". |
| `aria_range` | `fn(self, value: f64, min: f64, max: f64) -> Self` | A numeric value between `min` and `max`. |
| `rounded` | `fn(self, radius: impl Length) -> Self` | The corner radius of the box, which its focus ring follows. |
| `pointer_events_none` | `fn(self) -> Self` | Lets presses and hover pass through to what is under the canvas. |
| `paint` | `fn(self, draw: impl FnOnce(&mut Painter<'_>)) -> Response` | Places the canvas; `draw` runs immediately and records the commands. |

```rust
let dot = ui.canvas(12, 12).paint(|p| {
    let color = if p.response().hovered() {
        p.theme().accent
    } else {
        p.theme().border_strong
    };
    p.rounded(Rect::new(0.0, 0.0, 12.0, 12.0), 6.0, color);
});
if dot.clicked() {
    // Toggle something.
}
```

### Custom areas

Declared with `Ui::custom_area`, an area drawn directly by `App::paint` with a
`guirs_render::Frame`, for content that needs the full drawing API or has a
lot of it:

```rust
pub fn custom_area(
    &mut self,
    tag: u32,
    width: impl Into<Sizing>,
    height: impl Into<Sizing>,
) -> Element<'_, 'a, CustomArea>;
```

`tag` is passed back to `App::paint` to tell the areas apart. Builder methods
on `Element<'_, '_, CustomArea>`: `opaque()` — painting fills the area, so the
background fill is skipped — `revision(u64)`, which redraws only when the
revision or the position changes, `focusable()`, `keys(&[Key])`, `ime()`,
`rounded(impl Length)` and `pointer_events_none()`.

### `Ime`

The text a canvas or custom area that takes text receives while it has focus,
returned by `Ui::ime_on` and `Painter::ime`:

| Method | Signature | Meaning |
| --- | --- | --- |
| `text` | `fn(&self) -> &str` | Text typed, pasted or committed this frame; insert it at the caret. |
| `pasted` | `fn(&self) -> bool` | A paste happened this frame; read an image with `Ui::clipboard_image`. |
| `preedit` | `fn(&self) -> &str` | Text the input method is composing, not committed yet. |
| `preedit_cursor` | `fn(&self) -> Option<Range<usize>>` | The input method's cursor in `preedit`, a byte range. |

## Painter

The painter of `Ui::canvas`. Commands are drawn after layout, in logical
pixels from the canvas's top left. Methods:

| Method | Signature | Draws |
| --- | --- | --- |
| `size` | `fn(&self) -> (f32, f32)` | — Returns the canvas size from last frame's layout, zero in the first frame; the canvas is redrawn when the size changes. |
| `response` | `fn(&self) -> Response` | — The canvas's response this frame, for hover-driven drawing. |
| `theme` | `fn(&self) -> &Theme` | — The current theme. |
| `rect` | `fn(&mut self, rect: Rect, color: Color)` | A filled rectangle. |
| `rounded` | `fn(&mut self, rect: Rect, radius: impl Into<Corners>, color: Color)` | A rounded rectangle, one radius or per corner. |
| `fill_gradient` | `fn(&mut self, rect: Rect, radius: impl Into<Corners>, shape: GradientShape, stops: &[ColorStop])` | A rounded rectangle filled with a gradient. |
| `line` | `fn(&mut self, from: (f32, f32), to: (f32, f32), width: f32, color: Color)` | A line with round ends. |
| `circle` | `fn(&mut self, center: (f32, f32), radius: f32, width: f32, color: Color)` | A circle outline. |
| `fill_path` | `fn(&mut self, path: &Path, rule: FillRule, color: Color)` | A filled path. |
| `fill_path_gradient` | `fn(&mut self, path: &Path, rule: FillRule, shape: GradientShape, stops: &[ColorStop], area: Rect)` | A filled path with a gradient laid over `area`. |
| `stroke_path` | `fn(&mut self, path: &Path, style: StrokeStyle<'_>, color: Color)` | A stroked path, with caps and dashes. |
| `icon` | `fn(&mut self, name: IconName, rect: Rect, color: Color)` | An icon in a square of side `rect.w`. |
| `text` | `fn(&mut self, font: Font, at: (f32, f32), text: impl Display, color: Color)` | One line of text, top left at `at`. |
| `measure` | `fn(&self, font: Font, text: &str) -> f32` | — The width of `text` in logical pixels. |
| `ime` | `fn(&self) -> Option<Ime<'p>>` | — The text received while the canvas takes text and has focus. |
| `ime_caret` | `fn(&mut self, rect: Rect)` | Tells the input method where the caret is, so its candidate window opens there. |
| `opaque` | `fn(&mut self)` | Declares the canvas filled opaquely, so the background fill is skipped. |

```rust
ui.canvas(160, 80).paint(|p| {
    let (w, h) = p.size();
    let (accent, text) = (p.theme().accent, p.theme().foreground);
    p.rounded(Rect::new(0.0, 0.0, w, h), 6.0, accent.alpha(0.15));
    p.line((8.0, h - 8.0), (w - 8.0, 8.0), 2.0, accent);
    p.circle((w / 2.0, h / 2.0), 10.0, 1.5, text);
    p.text(Font::ui(12.0), (8.0, 8.0), "Trend", text);
});
```

## Drag and drop

`drag.rs` moves a value from one widget to another in the same window, or out
of it to other programs. Both sides work from a `Response`:

```rust
pub fn drag_source<T: 'static>(
    &mut self,
    response: &Response,
    payload: impl FnOnce() -> T,
) -> bool;

pub fn drop_target<T: 'static>(&mut self, response: &Response) -> DropTarget<'_, T>;
```

`drag_source` returns whether its widget is being dragged. A drag starts when
the pointer moves a few pixels (4 for a mouse) while pressed, or from a long
press on a touch screen; the pressed widget is then not clicked. Escape
cancels. `payload` is called once, as the drag starts.

Methods on `DropTarget<'_, T>`:

| Method | Signature | Meaning |
| --- | --- | --- |
| `hovered` | `fn(&self) -> bool` | A drag carrying a `T` is over the target; highlight it. |
| `payload` | `fn(&self) -> Option<&T>` | The dragged value while it hovers. |
| `pointer_relative` | `fn(&self) -> Option<(f32, f32)>` | The pointer in the target, 0 to 1 across and down: drop before or after an item. |
| `drop` | `fn(&mut self) -> Option<T>` | Takes the value dropped this frame; once taken, targets declared later get `None`. |

Other `Ui` methods of the same file:

| Method | Signature | Meaning |
| --- | --- | --- |
| `drag_out` | `fn(&mut self, response: &Response, payload: impl FnOnce() -> DragOut) -> Option<DragEnd>` | Makes the widget a source of text or files for other programs (Windows and macOS only); returns how the drag ended, on the frame after it did. |
| `is_dragging` | `fn(&self) -> bool` | Whether a drag is in progress. |
| `drag_payload` | `fn<T: 'static>(&self) -> Option<&T>` | The value being dragged, if it is a `T`. |
| `drag_outside_window` | `fn(&self) -> bool` | The pointer of a drag is outside the window. |
| `take_dropped_outside` | `fn<T: 'static>(&mut self) -> Option<T>` | Takes a `T` dropped outside the window, such as a tab to detach. |
| `drag_preview` | `fn(&mut self, f: impl FnOnce(&mut Ui<'a>))` | Shows `f` in a panel beside the pointer while a drag is in progress. |

```rust
let tab = ui.button("main.rs").ghost().response();
let dragging = ui.drag_source(&tab, || DragTab(0));
if let Some(DragTab(from)) = ui.take_dropped_outside::<DragTab>() {
    // Open a detached window.
}
```

Files, and on Windows and macOS text, dragged **in** from other applications
arrive in `Ui::dropped_files` and `Ui::dropped_text`.

## Reorderable

Declared with `Ui::reorderable`: a list the user reorders by dragging an item
along it — its neighbors slide out of the way — or with Alt (Option on macOS)
and the arrow keys while an item has focus. Each item is told apart by `key`,
which must stay the same as it moves:

```rust
pub fn reorderable<'u, T, H: Hash, K: Fn(&T) -> H>(
    &'u mut self,
    items: &'u mut [T],
    key: K,
) -> Reorderable<'u, 'a, T, K>;
```

Builder methods on `Reorderable<'_, 'a, T, K>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `row` | `fn(self) -> Self` | Lays the items out in a row, as tabs are, instead of a column. |
| `gap` | `fn(self, gap: impl Length) -> Self` | The space between items. |
| `w_fill` | `fn(self) -> Self` | Takes the available width. |
| `show` | `fn(self, f: impl FnMut(&mut Ui<'_>, &mut T, &Response)) -> Option<(usize, usize)>` | Declares each item in order and returns the move made this frame: the item that was at the first index is now at the second. |

`f` receives the item's `Response`, which answers as one control for the whole
item, its own controls included: hovered, pressed, and clicked by pointer or,
while focused, by Space and Enter — so a tab is chosen by a click and moved by
a drag. A drag starts from any part of an item that is not one of its own
controls, a few pixels after the press, or from a long press on touch; near
the edge of a scroll area, the area scrolls. Escape puts the item back. Every
item is built, so the list suits tens of items, not thousands.

```rust
let moved = ui.reorderable(&mut tasks, |task| task.id).w_fill().show(|ui, task, _| {
    ui.card().children(|ui| {
        ui.text(task.title);
    });
});
if let Some((from, to)) = moved {
    // Save the new order; the task at `from` is now at `to`.
}
```

## Resizable

Declared with `Ui::resizable`: two panes with a draggable divider. `size` is
the first pane's width in logical pixels, written back while dragging; the
second pane takes the rest. The divider takes the focus; arrow keys move it by
16 logical pixels, and Home and End go to the limits.

```rust
pub fn resizable<'u>(&'u mut self, size: &'u mut f32) -> Resizable<'u, 'a>;
```

Builder methods on `Resizable<'_, 'a>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `vertical` | `fn(self) -> Self` | Stacks the panes, first on top; `size` is then a height. |
| `size_second` | `fn(self) -> Self` | Makes `size` the second pane's, the first taking the rest; `min` and `max` are then the second pane's too. |
| `min` | `fn(self, size: impl Length) -> Self` | The smallest size of the pane `size` is of; the other keeps at least the same. |
| `max` | `fn(self, size: impl Length) -> Self` | The largest size of that pane. |
| `min_rest` | `fn(self, size: impl Length) -> Self` | The smallest size of the pane that takes the rest, where it differs from `min`. |
| `first` | `fn(self, f: impl FnOnce(&mut Ui<'a>)) -> ResizableSecond<'u, 'a>` | Declares the first pane, a clipping column, followed by the divider. |

`ResizableSecond::second` declares the second pane and returns what `f`
returns:

```rust
pub fn second<R>(mut self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R;
```

```rust
ui.resizable(&mut sidebar)
    .min(120)
    .max(360)
    .first(|ui| {
        ui.text("Folders");
    })
    .second(|ui| {
        ui.text("Files");
    });
```

Splits nest, for layouts of more panes.

## Scroll

`scroll.rs` holds scroll areas and scrollbars, shared by `Ui::scroll`,
virtual lists, tables and popups. A scroll area itself is declared through the
container API (`Container::scroll`, `both_axes`, `scrollbar`) — this file
provides the state and the query API around it.

### `Scrollbar`

When a scroll area shows its scrollbar, set with `Container::scrollbar`:

| Variant | Meaning |
| --- | --- |
| `Hover` (default) | While the pointer is over the area, and while it scrolls. |
| `Scroll` | While the area scrolls, and while the pointer is at the bar's edge, where it can be grabbed. |
| `Auto` | Whenever the content overflows. |
| `Never` | Never; the area still scrolls by wheel, touch and keyboard. |

A bar shows only while the content overflows, widens under the pointer, and
fades a moment (600 ms) after what showed it stops.

### `ScrollMetrics`

How far an area is scrolled, how much shows and how long the content is, in
logical pixels:

```rust
pub struct ScrollMetrics {
    pub offset: f32,
    pub viewport: f32,
    pub extent: f32,
}

impl ScrollMetrics {
    pub fn max_offset(self) -> f32; // what of the content does not show, 0 if it all does
    pub fn progress(self) -> f32;   // 0 at the start to 1 at the end; 0 if it all shows
}
```

### Query and control methods on `Ui`

All take `area`, the `Response` of a scroll container
(`Container::children_with_response`), of `List::show`, of a table or of a
text input:

| Method | Signature | Meaning |
| --- | --- | --- |
| `is_scrolled_to_end` | `fn(&self, area: &Response) -> bool` | The area shows the end of its content, or all of it; an area not laid out yet is at its end. |
| `scroll_to_end` | `fn(&mut self, area: &Response)` | Scrolls to the end, including content added this frame. |
| `scroll_offset` | `fn(&self, area: &Response) -> f32` | How far it is scrolled from its start, along its axis. |
| `scroll_offset_x` | `fn(&self, area: &Response) -> f32` | How far a both-ways area, table or unwrapped input is scrolled from its left. |
| `scroll_metrics` | `fn(&self, area: &Response) -> Option<ScrollMetrics>` | Offset, viewport and extent, `None` before the first layout. |
| `scroll_metrics_x` | `fn(&self, area: &Response) -> Option<ScrollMetrics>` | The same across, for a both-ways area. |
| `scroll_viewport` | `fn(&mut self, area: &Response) -> Option<Rect>` | The clipped viewport in window logical pixels, `None` before the first layout. |
| `set_scroll_offset` | `fn(&mut self, area: &Response, offset: impl Length)` | Scrolls to `offset` from the start, as far as the content allows; takes effect this frame and stops a fling. |
| `set_scroll_offset_x` | `fn(&mut self, area: &Response, offset: impl Length)` | The same from the left, for a both-ways area or a table. |

```rust
let feed = ui.list(500).h(240).show(|ui, row| {
    ui.text(format_args!("Post {}", row + 1));
});
if ui.scroll_offset(&feed) > 0.0 && ui.button("Back to top").clicked() {
    ui.set_scroll_offset(&feed, 0);
}
```

## Popup

`popup.rs` holds the overlays: tooltips, popovers, hover cards, menus,
dialogs, sheets, drawers and alert dialogs. Each is declared after its
trigger's `Response`; the framework keeps the open state, by trigger widget
or, for dialogs, by application key. Panels fade out when closed: their
closure still runs while they fade, but nothing in them takes input.

### Tooltip

The tooltip of `Element::tooltip`. For another side, alignment or delay, use
`Ui::tooltip_with`:

```rust
pub fn tooltip_with(&mut self, target: &Response, text: impl Display) -> Tooltip<'_, 'a>;
```

Methods on `Tooltip<'_, 'a>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `side` | `fn(self, side: Side) -> Self` | The side to appear on, below by default; without room there, the opposite side. |
| `align` | `fn(self, align: Align) -> Self` | Where along that side: `Start`, `Center` or `End`. |
| `delay` | `fn(self, delay: Duration) -> Self` | How long the pointer rests before it shows, 100 ms by default. |
| `focus_trigger` | `fn(self, control: &Response) -> Self` | Uses a separate control's keyboard focus to show the tooltip at its original anchor. |
| `children` | `fn(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> Option<R>` | Rich content instead of the text; the text stays what assistive technology reads. Controls inside are disabled. |

A tooltip shows after 100 ms of rest, wraps at 320 logical pixels, and a
tooltip within 500 ms of the last one shows without the wait.

### Popover

A panel below `trigger`, toggled by clicking it; it holds any widgets, a form
among them.

```rust
pub fn popover(&mut self, trigger: &Response) -> Popover<'_, 'a>;
```

Methods on `Popover<'_, 'a>`: `side(Side)`, `align(Align)`, `w(impl Into<Sizing>)`,
`children_with_viewport(f: impl FnOnce(&mut Ui<'a>, Option<Rect>) -> R) -> Option<R>`
and `children(f: impl FnOnce(&mut Ui<'a>) -> R) -> Option<R>`. Escape, a press
outside, choosing a `menu_item` in it and `Ui::close_popover()` close it;
Escape returns focus to the trigger.

```rust
let filter = ui.button("Filter").response();
ui.popover(&filter).children(|ui| {
    ui.checkbox(&mut unread, "Unread only");
});
```

### HoverCard

A card that opens while the pointer rests on `trigger` — after 500 ms, longer
than a tooltip — for rich content such as a person's details. It stays open
while the pointer moves into the card, and closes 300 ms after the pointer
leaves both, or on Escape; focusing the trigger with the keyboard opens it
too. Same methods as `Popover`: `side`, `align`, `w`,
`children_with_viewport`, `children`.

```rust
pub fn hover_card(&mut self, trigger: &Response) -> HoverCard<'_, 'a>;
```

### DropdownMenu

A menu below `trigger`, toggled by **pressing** it: with the mouse button held
since the press, letting go on an item chooses it, and letting go away from the
menu closes it. A touch and the keyboard toggle it as a click does. Up and
down move between items; Enter chooses. For other content, such as a form, use
a popover.

```rust
pub fn dropdown_menu(&mut self, trigger: &Response) -> DropdownMenu<'_, 'a>;
```

Methods on `DropdownMenu<'_, 'a>`: `side(Side)`, `align(Align)` and
`children(f: impl FnOnce(&mut Ui<'a>) -> R) -> Option<R>`.

### ContextMenu

A menu opened at the pointer by a secondary (right) button press on `target`.
Given to a text input or selectable text, it replaces their edit menu.

```rust
pub fn context_menu(&mut self, target: &Response) -> ContextMenu<'_, 'a>;
```

`ContextMenu::children(f: impl FnOnce(&mut Ui<'a>) -> R) -> Option<R>`
declares the items while open. A choice, Escape or an outside press closes it.

### Dialog, Sheet, Drawer and AlertDialog

Dialogs are keyed by the application, not by a trigger. `Ui::open_dialog(key)`
opens, `Ui::close_dialog(key)` closes, `Ui::dialog_dismissed(key)` tells
whether the **user** closed it this frame (Escape, a scrim click, dragging a
drawer down, or an alert's cancel), and `Ui::is_dialog_open(key)` asks.
However a modal closes, focus goes back to the widget that had it when it
showed.

```rust
pub fn dialog(&mut self, key: impl Hash) -> Dialog<'_, 'a>;
pub fn sheet(&mut self, key: impl Hash) -> Sheet<'_, 'a>;
pub fn drawer(&mut self, key: impl Hash) -> Drawer<'_, 'a>;
pub fn alert_dialog(&mut self, key: impl Hash, title: impl Display) -> AlertDialog<'_, 'a>;
```

Builder methods:

| Type | Method | Signature | Effect |
| --- | --- | --- | --- |
| `Dialog` | `title` | `fn(self, title: impl Display) -> Self` | The title, which also names the dialog. |
| `Dialog` | `children` | `fn(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> Option<R>` | The content while open. |
| `Dialog` | `children_with_viewport` | `fn(self, f: impl FnOnce(&mut Ui<'a>, Option<Rect>) -> R) -> Option<R>` | The content with the dialog's scroll viewport. |
| `Sheet` | `title` / `description` | `fn(self, text: impl Display) -> Self` | Header text. |
| `Sheet` | `side` | `fn(self, side: Side) -> Self` | The edge it is on and slides in from; the right one by default. |
| `Sheet` | `size` | `fn(self, size: impl Length) -> Self` | How deep it reaches into the window: width on the sides (384 by default), height at top or bottom (320). |
| `Sheet` | `children` | `fn(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> Option<R>` | The content; `Ui::spacer` pushes buttons to the bottom. |
| `Drawer` | `title` / `description` | `fn(self, text: impl Display) -> Self` | Header text. |
| `Drawer` | `w` | `fn(self, width: impl Length) -> Self` | The content's width, 480 by default; the drawer itself is as wide as the window. |
| `Drawer` | `children` | `fn(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> Option<R>` | The content; dragging it down by its handle closes it. |
| `AlertDialog` | `description` | `fn(self, text: impl Display) -> Self` | The text below the title. |
| `AlertDialog` | `cancel` | `fn(self, text: impl Display) -> Self` | The cancel button's text; the locale's "Cancel" by default. |
| `AlertDialog` | `confirm` | `fn(self, text: impl Display) -> Self` | The confirm button's text; the locale's "OK" by default. |
| `AlertDialog` | `danger` | `fn(self) -> Self` | Irreversible: danger color, initial focus on the cancel button. |
| `AlertDialog` | `confirmed` | `fn(self) -> bool` | Shows the dialog while open and returns whether it was confirmed this frame; confirming also closes it. |

A dialog is 512 logical pixels wide (an alert 420), centered over a scrim that
fades in with it. Escape or a scrim click closes a dialog, sheet or drawer;
outside clicks do nothing to an alert dialog.

```rust
if ui.button("Delete").danger().clicked() {
    ui.open_dialog("delete");
}
let confirmed = ui
    .alert_dialog("delete", "Delete “Notes”?")
    .description("You cannot undo this.")
    .confirm("Delete")
    .danger()
    .confirmed();
```

## Popup button

*Internal — `popup_button.rs`.* The machinery every widget that opens a popup
under a button shares: selects, comboboxes and date pickers. Nothing here is
public; the flow is worth knowing for what it guarantees:

- `Ui::popup_button(keys: KeySet, menu: bool)` starts the button: a click or
  an activating key shows or hides its popup, and a disabled one closes it. A
  `menu` popup opens by the press, as a menu does.
- `Ui::popup_button_box` declares the button's box and returns its node and
  what the content returns.
- `Ui::popup_dismiss(button, refocus: bool)` closes the popup when Escape or a
  press outside it and the button dismisses it; `refocus` returns focus to the
  button on Escape.
- `Ui::popup_close(button)` closes the popup after a choice and returns focus
  to the button.
- `Ui::popup_describe(button, node, shown, placeholder)` describes the button
  to assistive technology: its text, its placeholder and whether the popup is
  shown (`Role::ComboBox`, with `expanded`).

## Floating panel

Declared with `Ui::floating_panel`: a panel over the window with its top left
corner at `at`, in logical pixels from the window's, which the user moves by
its title bar. The app keeps `at` — the panel writes the user's moves to it —
and keeps its size the same way when resizable. It floats above what is
declared before it, takes no space, and stays inside the window; unlike a
dialog it blocks nothing.

```rust
pub fn floating_panel<'u>(&'u mut self, at: &'u mut (f32, f32)) -> FloatingPanel<'u, 'a>;
```

Builder methods on `FloatingPanel<'_, 'a>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `title` | `fn(self, title: impl Display) -> Self` | The title in the title bar, which also names the panel. |
| `closable` | `fn(self) -> Self` | Adds a close button; `Response::closed` tells when it is pressed. |
| `w` | `fn(self, width: impl Length) -> Self` | The width, 280 by default; the height is that of the content, up to the window's. |
| `resizable` | `fn(self, size: &'u mut (f32, f32)) -> Self` | Lets the user resize by the edges and corners; the app keeps width and height, and the content scrolls where it does not fit. |
| `min_size` | `fn(self, width: impl Length, height: impl Length) -> Self` | The smallest resizable size, 160 by 96 by default. |
| `children` | `fn(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R` | Declares the content, a column that scrolls where it does not fit. |
| `children_with_response` | `fn(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> (R, Response)` | Also returns the panel's `Response`: `closed` for the close button, `pressed` while a press that began in the panel is held, for bringing it to the front. |
| `children_with_viewport` | `fn(self, f: impl FnOnce(&mut Ui<'a>, Option<Rect>) -> R) -> (R, Response)` | Also passes the clipped viewport of the scrolling body; the title bar is outside it. |

The title bar takes the focus; arrow keys move the panel, and with Shift
resize a resizable one, by 16 logical pixels per press. To bring the pressed
panel to the front, declare each under a `Ui::key` and move it last in the
list that orders them.

```rust
if shown {
    let panel = ui.floating_panel(&mut at).title("Inspector").closable().w(240);
    let ((), response) = panel.children_with_response(|ui| {
        ui.text("Nothing selected").muted();
    });
    shown = !response.closed();
}
```

## Feedback

`feedback.rs` holds badges, alerts, spinners, key caps and empty states, all
tinted by a `Tone`.

### `Tone`

The color of a badge or an alert:

| Variant | Meaning |
| --- | --- |
| `Neutral` (default) | The muted colors. |
| `Accent` | The accent color; `.primary()`. |
| `Success` | Success; `.success()`. |
| `Warning` | A warning; `.warning()`. |
| `Danger` | An error or destructive state; `.danger()`. |

### Badge

Declared with `Ui::badge`: short text in a pill, neutral by default.

```rust
pub fn badge(&mut self, text: impl Display) -> Element<'_, 'a, Badge>;
```

Methods on `Element<'_, '_, Badge>`: the shared `tone`, `primary`, `success`,
`warning`, `danger`, `icon(impl Into<IconSource>)`; plus `closable()`, which
adds a close button — the application owns whether the badge shows, stopping
once `closed()` reports the button pressed:

```rust
pub fn closed(self) -> bool;
```

```rust
ui.row().gap(6).children(|ui| {
    tags.retain(|tag| !ui.badge(tag).closable().closed());
});
```

### Alert

Declared with `Ui::alert`: a full-width message in a tinted box; the icon
follows the tone unless set.

```rust
pub fn alert(&mut self, text: impl Display) -> Element<'_, 'a, Alert>;
```

Methods on `Element<'_, '_, Alert>`: the shared tones and `icon`, plus
`title(impl Display)` — a bold line above the text — and `closable()` with
`closed()`, as on a badge.

### Spinner

Declared with `Ui::spinner`: a spinner for work of unknown length. It redraws
continuously.

```rust
pub fn spinner(&mut self) -> Element<'_, 'a, Spinner>;
```

One builder method on `Element<'_, '_, Spinner>`: `size(impl Length)`, the
side length in logical pixels (the theme's font size plus 2 by default).

### Kbd

Declared with `Ui::kbd`: a key or shortcut drawn as a key cap.

```rust
pub fn kbd(&mut self, key: impl Display) -> Element<'_, 'a, Kbd>;
```

```rust
ui.row().gap(6).text_sm().muted().children(|ui| {
    ui.text("Search with");
    ui.kbd(Shortcut::command('k'));
});
```

### Empty

Declared with `Ui::empty`: a placeholder for missing content — icon, title,
description and actions, centered in the rest of the container. Declared on
drop or by `children`.

```rust
pub fn empty(&mut self, title: impl Display) -> Empty<'_, 'a>;
```

Methods on `Empty<'_, 'a>`: `icon(impl Into<IconSource>)`, a large muted icon
above the title; `description(impl Display)`, small centered wrapping text
below it; and `children(f: impl FnOnce(&mut Ui<'a>) -> R) -> R`, which declares
the actions below the description.

```rust
ui.empty("No files yet")
    .icon(IconName::Folder)
    .description("Drop files on the window, or open a folder.")
    .children(|ui| {
        ui.button("Open folder").primary();
    });
```

## Touch selection

*Internal — `touch_select.rs`.* The handles and the edit menu of a touch text
selection, drawn by the framework whenever a text input or selectable text is
being selected on a touch screen. Nothing here is called by the application:
`Ui::touch_selection()` draws a knob and a stem at each end of the selection,
and `Ui::edit_menu(ends, editable, collapsed)` shows Cut, Copy, Paste and
Select All — Paste and Select All when the caret is collapsed, Copy and Select
All on non-editable text — sending the chosen `EditCommand` to the selection's
owner. A press on the selection keeps the focus with it.

## Text menu

*Internal — `text_menu.rs`.* The edit menu a right click opens on a text
input or selectable text. A `TextMenu` records the target, whether it is
editable and which of Cut, Copy, Paste and Select All currently apply; the
input brings that up to date as it is built. `Ui::text_menu()` shows the menu
of the text a right click was on, unless the app gives that target a
`context_menu` of its own, and sends the chosen command to it. Items show
their Command/Control shortcuts, disabled ones are grayed, and a choice returns
focus to the input.

## Toast

Declared with `Ui::toast`: a short message at an edge of the window, queued by
the framework and shown for a few seconds. Call once per event; reusing the
key (by default the text) of a visible toast updates and restarts it, so a
toast declared every frame stays. The newest three show as a stack — the
newest in front, with the edges of two older ones behind — and the pointer on
the stack, or focus in it, opens it in full and pauses the timers.

```rust
pub fn toast(&mut self, text: impl Display) -> Toast<'_, 'a>;
```

Setup methods on `Ui`:

| Method | Signature | Effect |
| --- | --- | --- |
| `set_toast_position` | `fn(&mut self, position: ToastPosition)` | Where toasts show; the bottom right by default. |
| `set_toast_insets` | `fn(&mut self, insets: Edges)` | Keeps toasts clear of bars the app draws along the edges. |
| `close_toast` | `fn(&mut self, key: impl Hash)` | Closes the toast with that key, which without `Toast::key` is its text. |

`ToastPosition` variants: `TopLeft`, `TopCenter`, `TopRight`, `BottomLeft`,
`BottomCenter`, `BottomRight` (default).

Builder methods on `Toast<'_, '_>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `description` | `fn(self, text: impl Display) -> Self` | A second line in smaller muted text. |
| `tone` | `fn(self, tone: Tone) -> Self` | The icon's color, and the icon itself unless one is set. |
| `primary` / `success` / `warning` / `danger` | `fn(self) -> Self` | The matching tone; `danger` also makes screen readers announce the toast at once. |
| `icon` | `fn(self, icon: impl Into<IconSource>) -> Self` | The icon before the text. |
| `action` | `fn<A: Action>(mut self, label: impl Display, action: A) -> Self` | Adds a button, such as Undo, that triggers `action` and closes the toast; the default duration becomes 8 seconds, and a disabled action disables the button. |
| `key` | `fn(self, key: impl Hash) -> Self` | Identifies the toast by `key` instead of its text. |
| `duration` | `fn(self, duration: Duration) -> Self` | How long it shows: 4 seconds by default, 8 with an action. |
| `persistent` | `fn(self) -> Self` | Keeps it until its close button or `close_toast` closes it. |

```rust
if ui.button("Delete").danger().clicked() {
    ui.toast("Note deleted").action("Undo", Command::Undo);
}
if ui.action(Command::Undo) {
    // Restore the note.
}
```

## Tree

Declared with `Ui::tree`: a hierarchical list of expandable items, with
single- or multiple selection and WAI-ARIA tree view keyboard behavior.
Values identify items, preserving expansion across insertion, removal and
reordering. Every item is declared, but only the rows near the visible part of
the tree are built and drawn — put the tree in a scroll area.

```rust
pub fn tree<'u, T: PartialEq + Hash>(
    &'u mut self,
    selected: &'u mut Option<T>,
) -> Tree<'u, 'a, T>;
```

Builder methods on `Tree<'u, 'a, T>` (with `T: Ord + Clone + Hash`):

| Method | Signature | Effect |
| --- | --- | --- |
| `selection` | `fn(self, items: &'u mut BTreeSet<T>) -> Self` | Allows selecting several items, bound to `items`; `selected` holds the last chosen one. Command-click toggles, Shift-click selects a range, Shift + arrows extend, Command/Control + A selects all. |
| `expanded` | `fn(self, items: &'u mut BTreeSet<T>) -> Self` | Keeps which branches are expanded, by their values; the app can change it too, and `TreeItem::default_open` is then without effect. |
| `children` | `fn(self, f: impl FnOnce(&mut TreeUi<'_, 'a, T>))` | Places the tree; `f` declares its top-level items. |

`TreeUi<'_, '_, T>`, passed to that closure, declares items:

| Method | Signature | Effect |
| --- | --- | --- |
| `item` | `fn<'u>(&'u mut self, value: T, label: impl Display) -> TreeItem<'u, 't, 'a, T>` | An item with `value`, unique within the tree, shown as `label`; selected when `selected` holds its value. |
| `ui` | `fn(&mut self) -> &mut Ui<'a>` | The tree's `Ui`, for item popups such as context menus; do not declare other widgets between items with it. |

Methods on `TreeItem<'_, '_, '_, T>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `icon` | `fn(self, icon: impl Into<IconSource>) -> Self` | An icon before the label. |
| `default_open` | `fn(self, open: bool) -> Self` | Starts expanded when first shown. |
| `disabled` | `fn(self, disabled: bool) -> Self` | Dims the item and prevents selecting or activating it. |
| `show` | `fn(self) -> Response` | Places an item without children. |
| `children` | `fn(self, f: impl FnOnce(&mut TreeUi<'_, 'a, T>)) -> Response` | Places an item whose children `f` declares while expanded. |

A click selects; the arrow or a double click toggles. The tree is one Tab
stop. Focused, Up and Down select, Right expands or enters the first child,
Left collapses or goes to the parent, Home and End go to the ends, and Enter
activates. The `Response` of an item reports `changed` for selection,
`submitted` for a double click or Enter, and `secondary_clicked` for a context
menu press.

```rust
ui.tree(&mut selected).children(|tree| {
    if tree.item(7, "Trash").icon(IconName::Trash).show().submitted() {
        // Double-clicked, or Enter pressed: open the trash.
    }
});
```

## Where to go next

- [widgets-basic.md](widgets-basic.md) — the input widgets every screen is
  built from, and the `Response` methods they share with this page.
- [layout.md](layout.md) — rows, columns, grids, stacks and the sizing model
  that `Element`'s layout methods plug into.
- [theming.md](theming.md) — the `Theme` the painter reads and the colors,
  radii and spacing behind the widgets above.
- [context.md](context.md) and [context-input.md](context-input.md) — the
  frame context: input, focus, actions and the `Response` lifecycle.
- [element.md](element.md) — how declared widgets become the tree that is
  laid out, including the `Content` a canvas records.

---

Advanced and custom widgets of GUIRS: the `Widget` trait and `Element`
protocol for writing your own, canvases and painters for immediate drawing,
drag and drop, reorderable lists, resizable splits, scroll state, popups,
dialogs, floating panels, feedback widgets, toasts and trees. Each section
gives the real signatures from `guirs/src/ui/`, with the internal machinery
(`chrome`, `popup_button`, `touch_select`, `text_menu`) marked as such.
