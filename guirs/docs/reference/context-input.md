# Context input state

How `guirs::Context` keeps the state of pointer, text and input-method, glide
(inertia) scrolling, images, and touch between frames.

## Overview

`Context` is the interface state that survives from frame to frame. The window
layer writes what happened — where the pointer is, which buttons are held, what
the input method typed — into [`Context::input`](#input-the-frame-input), a
public `guirs::Input` value. During a frame the context routes that input: it
decides which widget the pointer hovers or presses, which scroll area a scroll
or a finger drag moves, where text selection begins and ends, and whether a
fling or a glide keeps animating after the frame.

This page documents the modules that hold and route that state:

| Module | Holds |
|---|---|
| `context/pointer.rs` | Hover, clicks, drags, scroll routing, pinch routing, hit testing |
| `context/text.rs` | Label wrapping, selectable text, links and tags, byte↔point mapping |
| `context/glide.rs` | Programmatic glide of a scroll area to an offset |
| `context/images.rs` | The scaled-down copies of bitmaps kept while they are shown |
| `context/touch.rs` | Touch text selection: long press, drag handles, edit menu |

Most of this state is crate-internal: applications read results through
`Response` and write intent through `Input`. The public surface on `Context`
itself is small and listed under [Public API](#public-api).

## Public API

### `Input` — the frame input

`Context::input` is a public field (`pub input: Input`); the struct is
`#[non_exhaustive]` and is cleared at the end of every frame. The fields the
modules on this page consume:

```rust
pub struct Input {
    pub pointer: Option<(f32, f32)>,   // logical pixels, None outside the window
    pub pressed: bool,                 // primary button pressed
    pub released: bool,                // primary button released
    pub down: bool,                    // primary button held
    pub secondary: bool,               // secondary button pressed (long press on touch)
    pub middle_pressed: bool,
    pub middle_released: bool,
    pub middle_down: bool,
    pub back: bool,
    pub forward: bool,
    pub cancel: bool,                  // a touch became a drag; its release is not a click
    pub scroll: f32,                   // vertical, logical pixels, positive downwards
    pub scroll_x: f32,                 // horizontal, positive rightwards
    pub scroll_notches: bool,          // wheel scroll: eases over a moment, not a jump
    pub scroll_began: bool,            // a trackpad gesture began this frame
    pub scroll_at: Option<Instant>,    // when the first scroll of the frame arrived
    pub pinch: Option<Pinch>,          // two-finger (or Command + wheel) zoom
    pub touch_scroll: bool,            // the scroll is a finger drag; content coasts
    pub touch: bool,                   // the pointer is a touch, which does not hover
    pub keys: Vec<Key>,                // editing keys pressed
    pub shift: bool,                   // held; extends the selection
    pub command: bool,                 // Command (macOS) or Control held
    pub shortcuts: Vec<Shortcut>,
    pub text: String,                  // typed or committed text
    pub preedit: String,               // composing text of the input method
    pub preedit_cursor: Option<(usize, usize)>, // IME cursor, a byte range in `preedit`
    // ... file drag-and-drop, dialogs, and time fields; see `Input`
}
```

A `Pinch` carries `factor: f32` (above 1 zooms in) and `center: (f32, f32)` in
logical pixels from the window's top left.

### Methods on `Context`

The four public methods these modules contribute:

```rust
impl Context {
    /// Returns whether pointer motion changed the hover, requiring a redraw.
    pub fn hover_changed(&self) -> bool;

    /// Returns whether the hovered widget handles drags,
    /// so touch movement should not scroll.
    pub fn pointer_grabbed(&self) -> bool;

    /// Returns whether a widget in a title bar, such as its close button,
    /// is at `(x, y)` by the last layout.
    pub fn title_bar_widget_at(&self, x: f32, y: f32) -> bool;

    /// Returns where the widget marked as the window's maximize button is
    /// shown, by the last layout, in logical pixels. A host on Windows answers
    /// hit testing there as over the system's maximize button, for Snap Layouts.
    pub fn maximize_button(&self) -> Option<Rect>;
}
```

`Context::frame(&mut target, &mut app) -> FrameOutput` runs one pass; the
output carries what the input state produced, among it `ime: bool` and
`ime_area: Option<Rect>` (where the input method should show its candidate
window) and `clipboard: Option<String>` (where `Copy` and `Cut` land).

## Usage

### Pointer state

Hover is recomputed each pass from `input.pointer` by hit testing the rects
recorded in the last layout. Higher overlay layers win, then later
declarations. The context tracks five hover slots at once — widget,
decoration, tooltip label, vertical and horizontal scroll area — plus which of
the scroll areas the pointer is at a scrollbar edge of:

```rust
// crate-internal: what Context::under_pointer returns
type Hovered = (
    Option<Id>,      // the widget under the pointer
    Option<Id>,      // the decoration in it the pointer is on
    Option<Id>,      // the tooltip label at the pointer
    [Option<Id>; 2], // the vertical and horizontal scroll areas it hovers
    [Option<Id>; 2], // those of them whose scrollbar's edge it is at
);
```

A finger that scrolls is over nothing: while touch scrolling, `under_pointer`
returns all `None`. A mouse press leaves touch selection.

Press routing: a decoration passes its presses through to the widget that owns
it (`press_through_decorations` maps each decoration to that owner); releasing
on the pressed widget clicks it (`release`). Double and triple clicks extend
when within `DOUBLE_CLICK_TIME` (500 ms) and `DOUBLE_CLICK_DISTANCE` (4.0
logical px) of the previous press.

```rust
impl Context {
    // visibility in parentheses
    pub(super) fn under_pointer(&self) -> Hovered;
    pub(crate)  fn pointer_hit(&self, at: (f32, f32)) -> (Option<Id>, Option<Id>);
    pub(super)  fn press_through_decorations(&mut self);
    pub(crate)  fn hovered(&self) -> Option<Id>;              // a touch does not hover
    pub(crate)  fn hovered_decoration(&self) -> Option<Id>;
    pub(super)  fn count_click(&mut self, now: Instant);
    pub(crate)  fn moved_from_press(&self) -> bool;           // further than a click moves
    pub(crate)  fn dragged(&self) -> bool;                    // held and moved from the press
    pub(crate)  fn move_window_with_press(&mut self);
    pub(super)  fn start_window_drag(&mut self);
    pub(super)  fn release(&mut self);
    pub(crate)  fn pointer_inside(&self, panel: Id) -> bool;  // the panel or a popup from it
    pub(crate)  fn pointer_in_widget(&self, id: Id, x: f32, y: f32)
        -> Option<(Rect, Rect)>;                              // (visible, full), unoccluded
    pub(super)  fn topmost(&self, hits: &[(Id, Rect, u16)]) -> Option<(Id, u16)>;
}
```

Scroll routing: `route_scroll` sends the frame's `scroll`/`scroll_x` to the
innermost scroll area under the pointer that can still move in that direction.
While a wheel gesture is under `GESTURE` (300 ms) it stays in the area it
started in; `input.scroll_began` starts a new one. A horizontal wheel over a
vertical-only area scrolls that area vertically. With wheel notches and motion
enabled, a wheel scroll glides (`Inertia::notch`) instead of jumping; a finger
drag feeds `Inertia::drag` so content coasts after release. A press inside a
flinging area catches the fling (`catch_fling`) — the press is not a click —
while a press elsewhere reaches its widget and the fling goes on. Drags near
the edge of a scroll area scroll it toward the edge, faster nearer it
(`SCROLL_EDGE` = 32.0 px, `SCROLL_SPEED` = 960.0 px/s).

```rust
impl Context {
    pub(crate) fn scrolls(&self, id: Id) -> bool;   // the area is dragged or flinging
    pub(crate) fn catch_fling(&mut self) -> bool;   // true: the press stopped a fling
    pub(super)  fn route_scroll(&mut self, top: Option<(Id, u16)>, now: Instant);
    pub(crate)  fn drag_scroll(&mut self) -> bool;  // true: keep scrolling, frames keep coming
}
```

Pinch routing: `route_pinch` finds the frame's pinch target — the topmost
widget under the pinch center (or under the pointer, for Command + wheel) that
asked for pinches in the last frame. Command with the wheel over a pinch target
becomes a pinch of `factor = exp(-(scroll + scroll_x) / WHEEL_ZOOM)` with
`WHEEL_ZOOM` = 200.0, consuming the scroll.

```rust
impl Context {
    pub(super) fn route_pinch(&mut self, top: Option<(Id, u16)>);
}
```

### Text and input-method state

Label text is wrapped to its laid-out width during the pass. `wrap_texts` walks
the text elements, breaks or truncates each to its width and line clamp, and
writes back heights and ellipsis flags; `wrap_rich` does the same for paragraphs
of styled runs and additionally lays out the pieces of every line, honoring
paragraph direction and alignment.

Rich text links and tags are hit targets: `link_hits` records a hit rect per
piece when the widget at a point is the first of a paragraph's links,
`link_rects` records visible and full rects for every link shown (one cut off
by an ellipsis gets none), and `drop_focus_from_cut_links` drops focus from a
link that no longer has a piece.

Selectable text: `select_text` updates the selection of labels marked
`.selectable()` and of text inputs. A press selects by caret, a double click
selects the word, a triple-or-more click selects all, shift-drag extends, and
`Key::Escape` collapses the selection to the caret. A long press selects the
word and hands the selection to touch; a secondary press (right click, or long
press on touch) selects the word under the finger on Apple platforms. `Copy`
and `EditCommand::Copy` put the selected text in `Context`'s clipboard output;
`EditCommand::SelectAll` selects everything.

```rust
// The edit menu of a text input or selectable text, in the menu's order.
pub(crate) enum EditCommand { Cut, Copy, Paste, SelectAll }

impl Context {
    pub(super) fn wrap_texts(&mut self, renderer: &Renderer);
    pub(super) fn link_hits(&mut self, at: usize, id: Id, node: u32) -> Option<usize>;
    pub(super) fn link_rects(&mut self);
    pub(super) fn drop_focus_from_cut_links(&mut self);
    pub(super) fn focus_rects(&self, id: Id, node: u32) -> Option<(Rect, Rect)>;
    pub(super) fn select_text(&mut self, renderer: &Renderer);
}
```

Position mapping between bytes and window points goes through the laid-out
lines of the node — rich paragraphs through `Laid`, plain labels through the
private `TextRows` helper:

```rust
impl Context {
    fn text_of_node(&self, node: u32) -> &str;
    fn text_point(&self, renderer: &Renderer, node: u32, pos: usize, end: bool) -> End;
        // End = (window x, line top, line bottom); at a line break, `end` picks the earlier line
    fn text_offset(&self, renderer: &Renderer, node: u32, (x, y): (f32, f32)) -> usize;
    fn text_rows(&self, node: u32) -> Option<TextRows<'_>>; // None if not a text node
}
```

Input-method state lives on `Input`: `text` holds typed or committed text,
`preedit` the composing text, and `preedit_cursor` the IME cursor as a byte
range into `preedit` (empty range for a caret, `None` for the end). After a
frame, `FrameOutput::ime_area` tells the host where to show the candidate
window.

### Glide (inertia scrolling) state

Two `Inertia` values — one per scroll axis — live on the context and drive
flings, wheel glides, touch coasting and programmatic glides. `context/glide.rs`
adds the programmatic entry point used by `List::scroll_smooth`:

```rust
impl Context {
    /// The distance the vertical glide of the area `id` has left, if it glides.
    pub(crate) fn glide_left(&self, id: Id) -> Option<f32>;

    /// Whether scroll offsets `a` and `b` are the same place: within half a
    /// pixel, or the finest step offsets this large have, so that a list of
    /// millions of rows can arrive.
    pub(crate) fn same_place(&self, a: f32, b: f32) -> bool;

    /// Glides the vertical scroll area `id` on to offset `to`, from where it
    /// is, or where the glide it is in is going. Returns false when it cannot,
    /// as one glide runs at a time and another area has it: the caller scrolls
    /// at once then.
    pub(crate) fn glide_to(&mut self, id: Id, to: f32) -> bool;
}
```

`glide_to` succeeds immediately if the area is already at, or gliding to, the
target. If the running glide goes the other way, it stops and starts a snap
from the current offset; otherwise it snaps from where the glide would land.
One glide runs at a time: while another area owns the vertical inertia, it
returns `false` and the caller should jump.

### Image cache on the context

`Context::images`, an `Images`, caches averaged copies of bitmaps drawn smaller
than their natural size, so a redraw copies pixels instead of averaging the
source again. It keys copies by `(bitmap key, drawn size in physical pixels)`
and keeps one halved copy per bitmap — at least as large as anything drawn and
less than twice as large — from which the copies are made, since a window
being resized changes the drawn size every frame.

```rust
pub(crate) struct Images {
    copies: IdMap<(u64, (u32, u32)), (Bitmap, bool)>, // by (bitmap key, drawn size)
    halved: IdMap<u64, (Bitmap, bool)>,               // by bitmap key
}

impl Images {
    /// The copy of `bitmap` drawn into `rect` at `scale`, if it is drawn smaller.
    pub(crate) fn get(&self, bitmap: &Bitmap, rect: Rect, scale: f32) -> Option<&Bitmap>;

    /// Notes that `bitmap` is drawn into `rect` at `scale`, and makes its copy
    /// if it is drawn smaller and `visible`.
    fn show(&mut self, bitmap: &Bitmap, rect: Rect, scale: f32, visible: bool);

    /// What to average into `size`: `bitmap`, or a halved copy of it that is
    /// at least as large as `size` and less than twice as large.
    fn source(&mut self, bitmap: &Bitmap, size: (u32, u32)) -> Bitmap;
}

/// The size in physical pixels of an image drawn into `rect` at `scale`,
/// rounded as the renderer rounds its edges.
fn drawn_size(rect: Rect, scale: f32) -> (u32, u32);
```

Each pass, `Context::shrink_images` clears the shown flags, re-marks every
`Content::Image` element that is visible, and drops copies and halved bitmaps
nothing showed:

```rust
impl Context {
    /// Makes the copies of the bitmaps this frame shows smaller than they are,
    /// and drops those it no longer shows.
    pub(super) fn shrink_images(&mut self);
}
```

A bitmap drawn at or above its natural size gets no copy; painting reads it
through `Images::get` and falls back to the source when `None`.

### Touch handling

Touch text selection is owned by `Context::touch`, a `TouchSelection`. A long
press on selectable text or an input selects the word (or, in an empty input,
puts the caret and offers paste), sets the owner, and — after the finger lifts
— shows drag handles and the edit menu built from `EditCommand`. Handles and
menu widgets are real ids the context creates, so they take part in hit testing
and keep the theme the selected text was built under.

```rust
/// Window x, line top and line bottom of a selection end.
pub(crate) type End = (f32, f32, f32);

pub(crate) struct TouchSelection {
    pub(crate) owner: Option<Id>,        // selectable text or input holding the selection
    pub(crate) editable: bool,           // an input, whose menu has cut and paste
    pub(crate) ends: [Option<End>; 2],   // front and back; None if not visible
    pub(crate) collapsed: bool,          // only a caret: no handles; menu has paste, select all
    pub(crate) theme: Option<Theme>,     // the theme `owner` was built under
    pub(crate) written: bool,            // `owner` wrote the ends this pass
    pub(crate) long_press: Option<Id>,   // text long-pressed this frame
    pub(crate) handles: [Option<Id>; 2],
    pub(crate) menu: Vec<Id>,            // widgets in the edit menu
    pub(crate) drag: Option<(usize, (f32, f32))>, // dragged handle (0 is front) and its point
}

impl TouchSelection {
    /// Whether `id` is a handle or menu widget.
    pub(crate) fn contains(&self, id: Id) -> bool;

    /// Called by `owner`, built under `theme`; both ends are the caret if `collapsed`.
    pub(crate) fn write(
        &mut self,
        theme: Theme,
        editable: bool,
        ends: [Option<End>; 2],
        collapsed: bool,
    );
}

impl Context {
    /// Frame start: long press and handle drags. A mouse press leaves touch selection.
    pub(super) fn touch_begin(&mut self);

    /// Leave touch selection if `owner` wrote nothing this pass.
    pub(super) fn touch_end_pass(&mut self);
}

/// Moves one end (0 is front) to `pos`; the ends never cross or meet.
pub(crate) fn move_end(cursor: Cursor, end: usize, pos: usize) -> Cursor;
```

The owner widget writes its selection ends each pass with
`TouchSelection::write`; the widget that a text input or selectable label owns
this selection reports through that call. Copying or pasting, a mouse press,
typing into the input, or a pass where the owner writes nothing all end touch
selection. Dragging a handle moves that end of the selection; `move_end` keeps
the ends from crossing or meeting.

## Notes

- **Visibility.** Only `hover_changed`, `pointer_grabbed`,
  `title_bar_widget_at`, `maximize_button` and the `input` field are public.
  Everything else above is `pub(crate)` or narrower and shown because it is how
  the context works, not because applications call it. Applications see the
  results through `Response` (`.clicked()`, `.dragged()`, …) and
  `FrameOutput`.
- **A touch does not hover.** With `input.touch` set, hover slots, tooltips and
  scroll-edge reporting read as empty; a long press sets `input.secondary`
  instead.
- **One gesture, one area.** Wheel and trackpad scrolls within `GESTURE`
  (300 ms) stay in the area they started in, so nested scroll areas do not
  chain mid-gesture; `input.scroll_began` starts a new gesture in the innermost
  area that can move.
- **One glide at a time.** The two `Inertia` values cover the two scroll axes;
  `glide_to` fails rather than stealing the vertical inertia from another area.
- **The image cache is invisible when unneeded.** Images drawn at or above
  their natural size bypass the cache entirely, and entries are dropped the
  first pass they stop being shown.
- **Internal coordinates.** All positions and distances in this page are
  logical pixels; physical sizes appear only inside the image cache, which
  stores copies at the size they are drawn at.

## Where to go next

- [Custom widgets](widgets-advanced.md) — how widgets read input through `Response`
  and `Ui` methods such as `pinch_on`.
- `guirs::Input` and `guirs::Pinch` in the API reference — every field a host
  writes before a frame.
- The scroll and list widgets (`ui/scroll.rs`, `ui/list/`) — the consumers of
  scroll routing, inertia and glide.
- The text input (`ui/text_input/`) — the editable side of the selection and
  edit-menu state described here.
