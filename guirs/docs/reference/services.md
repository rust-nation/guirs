# Cross-cutting services

English

Reference for the services that cut across widgets: the rich text model,
the clipboard, dragging content out of the window, the text editing engine,
raw input, painting, offscreen rendering and native file dialogs.

All signatures below are taken from the source in `guirs/src/rich.rs`,
`clipboard.rs`, `drag_out.rs`, `edit.rs`, `input.rs`, `paint.rs`,
`offscreen.rs`, `file_dialog.rs`, and their public faces in `ui/rich_text.rs`,
`ui/canvas.rs`, `ui/painter.rs`, `ui/drag.rs` and `ui.rs`.

## Overview

Widgets are declarations; these modules are what they are made of. Each one
holds a model the framework owns and exposes a small public surface the
application reads and writes:

| Service | Model (mostly crate-internal) | Public surface |
|---|---|---|
| Rich text | `Run`, `Piece`, `Laid`, `paint` in `rich.rs` | `Ui::rich_text`, `RichTextUi`, `TextRun` |
| Clipboard | PNG/DIB codecs in `clipboard.rs` | `ClipboardImage`, `Ui::copy_text`, `Ui::clipboard_text`, `Ui::copy_image`, `Ui::clipboard_image` |
| Drag out | `DragImage`, `Chip` in `drag_out.rs` | `DragOut`, `DragEnd`, `Ui::drag_out` |
| Text editing | `Cursor`, `Affinity`, `History` in `edit.rs` | editing keys through `Input`, `Ime` |
| Raw input | `KeySet`, order of arrival | `Key`, `KeyCode`, `Mods`, `Shortcut`, `Pinch`, `Input`, `CursorIcon` |
| Painting | `Ink`, `paint` in `paint.rs` | `Ui::canvas`, `Painter`, `Ui::custom_area`, `App::paint` |
| Offscreen | the renderer target | `Offscreen`, `Context::frame` |
| File dialogs | dialog request state | `FileDialog`, `FileDialogKind`, `FileFilter`, `FileDialogOutcome` |

Two of these pages overlap: [Context input state](context-input.md) describes
how `Context` *routes* the input of a frame to widgets; this page describes
the *input model* itself — the types a host fills in and an application
reads.

## Rich text

### The model

A rich paragraph is a list of runs stored end to end in the context's string
arena. Every run has one style, and all runs of a paragraph share one font
size, so every line has the same height and advance. The model in
`guirs/src/rich.rs` is crate-internal; applications declare runs through
`Ui::rich_text`, below.

```rust
pub(crate) enum RunKind { Text, Code, Link, Tag }

pub(crate) struct Run {
    pub(crate) text: (u32, u32),            // bytes in `Context::strings`
    pub(crate) kind: RunKind,
    pub(crate) weight: Option<FontWeight>,  // `None` takes the paragraph's
    pub(crate) italic: Option<bool>,
    pub(crate) mono: bool,
    pub(crate) color: Option<Color>,
    pub(crate) background: Option<Color>,
    pub(crate) underline: bool,
    pub(crate) line_through: bool,
    pub(crate) tabular_nums: Option<bool>,
    pub(crate) hover: f32,                  // pointer over a link or tag, 0–1
    pub(crate) pressed: bool,
    pub(crate) ring: f32,                   // focus ring strength, 0–1
    pub(crate) look: Look,                  // resolved when the paragraph is placed
}
```

`Look` is what is actually drawn, resolved from the run's settings, the
paragraph and the theme when the widget is placed:

```rust
pub(crate) struct Look {
    pub(crate) font: Font,
    pub(crate) color: Color,
    pub(crate) background: Option<Color>,
    pub(crate) pad: f32,        // room on each side, inside the background
    pub(crate) radius: f32,
    pub(crate) underline: f32,  // strength, 0–1
    pub(crate) line_through: bool,
}
```

How a paragraph becomes pixels, in `rich.rs`:

