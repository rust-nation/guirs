# Layout, wrapping, inertia and motion

English

Reference for how GUIRS arranges content and animates it: the flex layout
engine behind every container, floating placement (`Place`, `Side`), text
wrapping, inertial scrolling, and the animation helpers (`Motion`, `Easing`,
`Ui::animate`).

The public surface lives in `guirs/src/motion.rs` (re-exported as
`guirs::Motion` and `guirs::Easing`) and in `guirs/src/layout.rs` (re-exported
as `guirs::Place` and `guirs::Side`); builder methods live on
[`Style`](context.md) and `Ui` in `guirs/src/ui.rs` and
`guirs/src/ui/container.rs`. The layout tree itself (`guirs/src/layout.rs`),
the line-breaking engine (`guirs/src/wrap.rs`, `guirs/src/wrap/breaks.rs`) and
the scroll physics (`guirs/src/inertia.rs`) are private modules: applications
use them through containers, text widgets and scroll areas, never directly.
All signatures below are taken from the source.

## Overview

Layout is a single-pass flex algorithm run over a node tree that `Ui` builds
while the interface is declared. Each frame:

1. **Declare** — widget code calls `Ui` methods, which append `Node`s to a
   `Tree` in preorder (subtrees are contiguous) and reuse the buffers from the
   previous frame.
2. **Fit widths** — the tree walks bottom-up, computing each node's content
   width from its children (or its leaf content size). Text leaves report a
   width and a minimum width so they can shrink later.
3. **Wrap and fit heights** — widths are known first, so text is wrapped to
   them and heights come back; then the same fit pass runs on the Y axis.
4. **Grow** — a top-down pass gives `Sizing::Percent` children their fraction
   and growing children a share of the remaining space, by weight.
5. **Place** — a top-down pass assigns every node a `Rect`, honoring
   alignment, gaps, margins, scroll offsets, floating layers and pinned
   nodes.

Text wrapping breaks lines where the Unicode line breaking algorithm allows
(`guirs/src/wrap/breaks.rs`) and at `\n`. Unbreakable runs wider than the line
are split by grapheme, trailing spaces take no width, and full-width
punctuation squeezed across a seam is measured squeezed.

Inertia scrolling (`guirs/src/inertia.rs`) drives the two gestures a scroll
area answers on its own: a fling after a touch drag, which decays
exponentially, and the glide of a mouse wheel's notches, which eases out over
a fixed time and merges runs of notches into one continuous glide.

Motion (`guirs/src/motion.rs`) is the duration-and-curve pair that
`Ui::animate_with` applies to a value moving toward a target.

## Public API

### Floating placement — `guirs::Place`, `guirs::Side`

```rust
pub enum Place {
    /// 4 logical pixels below the rectangle, left-aligned; above it if only
    /// that side has room.
    Below(Rect),
    /// 4 logical pixels from `side` of `anchor`, on the opposite side if only
    /// that one has room. Along that side it starts where the rectangle
    /// starts, is centered on it or ends where it ends, as `align` is
    /// `Align::Start`, `Align::Center` or `Align::End`.
    Anchored { anchor: Rect, side: Side, align: Align },
    /// Top left at `(x, y)`, in window logical pixels.
    At(f32, f32),
    /// In the middle of the window.
    Center,
    /// Filling the window.
    Fill,
    /// Against `side` of the window, with no gap, starting at the window's
    /// top or left.
    Edge(Side),
}

pub enum Side {
    Top,
    Right,
    Bottom, // the default
    Left,
}
```

`Place` positions an overlay declared with `Ui` container methods
(`guirs/src/ui/container.rs`):

```rust
pub fn overlay(&mut self, place: Place) -> Container<'_, 'a>
pub fn overlay_for(&mut self, anchor: &Response, place: Place) -> Container<'_, 'a>
```

