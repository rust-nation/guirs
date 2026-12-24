# Context

Reference for `guirs::Context` and the context core: the state that survives between
frames, the frame pipeline, focus, settings, snapping and damage tracking. For the
widgets built through it, see [Widgets](widgets-basic.md).

## Overview

`Context` is the interface state kept between frames. It holds the theme, locale and
zoom the interface is shown with, the input written by the window layer, the layout
tree of the last pass, the scroll and focus state of every widget, and the paint
records used to find what changed since the previous frame. It needs no window:
tests drive it with an [`Offscreen`](https://docs.rs) target.

```rust
pub struct Context {
    pub input: Input,
    // all other fields are crate-private
}
```

`Context::new` creates it with a theme; `Context::frame` builds, lays out and draws
one frame and returns a `FrameOutput` for the window layer to apply. Widgets are
written against `Ui<'_>`, a view of the context handed to the app for the duration
of a pass:

```rust
pub struct Ui<'a> {
    pub(crate) ctx: &'a mut Context,
    pub(crate) renderer: &'a Renderer,
    // ...
}
```

`Ui` is the only way app code touches the context during a build. Every `Ui` method
reads or writes the `Context` behind it; when the app is done, the context drives
layout, focus resolution, snapping and damage on its own.

A frame runs up to four build passes (`MAX_PASSES`). A pass builds the tree from
`App::ui`, lays it out, then resolves what the pass asked for — focus requests,
reveals, scroll offsets — and marks itself *unsettled* if another pass is needed.
The frame ends when the interface is stable or the pass limit is reached.

### Submodules

| Module | Responsibility |
|---|---|
| `context::focus` | Keyboard focus: requests, Tab order, menus, reveal on focus, Escape closers |
| `context::settings` | Theme, appearance, text scale, locale, zoom, insets, keymap, waker, window state |
| `context::snap` | Scroll areas that come to rest on a child |
| `context::damage` | Render hints and partial redraw by comparing node paint between frames |
| `context::labels` | Wrapped labels kept from the last pass, shared by font and text |
| `context::touch` | Touch text selection: long press, drag handles, edit menu |
| `context::tests` | Tests of `Transition`, the easing used by animations |

The `pointer`, `text`, `glide` and `images` submodules cover pointer routing, text
editing, scroll momentum and bitmap caching; they have their own reference pages.

## Public API

### Construction and the frame

```rust
impl Context {
    pub fn new(theme: Theme) -> Context;
    pub fn frame<A: App>(&mut self, target: &mut Offscreen, app: &mut A) -> FrameOutput;
}
```

`frame` draws on an offscreen target; the window layer calls the crate-private
`draw` with the real renderer instead. Both run the same pipeline:

```rust
pub(crate) fn draw<A: App>(
    &mut self,
    renderer: &mut Renderer,
    app: &mut A,
    app_frame: bool,
) -> FrameOutput
```

`FrameOutput` is the result of a frame, which the window layer applies:

```rust
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct FrameOutput {
    pub drawn: bool,          // false when all buffers were busy: redraw at the next refresh
    pub repaint: bool,        // draw the next frame right away
    pub ime: bool,            // a text widget has focus: enable the input method
    pub ime_area: Option<Rect>,
    pub damaged: f32,         // damaged area in square logical pixels
    pub wake: Option<Instant>,
    pub cursor: CursorIcon,
    pub clipboard: Option<String>,
    pub clipboard_image: Option<ClipboardImage>,
    pub title: Option<String>,
    pub fullscreen: Option<bool>,
    pub always_on_top: Option<bool>,
    pub click_through: Option<bool>,
    pub window_position: Option<(f32, f32)>,
    pub window_size: Option<(f32, f32)>,
    pub minimize_window: bool,
    pub window_maximized: Option<bool>,
    pub focus_window: bool,
    pub attention: Option<Option<Attention>>,
    pub badge: Option<Option<String>>,
    pub window_menu: Option<(f32, f32)>,
    pub drag_window: bool,
    pub drag_out: Option<DragOut>,
    pub title_bar_double_click: bool,
    pub quit: bool,
    pub file_dialog: Option<(Id, FileDialog)>,
    pub open_windows: Vec<(Window, Options)>,
    pub close_window: bool,
    pub request_close: bool,
    pub hide_window: bool,
}
```

The only public field of `Context` besides its methods is `input`, which the host
writes before each frame:

```rust
pub input: Input
```

### Settings

Theme, appearance and text size:

```rust
pub fn theme(&self) -> &Theme;
pub fn set_theme(&mut self, theme: Theme);
pub fn set_themes(&mut self, light: Theme, dark: Theme);
pub fn appearance(&self) -> Appearance;
pub fn set_appearance(&mut self, appearance: Appearance);
pub fn set_system_dark(&mut self, dark: bool);
pub fn text_scale(&self) -> TextScale;
pub fn set_text_scale(&mut self, scale: TextScale);
pub fn set_system_text_scale(&mut self, scale: f32);
pub fn set_text_antialias(&mut self, antialias: TextAntialias);
```

`set_themes` keeps a light and a dark theme and `appearance` picks between them:
`Appearance::System` follows `set_system_dark`. `set_text_scale` scales the themes'
text (`TextScale::System` uses the platform's size from `set_system_text_scale`).
A theme change fades over twice the new theme's `motion` time when motion is on
and the frame was painted.

Locale, zoom and keymap:

```rust
pub fn locale(&self) -> Locale;
pub fn set_locale(&mut self, locale: Locale);
pub fn zoom(&self) -> f32;
pub fn set_zoom(&mut self, zoom: f32);
pub fn keymap(&self) -> &Keymap;
pub fn set_keymap(&mut self, keymap: Keymap);
```

`set_zoom` scales everything drawn, from 0.5 to 3 like the text sizes, and 1 when
not finite. Pointer positions in `Input` are in the zoomed interface's logical
pixels; a host divides its own by the zoom. `set_keymap` replaces the action
keymap; the keymap is shared between windows as an `Arc<Keymap>`.

Window and host state:

```rust
pub fn set_windows(&mut self, window: Window, open: &[Window]);
pub fn set_insets(&mut self, insets: Edges);
pub fn set_title_bar_insets(&mut self, insets: TitleBarInsets);
pub fn set_window_position(&mut self, position: Option<(f32, f32)>);
pub fn set_window_maximized(&mut self, maximized: bool);
pub fn set_window_focused(&mut self, focused: bool);
pub fn set_waker(&mut self, waker: Waker);
```

A host sets the insets (such as a safe area), the title-bar button positions, and
the window position, maximized and focused state; `Ui::window_position`,
`Ui::window_maximized` and `Ui::window_focused` read them back. `set_waker`
connects the redraw request of other threads to the event loop.

### Focus management

Focus lives in `Context` as `focus: Option<Id>`, with `focus_visible: bool` for
the keyboard-shown ring and `focus_requests: Vec<FocusRequest>` for programmatic
asks. The focus methods are crate-private; widgets reach them through `Ui`. The
signatures, as declared in `context/focus.rs`:

```rust
pub(crate) fn request_focus(&mut self, id: Id, keyboard: bool);
pub(crate) fn has_focus(&self, id: Id) -> bool;
pub(crate) fn wants_focus(&self, id: Id) -> bool;
pub(crate) fn focus_target(&self, id: Id) -> Option<(Id, u32)>;
pub(crate) fn request_widget_focus(&mut self, id: Id);
pub(crate) fn request_autofocus(&mut self, id: Id);
pub(crate) fn clear_focus(&mut self);
```

How the pieces fit:

- **Requests.** `request_widget_focus` validates the target against this pass's
  controls and applies it at once when it can; otherwise it queues a
  `FocusRequest` that `apply_focus_requests` resolves after layout. A request can
  wait behind a modal, and one for a widget not yet built retries the next pass.
- **Tab order.** `focusables: Vec<(Id, u32)>` lists the focusable widgets in
  declaration order; `tab_skipped: IdSet<Id>` holds those Tab passes over.
  `move_focus` cycles through reachable stops within the top modal, skipping
  invisible or clipped ones.
- **Parts.** A widget made of parts, as a combobox is, registers its Tab stops in
  `parts: Vec<(Id, Id)>`; `focus_parts` maps restored focus on the composite to
  its representative part.
- **Reveal.** When focus moves by keyboard, `reveal_focused` scrolls the enclosing
  scroll areas minimally to show the focused widget (`reveal_plan` computes the
  offsets, `reveal_rect` applies them). `reveal_widget(id)` does the same for a
  widget the app scrolls to.
- **Modals.** A dialog sets `modal: Option<u32>`, the backdrop node.
  `modal_floor` returns its layer, `contain_modal_focus` drops focus below it,
  and `apply_entry_focus` commits the dialog's entry focus only while its dialog
  still owns the keyboard.
- **Escape.** A popup calls `escape_closes(closer)` to register itself as closable
  and claim Escape; only the topmost closable popup of the previous pass
  (`escape_target`) gets the key. `register_closer`, `register_closer_at`,
  `has_closer` and `is_top_closer` support this.
- **Claimed keys.** `claim_keys(keys)` marks keys as handled so that
  `Ui::key_pressed` no longer reports them; `key_claimed` and
  `shortcut_claimed` ask.

Focus state is dropped per pass where needed: a press that no widget claimed
clears `focus`, and a widget that reported the keyboard last pass but not this
one is told it lost it (`focus_holders` / `focus_held`).

### Snapping

A scroll area declared with a snap alignment (`Container::snap_start` and
siblings) comes to rest on a child. The areas and their alignment are collected
in `snaps: Vec<(Id, Align)>` during the build; `context/snap.rs` settles them
after layout:

```rust
pub(super) fn settle_snaps(&mut self);
fn snap_target(&self, id: Id, node: u32, horizontal: bool, align: Align, state: &ScrollState, near: f32) -> f32;
```

`settle_snaps` moves each snapping area that input left at rest to its nearest
snap point, gliding there unless motion is off. An area still scrolled by input,
momentum or its scrollbar waits. `snap_target` finds the offset nearest `near`
where the `align` part of a child — or of a row of a virtual list — meets the
same part of the area; the start and end of the content count too, so that an
area already at an end stays. A wheel or trackpad must not have scrolled the
area for 150 ms (`QUIET`) before it snaps, and a snap only happens after input
moved the area (`ScrollState::moved_at` vs `settled_at`), so code scrolling or
new content never triggers one.

### Damage tracking

`context/damage.rs` finds what changed between frames by comparing what each
node paints. Three steps run per frame, after the passes settle:

1. `declare_hints(&mut self, renderer: &mut Renderer)` — declares the rects the
   background fill covers (opaque plain backgrounds, up to `BASE_LIMIT` of them)
   so the renderer skips them.
2. `declare_damage(&mut self, renderer: &mut Renderer) -> f32` — hashes what
   each node paints into a `Paint` record (its ink rect, where it draws, and a
   hash of its look and position), compares with the previous frame's records,
   and declares the changed rects to the renderer. It returns the damaged area
   in square logical pixels. A theme, window size or scale change redraws
   everything.
3. Scroll copying — `moved_area` finds the one scroll area whose content alone
   moved, by whole physical pixels, when copying its pixels is right and pays:
   nothing is drawn over it, only plain backgrounds behind it, and its shadows
   cost more to draw again than to copy (`SHADOW_COST`). `declare_moved` then
   asks the renderer to scroll that region instead of repainting it.

Scroll offsets are rounded to whole physical pixels before drawing
(`scroll_px(offset, scale)`), so scrolled content moves by whole pixels and can
be copied rather than drawn again. Non-base paint rects are capped at
`NON_BASE_LIMIT` (512); beyond that they collapse into a union bound. Antialiasing
reaches 2 pixels past text (`text_pad`), which `reach` folds into each node's ink.

### Kept state

The context caches per-widget state between passes, keyed by `Id` and dropped
when the widget stops declaring itself:

- `scroll: IdMap<Id, ScrollState>` — offset, viewport and extent of each scroll
  area, with `metrics()`, `at_end()`, `overflows()`, `room(delta)` and `shift(by)`.
- `labels: labels::Labels` — wrapped labels measured and broken into lines in the
  last pass, shared by font and text (`widths(font, text, measure)`,
  `lines(font, text, (width, clamp), wrap)`).
- `touch: touch::TouchSelection` — the owner, ends and handles of a touch text
  selection, with `touch_begin` / `touch_end_pass` driving it per frame.
- `anims: IdMap<(Id, u8), (Transition, u64)>` — transitions eased by
  `animate`, `animate_with`, `animate_length`, `hold_length` and `fade`.
- `histories`, `carets`, `wraps`, `edits` — text editing state of inputs.

Reused buffers keep a settled interface allocation-free: the tree, element and
string buffers are cleared and refilled each pass instead of reallocated.

## Usage

Driving a frame from tests or a custom host:

```rust
use guirs::{App, Context, Offscreen, Theme, Ui};

struct Counter(u32);

impl App for Counter {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if ui.button("Add one").clicked() {
            self.0 += 1;
        }
    }
}

let mut target = Offscreen::new(200.0, 100.0, 1.0)?;
let mut ctx = Context::new(Theme::light());
let mut app = Counter(0);
ctx.frame(&mut target, &mut app);

// Press on the button, then release.
ctx.input.pointer = Some((10.0, 10.0));
ctx.input.pressed = true;
ctx.frame(&mut target, &mut app);
ctx.input.released = true;
ctx.frame(&mut target, &mut app);
assert_eq!(app.0, 1);
```

Setting appearance and text size for a window host:

```rust
use guirs::{Appearance, Context, TextScale, Theme};

let mut ctx = Context::new(Theme::light());
ctx.set_themes(Theme::light(), Theme::dark());
ctx.set_appearance(Appearance::System);
ctx.set_text_scale(TextScale::Fixed(1.5));
ctx.set_zoom(1.25);
```

Apps read the resolved theme through `Ui` (`ui.theme()`), never from the context
directly; during a build, a scoped theme replaces what the context reports.

## Notes

- `Context` is not `Send` or `Sync`; it is owned by one window's event loop.
  Other threads request a redraw through the `Waker` set with `set_waker`.
- `frame` returns `drawn: false` when all buffers were busy; redraw at the next
  refresh rather than spinning.
- A frame is capped at `MAX_PASSES` (4). If it is still unsettled then, the
  frame repaints, and with `GUIRS_TRACE` set a note is printed to stderr.
- `set_theme` applies to both appearances; use `set_themes` to give light and
  dark different colors, and `Theme::with_text_scale` semantics apply to the
  themes kept: their text scale is reset to 1.0 and re-scaled by the text size
  setting.
- Focus requests from the app are validated against the pass's controls, so a
  request naming a widget that no longer exists is dropped rather than stealing
  focus from whatever has it.
- Damage is only computed when a frame was actually drawn: `keep_paints` swaps
  the current paint records into the previous-frame slot, so a frame that drew
  nothing leaves the comparison base untouched.

## Where to go next

- [Widgets](widgets-basic.md) — writing the widgets that build through `Ui`.
- The `pointer`, `text`, `glide` and `images` context submodules — pointer
  routing, text editing, scroll momentum and bitmap caching.
- `guirs-render` — the `Renderer` API that `FrameOutput` and the damage
  declarations feed.
- The integration tests under `tests/integration/` (notably `focus.rs`) for
  worked examples of focus, reveal and modal behavior.

---

`guirs::Context` holds everything that survives between frames: settings, input,
scroll, focus and paint records. `Context::frame` runs the build–layout–damage
pipeline up to four passes and returns a `FrameOutput` for the window layer;
focus, snapping and damage resolve themselves after layout, without app code.