| Type or function | Role |
|---|---|
| `RunWidths<'r>` | Implements `Measure` for `crate::wrap`: measures ranges of the paragraph across runs, adding each run's `look.pad` where it starts or ends, and stepping tabs to their tab stop in the paragraph's font. `glued(at)` reports whether a `Tag` run keeps the position from breaking. |
| `Line::lay_out((a, b), dir, row, order, pieces) -> f32` | Lays out one line: cuts it into `Piece`s, one per run it crosses and direction it runs in, in visual order (bidi clusters when the text has right-to-left characters, tab-separated segments otherwise), and returns the width. |
| `Piece` | A run's part of a line, shaped and drawn on its own: its bytes, run index, row, `x`/`w` from the content left, `rtl`, and the padding drawn on each side. `span()` returns the text with its padding; `tab_x(at)` places a tab against its stop. |
| `Laid<'c>` | A laid-out paragraph, for mapping between bytes and window positions. `offset(fonts, (x, y)) -> usize` returns the nearest byte position to a window point; `point(fonts, pos, end) -> (f32, f32, f32)` returns the window x and the line top and bottom of a byte position, with `end` choosing the earlier line at a line break. |
| `paint(frame, p, content, inner, clip)` | Draws the pieces: backgrounds and selection bands first, then text with underlines and line-through, then focus rings, then the ellipsis of a truncated paragraph. |

`first_top(inner, lines, line)` returns where the first line sits: a
single line is centered in the content box, as plain text is.

### The public surface: `Ui::rich_text`

```rust
pub fn rich_text<K>(
    &mut self,
    build: impl FnOnce(&mut RichTextUi<'_, 'a, K>),
) -> Element<'_, 'a, RichText<K>>;
```

`K` is the type of the key a link or tag reports when clicked; a paragraph
without any still names `K`, as `rich_text::<()>`. `RichTextUi` declares the
runs in order — they follow one another with nothing between, so spaces go
in the run text:

| Method | Signature | Run |
| --- | --- | --- |
| `text` | `fn(&mut self, text: impl Display) -> TextRun<'_>` | In the paragraph's style; may hold `\n`. |
| `bold` | `fn(&mut self, text: impl Display) -> TextRun<'_>` | Weight 700. |
| `italic` | `fn(&mut self, text: impl Display) -> TextRun<'_>` | Italic. |
| `code` | `fn(&mut self, text: impl Display) -> TextRun<'_>` | Monospaced on the muted background, with room on each side. |
| `link` | `fn(&mut self, text: impl Display, key: K) -> TextRun<'_>` | Accent color, underlined under the pointer, reports `key` when clicked; may wrap across lines. |
| `tag` | `fn(&mut self, text: impl Display, key: K) -> TextRun<'_>` | A pill in the neutral badge look, kept on one line; reports `key` when clicked. |

`TextRun` chains settings onto a run: `font_weight(FontWeight)`,
`font_bold()`, `italic()`, `not_italic()`, `mono()`, `text_color(Color)`,
`muted()`, `underline()`, `line_through()`, `bg(Color)` and
`tabular_nums(bool)` — each `fn(self) -> Self` except `font_weight`,
`text_color` and `tabular_nums`, which take the value.

Builder methods on `Element<'_, '_, RichText<K>>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `text_size` | `fn(self, size: impl Length) -> Self` | The size of every run. |
| `text_sm` | `fn(self) -> Self` | The theme's small size. |
| `line_height` | `fn(self, height: impl Length) -> Self` | The height of each line, glyphs centered. |
| `tabular_nums` | `fn(self, tabular: bool) -> Self` | One-width digits for runs without their own setting. |
| `text_color` | `fn(self, color: Color) -> Self` | The color of runs without their own. |
| `muted` | `fn(self) -> Self` | The secondary text color for runs without their own. |
| `text_align` | `fn(self, align: Align) -> Self` | Start (default), center or end, per line. |
| `selectable` | `fn(self) -> Self` | Select across the runs, copy as plain text; a press on a link or tag clicks it instead. |
| `truncate` | `fn(self) -> Self` | One line, shortened with an ellipsis. |
| `line_clamp` | `fn(self, lines: u32) -> Self` | At most `lines` lines, the last with an ellipsis. |
| `w` / `w_fill` | `fn(self, width: impl Into<Sizing>) -> Self` / `fn(self) -> Self` | The width. |

Placing returns the key of the link or tag activated this frame:

```rust
pub fn clicked_key(self) -> Option<K>;
pub fn middle_clicked_key(self) -> Option<K>;          // no focus taken
pub fn key_with_response(self) -> (Option<K>, Response);
```

Links and tags are reached with Tab and activated with Enter or Space, like
buttons; a screen reader sees them as links named by their text.

## Clipboard

`guirs/src/clipboard.rs` moves images to and from the system clipboard as
PNG, whatever form the system keeps them in (Windows keeps device-independent
bitmaps, decoded and re-encoded here). Text never appears in this module: it
goes straight through the platform layer.

```rust
pub struct ClipboardImage { /* width, height, png */ }