A float is kept inside the window with a gap of 4 logical pixels on each side;
`Place::At`, `Place::Center`, `Place::Fill` and `Place::Edge` are moved by the
container's `Style::offset` afterwards. `overlay_for` additionally keeps the
layer under `anchor`'s widget id, so a widget that moves or changes size
rebuilds the overlay in that frame.

### Row wrapping and grids — `Style` builders

A wrapping row is any `Direction::Row` with `wrap` set. Constructors:

```rust
impl Ui<'_, '_> {                       // guirs/src/ui/container.rs
    pub fn row(&mut self) -> Container<'_, 'a>;              // non-wrapping
    pub fn column(&mut self) -> Container<'_, 'a>;
    pub fn stack(&mut self) -> Container<'_, 'a>;
    pub fn flow(&mut self) -> Container<'_, 'a>;             // wraps when full
    pub fn grid(&mut self, column_min: impl Length) -> Container<'_, 'a>;
    pub fn grid_cols(&mut self, columns: u32) -> Container<'_, 'a>;
}

impl Style {                            // guirs/src/style.rs
    pub fn row() -> Style;
    pub fn column() -> Style;
    pub fn stack() -> Style;
    pub fn grid_cols(columns: u32) -> Style;   // `columns` equal, full-width
    pub fn grid(column_min: impl Length) -> Style; // as many as fit, >= column_min
    pub fn flex_wrap(mut self) -> Style;       // sets wrap
    pub fn flex_nowrap(mut self) -> Style;     // clears wrap
    pub fn col_span(mut self, columns: u32) -> Style; // grid columns to span
}
```

Grid columns are equal and either fixed in number (`grid_cols`) or as many as
fit at `column_min` (`grid`). A child spans several with `col_span`; the line
breaks before it when it would run past the last column. In a non-grid
wrapping row, children keep their own widths and growing ones share each
line's free space; a child with `absolute()` also ends the line before it.

When a row is too narrow for its content even after wrapping,
`Style::layout_priority` controls which shrinkable children give way first:

```rust
pub fn layout_priority(mut self, priority: f32) -> Style
```

Lower priority shrinks first; within one level, children shrink in proportion
to their slack. Related settings on `Style`:

```rust
pub fn absolute(mut self) -> Style                    // out of flow
pub fn offset(mut self, x: impl Length, y: impl Length) -> Style
pub fn aspect_ratio(mut self, ratio: f32) -> Style    // with Sizing::Fit
```

### Animation — `guirs::Motion`, `guirs::Easing`

```rust
#[non_exhaustive]
pub struct Motion {
    /// Seconds for a change across the whole range, 0 to 1. 0 jumps to the
    /// target.
    pub seconds: f32,
    /// Curve.
    pub easing: Easing,
}

impl Motion {
    pub fn new(seconds: f32) -> Motion;                  // EaseOut
    pub fn linear(self) -> Motion;
    pub fn ease_in(self) -> Motion;
    pub fn ease_out(self) -> Motion;                     // the default
    pub fn ease_in_out(self) -> Motion;
    pub fn cubic_bezier(self, x1: f32, y1: f32, x2: f32, y2: f32) -> Motion;
    pub fn easing(mut self, easing: Easing) -> Motion;
}

#[non_exhaustive]
pub enum Easing {
    Linear,
    EaseIn,                            // t²
    EaseOut,                           // 1 - (1 - t)²
    EaseInOut,                         // EaseIn for the first half, EaseOut after
    CubicBezier(f32, f32, f32, f32),   // control points (x1, y1), (x2, y2)
}

impl Easing {
    /// Share of the way covered at `t`, the share of the time (0–1).
    pub fn at(self, t: f32) -> f32;
}
```

The presets are quadratic. `Easing::CubicBezier` clamps its x controls into
0–1; a y outside that range overshoots. `Motion` and `Easing` are `Copy` and
`PartialEq`; both are `#[non_exhaustive]`, so match on them with a wildcard.

