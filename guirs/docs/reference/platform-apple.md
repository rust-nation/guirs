# Apple platform backend

Reference for the macOS and iOS backend: `guirs/src/platform/apple.rs` and its
children under `guirs/src/platform/apple/`. It covers what the backend implements
on top of winit and its exact (crate-internal) signatures. For the public API
these features surface through `Ui` and `AppControl`, see
[Context](context.md) and [Windows](widgets-basic.md).

## Overview

winit covers windows, events and drawing on Apple platforms, but not everything a
desktop or mobile application expects. This module fills those gaps with direct
AppKit, UIKit, QuartzCore and CoreFoundation calls through `objc2`, all on the
main thread, every `unsafe` block carrying a `// SAFETY:` comment.

The module is compiled per target OS. Clipboard, frame pacing and the iOS text
field build on both macOS and iOS; the application delegate, Dock, drag out,
drop target, file dialogs, IME-inserted text and the integrated title bar are
macOS-only, gated with `#[cfg(target_os = "macos")]`:

```rust
// guirs/src/platform/apple.rs
mod clipboard;                      // macOS and iOS
#[cfg(target_os = "macos")] mod delegate;
mod display_link;                   // macOS and iOS
#[cfg(target_os = "macos")] pub(crate) mod dock;
#[cfg(target_os = "macos")] mod drag;
#[cfg(target_os = "macos")] mod drop;
#[cfg(target_os = "macos")] mod file_dialog;
#[cfg(target_os = "macos")] mod inserted;
#[cfg(target_os = "ios")]   mod text_field;
#[cfg(target_os = "macos")] mod title_bar;
```

Everything below is `pub(crate)` (or `pub(super)`): the backend is an internal
implementation detail, reached through `guirs/src/platform.rs`, which dispatches
to it with `#[cfg(target_vendor = "apple")]` arms and re-exports the types the
rest of the crate needs.

## What it provides

| Subsystem | File | macOS | iOS | Public surface it backs |
|---|---|---|---|---|
| Clipboard text and images | `apple/clipboard.rs` | ✓ | ✓ | `Ui::clipboard_text`, `Ui::set_clipboard_text`, image clipboard |
| Frame pacing | `apple/display_link.rs` | ✓ | ✓ | redraw scheduling while animating |
| Application delegate hooks | `apple/delegate.rs` | ✓ | — | quit confirmation, reopen, screen watching |
| Dock | `apple/dock.rs` | ✓ | — | `Ui::request_attention`, `Ui::set_badge`, window activation |
| Drag out | `apple/drag.rs` | ✓ | — | `Ui::drag_out` |
| Drop target | `apple/drop.rs`, `apple/drop/tests.rs` | ✓ | — | `Ui::dropped_files`, `Ui::dropped_text`, hover hints |
| File dialogs | `apple/file_dialog.rs` | ✓ | — | `Ui::show_file_dialog`, `Ui::file_dialog_result` |
| IME-inserted text | `apple/inserted.rs` | ✓ | — | correct `KeyEvent::text` for committed input |
| System text field | `apple/text_field.rs` | — | ✓ | text input with IME composition on iOS |
| Integrated title bar | `apple/title_bar.rs` | ✓ | — | `Ui::title_bar_insets`, `Ui::window_maximized` |
| Window placement helpers | `apple.rs` | ✓ / iOS parts | ✓ | work areas, child windows, iOS text scale |

## Platform API

### Shared (`apple.rs`)

```rust
// The points a wheel line scrolls, as the system's scroll views do; read once,
// 10.0 where the system does not tell.
pub(crate) fn wheel_line() -> f32

// The part of `monitor` windows go in, without the menu bar and the Dock,
// in physical pixels.
pub(crate) fn work_area(
    monitor: &winit::monitor::MonitorHandle,
) -> Option<guirs_render::Rect>

// Shows `window` in front of the others without making it the key window,
// for one opened without taking the keyboard.
pub(crate) fn order_front(window: &Window)

// Makes `child` a child window of `parent`: above it, hidden while it is
// minimized, moving with it.
pub(crate) fn add_child(parent: &Window, child: &Window)

// Takes `window` out of its parent window, if it is a child window.
pub(crate) fn remove_from_parent(window: &Window)

// Copies an `NSString`; null is empty.
// Safety: `string` is null or points to a valid `NSString`.
pub(crate) unsafe fn rust_string(string: *mut AnyObject) -> String

// The iOS text size setting as a scale: the body text size of the preferred
// content size category over that of the default (Large).
pub(crate) fn text_scale() -> f32
```