impl ClipboardImage {
    pub fn size(&self) -> (u32, u32);
    pub fn png(&self) -> &[u8];
    pub fn into_png(self) -> Vec<u8>;
    pub fn from_png(png: impl Into<Vec<u8>>) -> Option<ClipboardImage>;
    pub fn from_bitmap(bitmap: &Bitmap) -> Option<ClipboardImage>;
}
```

- `from_png` accepts a PNG file of a nonempty image; `None` for anything
  else, and bytes after the image's end are dropped.
- `from_bitmap` encodes a `Bitmap`'s RGBA pixels as PNG.
- Reads are capped at 256 MB decoded.

The `Ui` methods, defined in `guirs/src/ui.rs`:

```rust
pub fn copy_text(&mut self, text: impl Display);
pub fn copy_image(&mut self, image: ClipboardImage);
pub fn clipboard_text(&self) -> Option<String>;
pub fn clipboard_image(&self) -> Option<ClipboardImage>;
```

- Writes take effect after the frame; a read earlier in the same frame still
  sees what was written, though.
- Read the clipboard when the user asks — a Paste button, or
  `Response::pasted` — not every frame: the system can take a moment to
  answer (up to half a second on Linux), and iOS asks the user for permission
  when the content comes from another app.
- Text newlines are `\n`. Images are read on Windows, macOS, iOS and Linux
  (the X11 clipboard); Android and the web keep the clipboard as it is, and on
  the web only text the application copied itself is returned.

## Drag out

`guirs/src/drag_out.rs` lets the user drag text or files out of the window
onto another program.

```rust
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DragOut { /* text: Option<String>, files: Vec<PathBuf> */ }

impl DragOut {
    pub fn text(text: impl Into<String>) -> DragOut;
    pub fn files<P: Into<PathBuf>>(paths: impl IntoIterator<Item = P>) -> DragOut;
    pub fn as_text(&self) -> Option<&str>;
    pub fn as_files(&self) -> &[PathBuf];
    pub fn is_empty(&self) -> bool;
    pub fn label(&self) -> String;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DragEnd {
    /// A program took a copy of what was dragged.
    Dropped,
    /// It was released where nothing takes it, or cancelled.
    Cancelled,
}
```

`label()` is the line shown beside the pointer while the drag is on: the file
name, `N files`, or the first nonempty line of the text. `is_empty()` drags
never start.

The widget side, in `guirs/src/ui/drag.rs`:

```rust
pub fn drag_out(
    &mut self,
    response: &Response,
    payload: impl FnOnce() -> DragOut,
) -> Option<DragEnd>;
```

A drag starts as an ordinary drag from the widget — a few pixels of a mouse,
or any move after a finger's long press — and the system then takes it over
until release. `payload` is called once, as the drag starts. The return is
`Some(end)` on the frame after the drag ends; dropping back onto this window
arrives through `Ui::dropped_text` and `Ui::dropped_files`. Programs get a
copy, so the application keeps what it has. On Windows and macOS only:
elsewhere the drag ends at once as `DragEnd::Cancelled`. The picture shown
beside the pointer is drawn by the window's own renderer, with the app's
theme and fonts, so it looks as the app does (`drag_image`, crate-internal).

## Text editing

`guirs/src/edit.rs` is the editing engine of every editable text: grapheme
movement, word movement and the undo history. It is crate-internal; text
inputs drive it, and canvases that take text read the same keys through
`Input`.

```rust
pub(crate) enum Affinity { Before, After }   // where a bidi-boundary caret sits

pub(crate) struct Cursor {
    pub(crate) caret: usize,      // byte index; movement and typing happen here
    pub(crate) anchor: usize,     // the other end of the selection
    pub(crate) affinity: Affinity,
}
```

`Cursor::at(pos)` collapses to a caret, `span(anchor, caret)` selects,
`all(text)` selects everything with the caret at the end; `selection()`
returns the ordered range, `move_to(pos, extend)` moves with or without
keeping the anchor, and `clamp(text)` fits both ends to char boundaries after
the text was replaced from outside.

Deletion and word movement are free functions over `&str`:

```rust
pub(crate) fn backward(text: &str, cursor: Cursor) -> Range<usize>; // Backspace
pub(crate) fn forward(text: &str, cursor: Cursor) -> Range<usize>;  // Delete
pub(crate) fn prev_grapheme(text: &str, pos: usize) -> usize;
pub(crate) fn next_grapheme(text: &str, pos: usize) -> usize;
pub(crate) fn prev_word(text: &str, pos: usize) -> usize;   // skips punctuation
pub(crate) fn next_word(text: &str, pos: usize) -> usize;
pub(crate) fn word_at(text: &str, pos: usize) -> Range<usize>; // double click
```

`History` records undoable changes, each holding only the text it changed
(`removed` replaced by `inserted` at byte `at`, with the cursors before and
after):

```rust
pub(crate) fn replace(
    &mut self, text: &mut String, cursor: &mut Cursor,
    range: Range<usize>, insert: &str, join: Join, now: Instant,
);
pub(crate) fn undo(&mut self, text: &mut String, cursor: &mut Cursor) -> bool;
pub(crate) fn redo(&mut self, text: &mut String, cursor: &mut Cursor) -> bool;
```

`Join` decides how an edit merges with the previous step: `Typing` joins
typing, `Deleting` joins Backspace and Delete, and `Never` (a paste, a cut,
a whole replacement) stands alone. Adjacent edits of one kind within one
second undo as one step. The history keeps 100 steps, capped at 16 MB of
recorded text, oldest first, and forgets everything when the text is no
longer as it left it — the application replaced it.

The public side of editing, for canvases and custom areas that draw their own
text, is `Ime`, returned by `Ui::ime_on(&response) -> Option<Ime<'_>>` (and
`Painter::ime()` while drawing):