The `Ui` entry points (`guirs/src/ui.rs`):

```rust
pub fn animate(&mut self, key: impl Hash, target: f32) -> f32
pub fn animate_with(&mut self, key: impl Hash, target: f32, motion: Motion) -> f32
```

Both return a value easing toward `target` (0–1) for `key`, one slot per key,
and request redraws until it arrives. `animate` uses the theme's motion
duration; `animate_with` takes its own `Motion`, scaled so that a change
across the whole range takes `motion.seconds` and a shorter one takes less. A
theme with `motion` 0 turns both off. The theme field (`guirs/src/theme.rs`):

```rust
pub motion: f32,   // seconds, default 0.12
```

### Scroll areas

Scroll areas own their inertia; applications steer them through
`Context` (`guirs/src/ui/scroll.rs`):

```rust
pub struct ScrollMetrics {
    pub offset: f32,
    pub viewport: f32,
    pub extent: f32,
}

impl ScrollMetrics {
    pub fn max_offset(self) -> f32;
    pub fn progress(self) -> f32;   // 0 at the start, 1 at the end
}

impl Context<'_> {
    pub fn is_scrolled_to_end(&self, area: &Response) -> bool;
    pub fn scroll_to_end(&mut self, area: &Response);
    pub fn scroll_offset(&self, area: &Response) -> f32;
    pub fn scroll_offset_x(&self, area: &Response) -> f32;
    pub fn scroll_metrics(&self, area: &Response) -> Option<ScrollMetrics>;
    pub fn scroll_viewport(&mut self, area: &Response) -> Option<Rect>;
    pub fn scroll_metrics_x(&self, area: &Response) -> Option<ScrollMetrics>;
    pub fn set_scroll_offset(&mut self, area: &Response, offset: impl Length);
    pub fn set_scroll_offset_x(&mut self, area: &Response, offset: impl Length);
}
```

`Ui::scroll_into_view(&mut self, response: &Response)` scrolls the nearest
area so `response` shows. Code that scrolls an area to a row may make it
glide there instead of jumping; the glide runs through the same engine as a
wheel.

## Usage

```rust
use guirs::{Motion, Place};

// A wrapping row of chips, as wide as fits.
ui.flow().gap(4).children(|ui| {
    for tag in ["Design", "Build", "Test", "Release"] {
        ui.button(tag).outline().small();
    }
});

// A responsive grid: as many 160-px columns as fit.
ui.grid(160).gap(16).children(|ui| {
    for item in items {
        ui.card().children(|ui| ui.text(item));
    }
});

// A float below a button, fading in and out.
let more = ui.button("More").response();
let shown = ui.animate("menu", if open { 1.0 } else { 0.0 });
if shown > 0.0 {
    ui.overlay(Place::Below(more.rect())).style(
        guirs::Style::column().p(8).bg_surface().opacity(shown),
    ).children(|ui| {
        ui.text("Shown below the button");
    });
}

// A slide with its own duration and curve.
let slide = Motion::new(0.18).cubic_bezier(0.2, 0.0, 0.0, 1.0);
let t = ui.animate_with("panel", if open { 1.0 } else { 0.0 }, slide);
ui.canvas(200.0, 8.0).paint(move |p| {
    let accent = p.theme().accent;
    p.rect(guirs::Rect::new(0.0, 0.0, 200.0 * t, 8.0), accent);
});
```

## Notes

**Layout.** The tree stores nodes in preorder, so a subtree is a contiguous
slice; buffers are reused across frames. Widths are laid out before heights so
that text can be wrapped to the width it was given and report its height back.
Space distribution runs top-down: percent children take their fraction, then
growing children share the rest by weight — minimum wins over maximum, and a
round freezes only the children below minimum if the total violation is
positive, else only those above maximum. Overflow is then shrunk away from
shrinkable, content-width children, lowest `layout_priority` first, in
proportion to slack.