### Clipboard (`apple/clipboard.rs`)

Backed by `NSPasteboard` on macOS and `UIPasteboard` on iOS. Images travel as
PNG; on macOS the clipboard also carries a TIFF so other applications read it,
and reading accepts PNG, TIFF or a file URL.

```rust
pub(super) fn ns_string(text: &str) -> Option<Retained<AnyObject>>

pub(crate) fn text() -> Option<String>

// The pasteboard's image as a PNG file: as it is, or converted from the TIFF
// that most macOS apps copy, and on iOS from an image of any type.
pub(crate) fn image() -> Option<Vec<u8>>

pub(crate) fn set_text(text: &str)

// Copies a PNG file to the pasteboard: as it is, and on macOS also as a TIFF.
pub(crate) fn set_image(png: &[u8])
```

`ns_string` is shared with the other files of the module as the standard way to
build an `NSString` from UTF-8.

### Frame pacing (`apple/display_link.rs`)

`CADisplayLink` wakes the interface once per screen refresh while something is
animating, and is paused otherwise. On macOS it needs `NSView`'s
`displayLinkWithTarget:selector:`, so it returns `None` before macOS 14; the
link asks for a 60–120 Hz `CAFrameRateRange` where the system supports it.

```rust
// Wakes the interface on each refresh; paused unless animating.
pub(crate) struct DisplayLink { /* link, target, running */ }

impl DisplayLink {
    // Creates a paused link calling `tick`; `None` before macOS 14.
    pub(crate) fn new(
        window: &Window,
        tick: impl Fn() + Send + Sync + 'static,
    ) -> Option<DisplayLink>

    pub(crate) fn set_running(&mut self, running: bool)
}

impl Drop for DisplayLink { /* invalidates the link */ }
```

### Application delegate (`apple/delegate.rs`, macOS)

Adds methods to winit's application delegate class without replacing anything
winit already installs (`class_addMethod` adds nothing where the method exists).

```rust
// Installs `applicationShouldTerminate:` and
// `applicationShouldHandleReopen:hasVisibleWindows:` so that the Quit menu item,
// Command + Q and the Dock call `quit` instead of terminating, and opening the
// running application again calls `reopen`. Call on the main thread after the
// event loop is built.
pub(crate) fn handle_app_events(
    quit: impl Fn() + Send + Sync + 'static,
    reopen: impl Fn() + Send + Sync + 'static,
)

// Calls `changed` when screens are connected, removed or rearranged, or the menu
// bar or the Dock changes their work areas
// (`applicationDidChangeScreenParameters:`). Main thread, after the event loop.
pub(crate) fn watch_screens(changed: impl Fn() + Send + Sync + 'static)
```

A quit is answered `TERMINATE_CANCEL` and routed to `quit`, because the reply to
`applicationShouldTerminate:` cannot wait for the application: while it waits
the system runs a run loop mode in which winit dispatches no events. A logout,
restart or shutdown (seven quit reasons, from `logo` to `quia`) terminates at
once, so the system's own quit is not interrupted.

### Dock (`apple/dock.rs`, macOS)

```rust
// Makes the application active, so that its window can come to the front.
pub(crate) fn activate()

// Bounces the Dock icon, or stops: a new request replaces the pending one.
// `None` cancels the pending request.
pub(crate) fn request_attention(attention: Option<Attention>)

// Shows `text` on the Dock icon, or removes the badge with `None`.
pub(crate) fn set_badge(text: Option<&str>)
```

`Attention` is `guirs::Attention`; `Informational` maps to
`NSRequestUserAttentionType` 10 and `Critical` to 0. The pending request id is
kept per thread so that a later call can cancel it.

### Drag out (`apple/drag.rs`, macOS)