```rust
impl Ime<'_> {
    pub fn text(&self) -> &str;                       // typed, pasted, committed
    pub fn pasted(&self) -> bool;                     // paste key this frame
    pub fn preedit(&self) -> &str;                    // composing text, not committed
    pub fn preedit_cursor(&self) -> Option<Range<usize>>; // IME cursor in `preedit`
}
```

The widget tells the input method where the caret is with
`Ui::set_ime_caret(&response, rect)` or `Painter::ime_caret(rect)`, in the
widget's own coordinates, so the candidate window opens next to it.

## Raw input

`guirs/src/input.rs` holds what a window delivered this frame: pointer,
wheel, keys, text and input-method state, and drops and drags across the
window border. `Input` is `#[non_exhaustive]` and cleared at the end of every
frame; its fields are listed in full in [Context input
state](context-input.md). The types:

```rust
#[non_exhaustive]
pub enum Key { Backspace, Delete, Insert, Left, Right, Up, Down,
    WordLeft, WordRight, SelectAll, Copy, Cut, Undo, Redo, Home, End,
    Enter, Tab, Space, Escape, PageUp, PageDown, F1, /* … */ F12 }

#[non_exhaustive]
pub enum CursorIcon { Default, Pointer, Text, VerticalText, Grab, Grabbing,
    ResizeHorizontal, ResizeVertical, ResizeNwse, ResizeNesw, ResizeColumn,
    ResizeRow, Move, AllScroll, Crosshair, Cell, Progress, Wait, Copy, Alias,
    ContextMenu, Help, ZoomIn, ZoomOut, NotAllowed }

pub struct Mods {
    pub cmd: bool,    // Command, on macOS and iOS only
    pub ctrl: bool,
    pub alt: bool,    // Option on macOS
    pub shift: bool,
}

pub enum KeyCode { Char(char), Named(Key) }  // `Char` is lowercase, `1` not `!`

pub struct Shortcut { pub mods: Mods, pub key: KeyCode }
```

The editing actions (`WordLeft`, `WordRight`, `SelectAll`, `Copy`, `Cut`,
`Undo`, `Redo`) never appear in a `KeyCode::Named`: bind the keys that
produce them, such as `mod-a`.

`Shortcut`:

```rust
impl Shortcut {
    pub fn new(key: impl Into<KeyCode>) -> Shortcut;
    pub fn command(key: impl Into<KeyCode>) -> Shortcut; // Command on Apple, Ctrl elsewhere
    pub fn shift(self) -> Shortcut;   // #[must_use], chains
    pub fn alt(self) -> Shortcut;
    pub fn ctrl(self) -> Shortcut;    // Control on every platform
    pub fn parse(text: &str) -> Option<Shortcut>;
    pub fn to_text(self) -> Option<String>;
}
impl Display for Shortcut { /* "⇧⌘S" on Apple, "Ctrl+Shift+S" elsewhere */ }
```