A wrapping row (`Direction::Row` with `wrap`) breaks its children into lines
and sizes widths within each line, redistributing space freed by capped
children; on the cross axis, children with `Sizing::Grow` or `Align::Stretch`
stretch to their line's height. A `Direction::Stack` has no main axis: both
axes align like a cross axis, and `justify_self` stands in for `align_self`
across.

Out-of-flow children take no space in their parent: floats (`Place`), pinned
nodes (used by the table's frozen rows and columns) and `absolute()` nodes.
Absolute nodes size themselves from their own insets against the parent's
padded box.

Scroll offsets are applied at placement time in whole physical-pixel blocks
(`SCROLL_BLOCK`, 65536): a scrolled node's coordinates stay as if nothing
scrolled plus a small shift, so scrolled content covers the same pixels at any
scale and can be copied.

**Wrapping.** `guirs/src/wrap.rs` works without allocation: it passes byte
ranges of each line to a callback, never building strings. Measurement goes
through the `Measure` trait (`fn width(&mut self, text: &str, range:
Range<usize>) -> f32`, plus `glued` and `whole_line`), so tracked text
(letter spacing) measures whole candidate lines as they will be drawn, and
rich text measures each styled run. An unbreakable unit wider than the line is
split at a grapheme boundary; full-width punctuation squeezed across a seam is
measured by its joined width. `clamp_lines` cuts the last line to leave room
for the `…` ellipsis; editable inputs keep each line's trailing spaces so a
caret, selection and input-method text can sit among them. `Wrapped::rewrap`
caches the previous text, width, font size and font revision and rewraps only
the paragraphs an edit touches.

Line advance is 1.5 × the font size, at least the line height; `LineBox`
carries the line height, the advance and the glyph height, with glyphs
centered in the line.

**Inertia.** A drag keeps 8 samples of (time, total distance); the release
speed is distance over time within a 0.1-second horizon, and 0 if the finger
rested 0.04 seconds before lifting. A fling starts at 50 px/s or faster (capped
at 8000) and keeps 0.998 of its speed per millisecond; it stops below 50 px/s.
A wheel notch glides over 0.125 s with a quintic ease-out that never
overshoots. Notches the same way while a glide runs extend it, and one within
0.4 s of the last after the glide stopped resumes slowly, so runs of notches
scroll at an even pace. `Inertia::catch` stops a fling on a new press and
returns whether it did, so the press is not counted as a click; flings aimed
at a snap point are retargeted with `Inertia::aim` and stop on it.

None of the constants above are public; they are the values the physics uses,
documented so behavior can be predicted, not configured.

**Motion.** `Ui::animate` and `Ui::animate_with` interpolate a value toward a
target between frames, one slot per key, and keep redrawing until it arrives.
Widgets that animate their own geometry (accordion and collapsible sections,
for instance) use the same engine; the theme's `motion` field scales or
disables all of them.

## Where to go next

- [Application lifecycle](app.md) — where `App::ui` runs and frames come from.
- [Context](context.md) — the `Style` builders, `Sizing`, `Align` and
  `Length` that layout consumes, and the scroll and animation state on
  `Context`.
- [Custom widgets](widgets-advanced.md) — declaring containers and overlays in your
  own widgets.
- Layout guide — arranging an interface in practice, once
  written.
- `knowledge/modules/src-layout.md`, `src-wrap.md`, `src-inertia.md`,
  `src-motion.md`, `src-edit.md` — the archeology-doc notes for these modules.

---

Layout fits the node tree bottom-up, distributes space top-down and places
it, honoring floats, pins, scroll offsets and wrapping rows. Text wraps
through a private allocation-free line breaker, scroll areas fling and glide
through a private inertia engine, and applications animate with `Motion` and
`Easing` through `Ui::animate`/`Ui::animate_with`; the public surface is
`Place`, `Side`, `Motion`, `Easing` and the builder methods on `Ui` and
`Style`.