Runs an `NSDraggingSession` from the window's view with the items of a
`DragOut` (files as `NSURL`s, text as an `NSString`). The drag is always a
copy; the system reports how it ended through
`draggingSession:endedAtPoint:operation:`.

```rust
pub(crate) fn drag_out(
    window: &Arc<Window>,
    out: &DragOut,                       // guirs::DragOut
    image: Option<&DragImage>,           // picture drawn beside the pointer
    at: (f32, f32),                      // logical pixels from the top left
    done: Box<dyn FnOnce(DragEnd)>,      // DragEnd::Dropped or DragEnd::Cancelled
) -> bool
```

Returns `false` — without calling `done` — where there is nothing to start: no
view, only one session at a time, no writers, or the system refused. The
`DragImage`, when given, is drawn into an `NSImage` at the size it has in
logical pixels; a blank 1×1 image stands in when none is drawn.

### Drop target (`apple/drop.rs`, macOS)

Registers the window's view for file URLs, the older `NSFilenamesPboardType`,
strings and URLs, and adds the drag destination methods to the view's class —
winit registers for files alone and reports no positions; the added methods
take the drag first and feed a `DropState`. Dropping is always a copy.

```rust
// A window's drop target.
pub(crate) struct DropTarget { /* view, shared */ }

impl DropTarget {
    // `None` where the window has no view.
    pub(crate) fn attach(window: &Arc<Window>) -> Option<DropTarget>

    // What was dragged over the window or dropped on it since the last call.
    pub(crate) fn take(&self) -> Option<Drops>
}

impl Drop for DropTarget { /* unregisters the view's dragged types */ }
```

`Drops` and `Hover` (from `guirs/src/platform/drops.rs`) carry `hover:
Option<Hover>` with the `Kinds` (files, text) and the pointer position in
logical pixels from the view's top left, plus `files: Vec<PathBuf>`,
`text: Option<String>` and `at: Option<(f32, f32)>` for the drop itself. Text
is read from `NSPasteboardTypeString` or `NSPasteboardTypeURL`, with `\r\n`
normalized to `\n`.

### File dialogs (`apple/file_dialog.rs`, macOS)

Shows `NSOpenPanel` or `NSSavePanel`, app-modal, without re-entering winit's
event loop: a one-shot `CFRunLoopTimer` opens the panel outside event handling.

```rust
// Opens `dialog` outside event handling and passes the result to `done`.
// Main thread only. `done` receives `Some(vec![])` when the user cancels and
// `None` when the panel could not be created.
pub(crate) fn show(dialog: FileDialog, done: Done)
```

`Done` is `guirs/src/platform.rs`'s
`Box<dyn FnOnce(Option<Vec<PathBuf>>) + Send>`. Filters become `UTType`s from
their filename extensions (UniformTypeIdentifiers framework), merged into one
allowed-content-types list, as macOS has no per-filter picker. A save panel
sets `setCanCreateDirectories:` and the `file_name`; an open panel chooses
files or a folder and allows multiple selection for `FileDialogKind::OpenFiles`.

### IME-inserted text (`apple/inserted.rs`, macOS)

The macOS input method commits text directly on key press without preedit —
Chinese punctuation, full-width letters — which winit does not dispatch. The
content view's `insertText:replacementRange:` is swizzled (once, per class)
to capture it and hand it to the matching key event.

```rust
// Swizzles the content view's `insertText:replacementRange:` to capture text
// committed without preedit. Call before the window receives keys.
pub(crate) fn capture_inserted_text(window: &Window)

// Replaces the event's text with the inserted text; only pressed key events.
pub(crate) fn with_inserted_text(mut event: KeyEvent) -> KeyEvent
```

Captured text is attached to the key event only when it has no control
characters and differs from the text winit already reported; the original
implementation is always called through afterwards.

### System text field (`apple/text_field.rs`, iOS)

winit's iOS view implements only `UIKeyInput`, so composing input methods such
as Pinyin do not work. The backend adds an invisible `UITextField` subclass
(alpha 0.02, 1×1 point) to the window's view and bridges it to GUIRS events:
marked text becomes preedit, finished text is committed and the field cleared,
`deleteBackward` reports `Key::Backspace` on an empty field, and
`textFieldShouldReturn:` reports `Key::Enter`.