`parse` reads modifiers and a key joined by `-`, ignoring case: `mod` is
Command on Apple platforms and Control elsewhere, `cmd` exists only there,
and keys are characters plus the named keys (`f1`–`f12`, `enter`, `escape`,
`tab`, `space`, `backspace`, `delete`, `insert`, `up`, `down`, `left`,
`right`, `home`, `end`, `pageup`, `pagedown`). `to_text` is the inverse for
keys that have a name; it returns `None` for a space character or an editing
action such as `Key::SelectAll`.

`Pinch`, a two-finger zoom (or Command, Control elsewhere, with the wheel):

```rust
pub struct Pinch {
    pub factor: f32,       // above 1 in, below 1 out
    pub center: (f32, f32), // the point that stays in place, logical pixels
}
```

`Input` also records its own order of arrival. `push_key(key)` and
`push_shortcut(shortcut)` — used by hosts and tests — add to `keys`,
`shortcuts` and `text` so that keys and text apply in the order they
arrived: text that follows a key is held back to a later pass of the frame,
once the key has taken effect.

The `Ui` methods that read it:

```rust
pub fn input(&self) -> &Input;
pub fn key_pressed(&self, key: Key) -> bool;          // not claimed by a widget or popup
pub fn take_key(&mut self, key: Key) -> bool;         // takes it even from the focused widget
pub fn key_pressed_on(&self, response: &Response, key: Key) -> bool;
pub fn shortcut_pressed(&self, shortcut: Shortcut) -> bool;
pub fn pinch_on(&mut self, response: &Response) -> Option<Pinch>;
pub fn ime_on(&self, response: &Response) -> Option<Ime<'_>>;
pub fn set_ime_caret(&mut self, response: &Response, rect: Rect);
pub fn set_cursor(&mut self, cursor: CursorIcon);     // call every frame that needs it
pub fn dropped_files(&self) -> &[PathBuf];
pub fn files_hovering(&self) -> bool;
pub fn dropped_text(&self) -> Option<&str>;           // Windows and macOS only
```

`key_pressed` excludes editing keys, a button's Space/Enter and a popup's
Escape in any call order — those belong to the focused widget. `take_key`
removes the key even from widgets declared after it, for a menu of
completions that keeps Enter and the arrows while the input under it keeps
the typing. `pinch_on` must be asked every frame: asking makes the widget
take pinches from the next frame on, and the topmost widget under a pinch
takes it.

## Painting

`guirs/src/paint.rs` draws the layout tree in preorder. It is
crate-internal; the application paints through canvases, custom areas and
`App::paint`.

What the internal pipeline does, in draw order:

| Step | Where |
|---|---|
| The window base color, then each layer in turn up to `Context::top_layer`. | `paint`, `paint_layer` |
| Per node: skip it when its visible rect or opacity is empty; paint rounded clipping containers as shadow and ring outside, background and clipped children inside, border over them. | `paint_range`, `paint_rounded_clip` |
| Scroll areas are painted where they would be unscrolled, moved by the whole physical pixels their scroll shifts them by, so the same pixels are covered and can be copied; `frame.shifted` moves them into place. | `in_place` |
| Each node's content kind paints itself: text, rich text, input, checkbox, radio, switch, drawing commands, image or `App::paint` for a custom area. | `paint_node` |
| Shadow, ring and borders of the box, with the ring moving inside where the window's edge would cut it and there is room. | `decorate_outer`, `ring_inside` |

`Ink` is the part of the theme painting reads (foreground, muted foreground,
surface, border strong, accent, accent hover, accent foreground, ring,
selection, small radius); everything else is resolved into styles while
building, so damage comparison sees only what can change what is drawn.

### Canvases and the `Painter`

```rust
pub fn canvas(
    &mut self,
    width: impl Into<Sizing>,
    height: impl Into<Sizing>,
) -> Canvas<'_, 'a>;

impl Canvas<'_, '_> {
    pub fn paint(self, draw: impl FnOnce(&mut Painter<'_>)) -> Response;
    // also: focusable, keys(&[Key]), ime, rounded, pointer_events_none,
    // aria_role, aria_label, aria_description, aria_value, aria_range
}
```

