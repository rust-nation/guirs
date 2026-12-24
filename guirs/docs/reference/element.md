# Element

Reference for GUIRS's element model: the `Element` handle widgets are declared
through, and the kinds of content a laid-out node draws.

## Overview

"Element" names two things that meet at one point.

The **public** element is
[`Element<'u, 'a, W: Widget>`](https://docs.rs/guirs) — the value every widget
method of `Ui` returns. It is the widget being declared: settings chain on it,
results are read from it, and the widget is placed when the statement ends.

```rust
if ui.button("Save").primary().disabled(name.is_empty()).clicked() {
    // Save.
}
```

The **internal** element is what that placed widget becomes at the leaves of
the layout tree: a `crate::element::Content` — a piece of text, a checkbox, a
recorded canvas drawing — stored one per layout node in `Context::elements`.
Painting walks the tree and asks each kind to draw itself and to hash itself;
the hash is how the damage tracker decides what redraws.

Each kind lives in its own file under `src/element/` and answers for itself:
how it draws (`paint`), what it hashes to (`hash`), how far its ink reaches
past its box (`overflow`) and whether it antialiases text. Before this
arrangement the facts lived scattered in `paint.rs`, `context/damage.rs` and
`element.rs`, and a kind was a set of match arms with no link between them — a
kind that drew but did not hash compiled fine and froze on screen. `Text`,
`Rich`, `Input` and `Custom` are still dispatched in `paint.rs`, because they
need the string, line and run tables a frame already holds, or the app itself.

## Public API

### `Element<'u, 'a, W: Widget>`

```rust
pub struct Element<'u, 'a, W: Widget> {
    pub(crate) ui: &'u mut Ui<'a>,
    widget: Option<W>,          // `None` once placed
    disabled: bool,
    skip_tab: bool,             // Tab passes over it
    maximize: bool,             // the window's maximize button
    tooltip: Option<Range<u32>>,
    tooltip_key: Option<Shortcut>,
    label: Option<Range<u32>>,  // accessible name
    aria_description: Option<Range<u32>>,
    role: Option<accesskit::Role>,
    value: Option<Range<u32>>,
    range: Option<(f64, f64, f64, Option<f64>)>,
    scoped: bool,               // declared under its own id
    align_self: Option<Align>,
    justify_self: Option<Align>,
    layout_priority: Option<f32>,
    col_span: Option<u32>,
    offset: Option<(f32, f32)>,
    margin: Edges,
    absolute: bool,
    inset: Inset,
}
```

All fields are crate-private: an `Element` is used only through its methods.
It is created by the widget methods of `Ui` (`ui.button("Save")`,
`ui.text("Hello")`, `ui.canvas(120, 40)`, …) and by `Ui::add`, and it is
placed exactly once — reading a result such as `clicked()`, or dropping it,
places the widget.

An `Element` is generic over the widget it declares, so a widget defined
outside GUIRS gets settings that chain like the built-in ones through an
extension trait on its element:

```rust
impl StarsExt for Element<'_, '_, Stars> {
    fn count(self, count: u32) -> Self {
        self.with(|stars| stars.count = count)
    }
}
```

### Chaining and placing

```rust
impl<'u, 'a, W: Widget> Element<'u, 'a, W> {
    pub fn with(mut self, f: impl FnOnce(&mut W)) -> Self;
    pub fn response(mut self) -> Response;
    pub fn clicked(self) -> bool;
    pub fn clicks(self) -> u32;
    pub fn double_clicked(self) -> bool;
    pub fn secondary_clicked(self) -> bool;
    pub fn middle_clicked(self) -> bool;
    pub fn hovered(self) -> bool;
    pub fn lost_focus(self) -> bool;
    pub fn released(self) -> bool;
    pub fn changed(self) -> bool;
    pub fn submitted(self) -> bool;
    pub fn when_some<T>(self, value: Option<T>, f: impl FnOnce(Self, T) -> Self) -> Self;
}
```

`when` applies a closure conditionally:

```rust
pub fn when(condition: bool, f: impl FnOnce(Self) -> Self) -> Self;
```

The result methods consume the element and place it. `response()` returns the
full `Response` instead, which is what a widget composed of others passes on,
and what `Ui::popover` and friends take:

```rust
pub struct Response {
    // `id()`, `rect()`, `focused()`, `hovered()`, `clicked()`, `clicks()`,
    // `double_clicked()`, `secondary_clicked()`, `middle_clicked()`,
    // `changed()`, `submitted()`, `pasted()`, `closed()`, `focus_ring()`, …
}
```

### Widget-level settings

```rust
pub fn disabled(self, disabled: bool) -> Self;      // dimmed, ignores activation
pub fn tab_stop(self, tab_stop: bool) -> Self;      // `false`: Tab passes over it
pub fn maximize_button(self) -> Self;               // Snap Layouts on Windows 11
pub fn tooltip(self, text: impl Display) -> Self;   // on hover or keyboard focus
```

Accessibility:

```rust
pub fn aria_label(self, text: impl Display) -> Self;
pub fn aria_description(self, text: impl Display) -> Self;
pub fn aria_role(self, role: accesskit::Role) -> Self;
pub fn aria_value(self, text: impl Display) -> Self;
pub fn aria_range(self, value: f64, min: f64, max: f64) -> Self;
```

Placement, each the same as its `Style` counterpart:

```rust
pub fn offset(self, x: impl Length, y: impl Length) -> Self; // draw x right, y down
pub fn layout_priority(self, priority: f32) -> Self;         // width-keeping order
pub fn col_span(self, columns: u32) -> Self;                 // grid column span
pub fn self_start(self) -> Self;      // cross-axis alignment, and horizontal in a stack
pub fn self_center(self) -> Self;
pub fn self_end(self) -> Self;
pub fn self_stretch(self) -> Self;
pub fn justify_self_start(self) -> Self;   // horizontal alignment in a stack
pub fn justify_self_center(self) -> Self;
pub fn justify_self_end(self) -> Self;
pub fn m(self, margin: impl Length) -> Self;   // also mx, my, mt, mr, mb, ml
pub fn absolute(self) -> Self;                 // also top, right, bottom, left
pub fn inset(self, distance: impl Length) -> Self;  // also inset_x, inset_y
```

### The `Widget` trait

Anything `Ui::add` can place:

```rust
pub trait Widget {
    /// Declares the widget and returns its response.
    fn show(self, ui: &mut Ui<'_>) -> Response;
}
```

### Element kinds

The internal enum, one value per layout leaf. The signatures are exact; most
fields index into per-frame tables (see [`Tables`](#tables-a) below).

```rust
pub(crate) enum Content {
    Box,
    Rule,
    Text {
        text: Range<u32>, font: Font, color: Color,
        wrap: bool, line_clamp: Option<u32>,
        lines: Range<u32>, ellipsis: bool,
        metrics: LineBox, align: Align, selection: Range<u32>,
    },
    Rich {
        text: Range<u32>, font: Font, color: Color,
        wrap: bool, line_clamp: Option<u32>,
        runs: Range<u32>, links: Range<u32>,
        lines: Range<u32>, pieces: Range<u32>,
        metrics: LineBox, ellipsis: Option<f32>,
        align: Align, selection: Range<u32>,
    },
    Input {
        text: Range<u32>, preedit: Range<u32>, converting: Range<u32>,
        selection: Range<u32>, lines: Range<u32>, highlights: Range<u32>,
        caret_at: (f32, f32), scroll: (f32, f32), advance: f32,
        placeholder: bool, focused: bool, size: f32, mono: bool,
    },
    Check  { checked: f32, mixed: f32, hover: f32 },
    Radio  { on: f32, hover: f32 },
    Switch { on: f32, hover: f32, press: f32 },
    Drawing { cmds: Range<u32>, size: (f32, f32) },
    Image(Bitmap),
    Custom { key: u32, revision: Option<u64> },
}
```

| Kind | File | Drawn by | Source |
|---|---|---|---|
| `Box` | — | the node's own box decoration | `ui.row`, `ui.column`, containers |
| `Rule` | `element/rule.rs` | the box decoration, snapped to whole physical pixels | `Ui::rule` |
| `Text` | `element/text.rs` | one centered line or a wrapped paragraph, with a selection band | `Ui::text`, `Ui::heading`, `Ui::title` |
| `Rich` | `element/rich_text.rs` | a paragraph of styled runs — links, tags, code | `Ui::rich_text` |
| `Input` | `element/input.rs` | a text field: lines, selection, composition underlines, caret, highlights | `Ui::text_input` |
| `Check` | `element/check.rs` | a checkbox; `checked` fills it, `mixed` turns the mark into a dash | `Ui::checkbox` |
| `Radio` | `element/radio.rs` | a circle filling to a dot | `Ui::radio` |
| `Switch` | `element/switch.rs` | a track with a moving knob; `press` widens the knob | `Ui::switch` |
| `Drawing` | `element/drawing.rs` | recorded canvas commands, replayed at the canvas origin | `Ui::canvas` |
| `Image` | — | a cached bitmap | `Ui::image` |
| `Custom` | — | nothing here; `App::paint` draws it | `Ui::custom_area` |

The control kinds animate through `f32` progress values in 0–1 (`checked`,
`on`, `hover`, `press`), which the widgets drive from the theme's
transitions; painting and hashing both read the same values, so a mid-fade
frame damages exactly what moved.

A kind's ink may reach past its box:

```rust
impl Content {
    /// How far glyphs taller than their lines reach past the node.
    pub(crate) fn overflow(&self) -> f32;
}
```

`Text` and `Rich` report their line metrics' overflow; `Switch` reports its
knob shadow's reach (`switch::REACH`, 2.0 logical pixels); everything else
reports 0.

### Recorded commands

A canvas records commands in logical pixels from the canvas's top left; the
`Drawing` kind replays them after layout, once the canvas's position is known:

```rust
pub(crate) enum Cmd {
    Rect   { rect: Rect, color: Color, radius: f32 },
    Line   { from: (f32, f32), to: (f32, f32), width: f32, color: Color },
    Circle { center: (f32, f32), radius: f32, width: f32, color: Color },
    Text   { at: (f32, f32), text: (u32, u32), font: Font, color: Color },
    Icon   { name: IconName, rect: Rect, color: Color },
    Path   { index: u32, hash: [u32; 2] },
}
```

`Path` points into `Context::paths` and carries the hash of what it draws in
two `u32` halves — a `u64` field would align `Cmd` to 8 bytes and grow it. A
canvas that never paints a path links no path rasterizer: `ReplayPath` is set
only once one paints.

```rust
pub(crate) type ReplayPath =
    fn(&PathList, u32, &mut Frame<'_>, (f32, f32), Rect);
```

### `Tables<'a>`

The tables a frame fills as it builds, which the text kinds read — painting
builds one per frame and hands it to the kinds, so a kind never reaches into
the whole `Context` for a table it needs:

```rust
pub(crate) struct Tables<'a> {
    pub(crate) strings: &'a str,                    // all text, concatenated
    pub(crate) lines: &'a [(u32, u32)],             // wrapped text lines, as byte ranges
    pub(crate) runs: &'a [crate::rich::Run],        // rich-text runs
    pub(crate) pieces: &'a [crate::rich::Piece],    // placed pieces of rich lines
    pub(crate) input_lines: &'a [(u32, u32)],       // text-field lines
    pub(crate) highlights: &'a [(Range<u32>, Color)],
    pub(crate) cmds: &'a [Cmd],                     // recorded canvas commands
    pub(crate) paths: &'a guirs_render::PathList,
    pub(crate) replay_path: Option<ReplayPath>,
}

impl<'a> Tables<'a> {
    pub(crate) fn of(ctx: &'a crate::context::Context) -> Tables<'a>;
    /// The text of `range`, as a kind hashes it.
    pub(crate) fn strings_range(&self, range: &Range<u32>) -> &'a str;
}
```

## Usage

### Building text

`Ui::text` declares a `Text` element; settings chain on the element and the
text places when the statement ends:

```rust
ui.text("Regular text");
ui.text("Secondary note").muted().text_sm();
ui.text("Insufficient balance").font_bold().text_color(danger);
ui.text("Order 20261118").mono().selectable();
ui.text("Shortened when it does not fit on one line").truncate();
```

Rich text is built by closure; links and tags register their own widgets, so
each is hit-tested, hoverable and focusable on its own:

```rust
let clicked = ui
    .rich_text(|t| {
        t.text("Assigned to ");
        t.tag("@alice", Target::User(7));
        t.text(". See ");
        t.link("the plan", Target::Plan);
    })
    .clicked_key();
```

### Controls

The checkbox, radio and switch widgets own the state and feed the element
kinds their progress values:

```rust
ui.checkbox(&mut agreed, "I accept the terms");
ui.checkbox(&mut all, "Select all").indeterminate(some);
ui.radio(&mut quality, Quality::High, "High");
ui.switch(&mut autosave, "Autosave");
```

### Drawings

`Ui::canvas` records `Cmd`s with a `Painter` while building and replays them
each frame the commands differ from the last:

```rust
let dot = ui.canvas(12, 12).paint(|p| {
    let color = if p.response().hovered() { p.theme().accent }
                else                     { p.theme().border_strong };
    p.rounded(Rect::new(0.0, 0.0, 12.0, 12.0), 6.0, color);
});
```

For areas needing the full `guirs_render::Frame` API or heavy content,
`Ui::custom_area` instead calls `App::paint` after layout; give it a
`revision` to be redrawn only when that changes:

```rust
ui.custom_area(0, Sizing::FILL, 120).revision(self.version);
```

A canvas or custom area can also take keyboard focus (`.focusable()`), keys
(`.keys(...)`) and text (`.ime()`); `Painter::ime` hands the focused editor
the text and composition it received this frame.

### Custom widgets

A type implementing `Widget` composes other widgets or draws its own leaves;
`ui.add` returns its `Element`, so it accepts `.tooltip(…)`, `.disabled(…)`,
the alignment and margin methods, and exposes the result methods:

```rust
impl Widget for Chip<'_> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let chip = ui.button(self.text).small();
        chip.when(!self.selected, |b| b.outline()).response()
    }
}
```

### Hit-testing and input

Elements are hit-tested through the widgets that declared them, not through
their ink. Each non-passive widget registers `(id, rect, layer)` in the
context's hit lists while building; the pointer layer then picks a target:

```rust
// guirs/src/context/pointer.rs
pub(crate) fn pointer_hit(&self, at: (f32, f32)) -> (Option<Id>, Option<Id>);
fn topmost_at(hits: &[(Id, Rect, u16)], (x, y): (f32, f32)) -> Option<(Id, u16)>;
```

`topmost_at` returns the hit whose rect contains the point, higher layers
winning and later declarations breaking ties. Scroll routing walks the same
lists through `scroll_hits` and `scroll_hits_x`, restricted to what a higher
layer does not cover.

Three element-side switches change what the pointer reaches:

- `.pointer_events_none()` on a canvas makes it transparent to presses and
  hover — for glyphs, meters and art drawn inside or behind clickable content;
- `.decoration()` (internal) marks an element that only shows something, so
  presses in a card clicked as a whole go to the card while it still hovers
  for a tooltip;
- rich-text links and tags are registered as widgets of their own, so the
  generic hit test finds them and `clicked_key` reports which one.

Keyboard input follows focus rather than the pointer: a focused canvas or
field receives the keys and IME text it asked for, and the `Input` kind of
its element draws the caret, selection, preedit and conversion underlines
from the state the input layer wrote.

## Notes

- **Draw and hash live together.** Each kind's `paint` and `hash` sit in the
  same file, so adding a field to a kind cannot update one and forget the
  other — the failure mode that motivated the split.
- **Damage hashes are tagged.** `hash_tagged(tag, floats, h)` hashes the
  kind's variant tag first, then every `f32` through `f32::to_bits`, so two
  kinds never hash alike even where their fields coincide, and a changed
  float always changes the hash.
- **`Cmd` is exactly 48 bytes.** A `const` assertion in `element.rs` enforces
  it; the path hash is split in halves to keep the alignment down.
- **Rules snap.** A `Rule` is one side of a box drawn whole physical pixels
  thick: `rule::drawn(rect, scale)` snaps the rect and sets the thin side
  from `paint::line_width`, so hairlines stay crisp at any scale.
- **Elements parallel the tree.** `Ui::leaf` and `Ui::open` push one
  `Content` per layout node; a debug assertion checks the two vectors stay
  the same length.
- **Text, Rich, Input and Custom dispatch from `paint.rs`.** They need the
  string, line and run tables painting already holds, or — for `Custom` —
  the app, which is generic over `App`.

## Where to go next

- [Widgets](widgets-basic.md) — the three ways to write a widget, and how
  `Element` chains settings onto them.
- [Context](context.md) — the frame pipeline that builds the tree, lays it
  out and hashes it for damage.
- [Context input state](context-input.md) — where text, IME and pointer state
  comes from, and how the `Input` kind reads it.
- [Layout](layout.md) — how the leaves carrying elements are
  measured and arranged.

---

The element model has two layers: `Element<'u, 'a, W>` chains settings onto a
widget being declared and places it when the statement ends; the placed widget
ends in a `Content` kind at a layout leaf, which paints and hashes itself for
damage. Hit-testing runs on the widget rects the build registered, with
`pointer_events_none`, decorations and per-link widgets steering what the
pointer reaches.