```rust
// Takes the queued events since the last call.
pub(crate) fn take_events() -> Vec<TextEvent>

// Syncs the field with focus and the caret. Focused, it becomes first
// responder at the caret `area` (logical pixels), showing the keyboard and
// placing the candidate window. Unfocused, the keyboard hides and the text is
// cleared, as it is when focus switches inputs.
pub(crate) fn focus(
    window: &Arc<Window>,
    focused: bool,
    area: Option<guirs_render::Rect>,
    switched: bool,
)
```

Events (`TextEvent::Commit`, `TextEvent::Preedit`, `TextEvent::Key`) are queued
per thread and dropped while the field is unfocused, as when the keyboard
closes. Each queue drain requests a redraw.

### Integrated title bar (`apple/title_bar.rs`, macOS)

```rust
// Leaves moving the window to GUIRS: adds `mouseDownCanMoveWindow` returning
// `NO` to the view's class, so a button in an integrated title bar does not
// drag the window.
pub(crate) fn keep_window_drags(window: &Window)

// The insets of `window`'s title bar; zero unless the content extends under it
// (`NSWindowStyleMaskFullSizeContentView`) or the window is in full screen.
pub(crate) fn title_bar_insets(window: &Window) -> TitleBarInsets

// What a double click on the title bar does, as set in System Settings
// (`AppleActionOnDoubleClick`).
pub(crate) fn double_click() -> DoubleClick

// Whether `window` is zoomed. The system tells only for a titled, resizable
// window; other windows are compared with the size zooming would give them.
pub(crate) fn is_zoomed(window: &Window) -> bool

pub(crate) enum DoubleClick {
    Zoom,
    Minimize,
    Nothing,
}
```

`TitleBarInsets` is `guirs::TitleBarInsets`: `left` spans the hidden-or-visible
window buttons (close, minimize, zoom) with their margins, `height` the bar's
height, from `NSWindow.frame` against `contentLayoutRect`. `DoubleClick` is
`Zoom` where the user default is unset or unrecognized.

## Notes

- **Threading.** Every entry point assumes the main thread, as AppKit and UIKit
  require; `platform.rs` calls them from the event loop's thread only.
- **Copy semantics.** Drags out and drops in are always copies (`NSDragOperationCopy`);
  moving or linking is left to the source's other destinations.
- **Non-destructive swizzling.** Method swizzling and delegate hooks use
  `class_addMethod` / `method_setImplementation` on the classes winit created,
  never on `NSView` or `NSApplication` themselves, and keep the original
  implementation to forward to.
- **Availability.** `DisplayLink::new` returns `None` before macOS 14, and every
  optional selector is checked with `respondsToSelector:` before use, falling
  back to the older API where one exists (for example
  `activateIgnoringOtherApps:`).
- **Autorelease.** Clipboard and dialog work runs in `autoreleasepool`; the
  file dialog timer's `Job` box is reclaimed exactly once by its one-shot callout.
- `apple/drop/` holds only `tests.rs` for the drop target's state machine.

## Where to go next

- [Context](context.md) — the context the backend feeds input and events into.
- [Widgets](widgets-basic.md) — the user-facing widgets and `Ui` methods built on
  these features, such as `Ui::title_bar_insets` and `Ui::drag_out`.
- `guirs/src/platform.rs` — the dispatcher that routes each feature to this
  backend, Windows, Linux or the web.
- `knowledge/modules/src-platform.md` and `knowledge/modules/src-platform-windows.md`
  in the documentation vault for the backend's recorded design decisions.

---

The Apple backend complements winit with what it lacks on macOS and iOS:
clipboard images, per-refresh frame pacing, delegate-driven quit and screen
watching, the Dock, drags and drops in and out, file dialogs, committed IME
text, a composing text field on iOS and integrated title bar geometry. All of
it is crate-internal, main-thread-only Objective-C interop reached through
`platform.rs`, leaving the public API in `Ui` and the shared types unchanged.