`draw` runs immediately and records commands with a `Painter`, drawn at the
canvas's position after layout, in logical pixels from the canvas's top
left. The canvas is not redrawn while the recorded commands match the
previous frame's. A plain length is a fixed size, as in
`ui.canvas(Sizing::FILL, 40)`.

`Painter` methods:

```rust
pub fn size(&self) -> (f32, f32);        // last frame's layout; 0 in the first frame
pub fn response(&self) -> Response;
pub fn theme(&self) -> &Theme;

pub fn rect(&mut self, rect: Rect, color: Color);
pub fn rounded(&mut self, rect: Rect, radius: impl Into<Corners>, color: Color);
pub fn fill_gradient(&mut self, rect: Rect, radius: impl Into<Corners>,
    shape: GradientShape, stops: &[ColorStop]);
pub fn line(&mut self, from: (f32, f32), to: (f32, f32), width: f32, color: Color);
pub fn circle(&mut self, center: (f32, f32), radius: f32, width: f32, color: Color);
pub fn fill_path(&mut self, path: &Path, rule: FillRule, color: Color);
pub fn fill_path_gradient(&mut self, path: &Path, rule: FillRule,
    shape: GradientShape, stops: &[ColorStop], area: Rect);
pub fn stroke_path(&mut self, path: &Path, style: StrokeStyle<'_>, color: Color);
pub fn icon(&mut self, name: IconName, rect: Rect, color: Color);
pub fn text(&mut self, font: Font, at: (f32, f32), text: impl Display, color: Color);
pub fn measure(&self, font: Font, text: &str) -> f32;
pub fn ime(&self) -> Option<Ime<'p>>;
pub fn ime_caret(&mut self, rect: Rect);
pub fn opaque(&mut self);   // the canvas is filled opaquely; the background fill is skipped
```

### Custom areas

An area drawn directly by the application with a `guirs_render::Frame`, for
the full drawing API or a lot of content:

```rust
pub fn custom_area(
    &mut self,
    tag: u32,
    width: impl Into<Sizing>,
    height: impl Into<Sizing>,
) -> Element<'_, 'a, CustomArea>;

impl App {
    fn paint(&mut self, tag: u32, frame: &mut Frame<'_>, rect: Rect) { /* … */ }
}
```

The `tag` given at declaration comes back in `App::paint` to tell the areas
apart. `App::paint` runs only while some of the area is redrawn — a change
elsewhere in the window need not cause it — and may run more than once in a
frame, so only draw there, the same each time, and leave state changes to
`App::ui`. Builder methods: `.opaque()` (skip the background fill),
`.revision(u64)` (redraw only when it or the position changes),
`.focusable()`, `.keys(&[Key])`, `.ime()`, `.rounded(radius)` and
`.pointer_events_none()`.

## Offscreen rendering

`guirs/src/offscreen.rs` draws the interface into memory without a window —
for tests, thumbnails, exports, and hosts that composite the pixels
themselves.

```rust
pub struct Offscreen { /* renderer */ }

impl Offscreen {
    pub fn new(width: f32, height: f32, scale: f32) -> Result<Offscreen, Error>;
    pub fn with_fonts(width: f32, height: f32, scale: f32, fonts: &FontSet)
        -> Result<Offscreen, Error>;
    pub fn new_transparent(width: f32, height: f32, scale: f32) -> Result<Offscreen, Error>;
    pub fn transparent(self, transparent: bool) -> Offscreen;  // #[must_use]
    pub fn snapshot(&self) -> &Snapshot;
    pub fn invalidate(&mut self);
}
```

- `width` and `height` are logical pixels; `scale` converts them to physical
  pixels, so `Offscreen::new(320, 240, 2.0)` snapshots 640 × 400.
- `new` uses the platform's default fonts; `with_fonts` draws with the given
  `FontSet` — the platform's serve the characters they lack. Both return an
  error when no usable font can be found. To change fonts later, replace the
  target: the interface's state stays in its `Context`.
- `new_transparent` (or `.transparent(true)`) keeps per-pixel alpha for a
  host that composites the pixels itself, such as a texture over a game
  scene: no window background is drawn, and what the interface leaves empty
  stays clear. The snapshot's pixels are premultiplied by their alpha in
  sRGB-encoded space, where GUIRS blends; a host that blends in linear space
  converts them first.
- `snapshot()` returns the most recently completed frame as
  `0xAARRGGBB` pixels.
- `invalidate()` redraws all of the next frame. Without it, a frame that
  paints what the last one did is not drawn again: its
  `FrameOutput::damaged` area is 0 and `App::paint` does not run.

A `Context` draws into a target:

```rust
impl Context {
    pub fn frame<A: App>(&mut self, target: &mut Offscreen, app: &mut A) -> FrameOutput;
}
```

```rust
let mut target = Offscreen::new(200.0, 100.0, 2.0)?;
let mut ctx = Context::new(Theme::dark());
ctx.frame(&mut target, &mut app);
let snapshot = target.snapshot(); // 400 × 200 pixels
```

## Native file dialogs

`guirs/src/file_dialog.rs` opens the system's dialogs to choose files and
folders. The dialog is requested during a frame and opens after it; the
result arrives in a later frame, so the call is non-blocking.

```rust
#[non_exhaustive]
pub enum FileDialogKind { OpenFile, OpenFiles, OpenFolder, SaveFile }

#[non_exhaustive]
pub struct FileFilter {
    pub name: String,        // shown, such as "Images"
    pub extensions: Vec<String>, // without the dot, such as "png"
}

#[non_exhaustive]
pub struct FileDialog {
    pub kind: FileDialogKind,
    pub title: Option<String>,      // `None` lets the system decide
    pub directory: Option<PathBuf>, // where the dialog opens
    pub file_name: Option<String>,  // filled in when saving
    pub filters: Vec<FileFilter>,   // empty allows any
}

impl FileDialog {
    pub fn open_file() -> FileDialog;    // one file
    pub fn open_files() -> FileDialog;   // one or more
    pub fn open_folder() -> FileDialog;  // one folder
    pub fn save_file() -> FileDialog;    // the system asks before replacing
    pub fn title(self, title: impl Into<String>) -> FileDialog;         // #[must_use]
    pub fn directory(self, directory: impl Into<PathBuf>) -> FileDialog;
    pub fn file_name(self, name: impl Into<String>) -> FileDialog;
    pub fn filter(self, name: impl Into<String>, extensions: &[&str]) -> FileDialog;
}
```

`filter` strips leading dots from extensions. On macOS all filters are merged
into one, and a `None` title on Linux takes the `Locale`'s word for the kind.

The `Ui` methods, keyed by any hashable value:

```rust
impl Ui<'_> {
    pub fn show_file_dialog(&mut self, key: impl Hash, dialog: FileDialog);
    pub fn file_dialog_result(&self, key: impl Hash) -> Option<&[PathBuf]>;
    pub fn file_dialog_outcome(&self, key: impl Hash) -> Option<FileDialogOutcome<'_>>;
}

#[non_exhaustive]
pub enum FileDialogOutcome<'a> {
    Chosen(&'a [PathBuf]),  // one when saving or choosing one
    Cancelled,
    Unavailable,            // the system could not show it, or it failed
}
```

`file_dialog_result` returns the paths in the frame the dialog closes, and
`None` otherwise; use `file_dialog_outcome` to tell a cancel from a dialog
the system could not show. On Linux the desktop portal shows the dialog,
else `zenity` or `kdialog`; where none can, and on iOS, Android and the web,
the dialog closes at once as `FileDialogOutcome::Unavailable`. A second
request while one is open is ignored.

```rust
if ui.button("Open…").clicked() {
    ui.show_file_dialog("open", FileDialog::open_files().filter("Text", &["txt", "md"]));
}
if let Some(paths) = ui.file_dialog_result("open") {
    opened.extend_from_slice(paths);
}
```

## Where to go next

- [Context input state](context-input.md) — how `Context` routes the input
  this page describes to widgets, and the full field list of `Input`.
- [Basic input widgets](widgets-basic.md) — the widgets that consume keys,
  shortcuts and the clipboard behind a `Response`.
- [App and windows](app.md) — `App::paint`, `FrameOutput` and the frame
  loop that drives painting and offscreen rendering.
- [Elements](element.md) — the `Content` kinds, including `Content::Rich`,
  that the painting pipeline dispatches to.

---

The cross-cutting services pair crate-internal models with small public
surfaces: rich text and painting are declared with `Ui::rich_text` and
`Ui::canvas`, the clipboard, drag-out and file dialogs are asked for through
`Ui` methods and answered in a later frame, and `Input`, `Shortcut` and
`Offscreen` are the raw types a host and an application read and write
directly.
