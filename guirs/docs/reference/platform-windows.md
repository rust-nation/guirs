# Windows platform backend

English

Reference for the Windows backend of GUIRS: what it adds on top of winit —
clipboard, file dialogs, drag and drop, the taskbar badge, the system
appearance, touchpad gestures, the frame clock, IME placement, the sizing
frame of undecorated windows and Snap Layouts — and the public API that
reaches it.

The backend lives in `guirs/src/platform/windows.rs` and
`guirs/src/platform/windows/`; the cross-platform facade over every backend
is `guirs/src/platform.rs` (`pub(crate)` — not part of the public surface).
All signatures below are taken from the source.

## Overview

GUIRS is built on winit, which leaves several platform features out. The
module `guirs::platform` fills those gaps behind one internal interface with
one implementation per platform (`android`, `apple`, `linux`, `web`,
`windows`). On Windows the backend uses `windows-sys` for message, registry
and clipboard calls, and the `windows` crate (COM) for OLE drag-and-drop and
Direct Manipulation.

Applications never touch the backend directly. It is reached through the
public types — `Options`, `Ui`, `FileDialog`, `DragOut`, `ClipboardImage`,
`TextScale` — whose platform-specific behaviour on Windows is documented
here. Everything in `src/platform.rs` and `src/platform/windows*` is
`pub(crate)`.

## What it provides

| Area | File(s) | What it does |
| --- | --- | --- |
| Clipboard | `platform/windows.rs` | Text as `CF_UNICODETEXT` (in, `\n` newlines; out, `\r\n`), images as a registered `PNG` format plus `CF_DIBV5`; opens the clipboard with retries (5 × 5 ms) |
| File dialogs | `windows/file_dialog.rs` | `GetOpenFileNameW` / `GetSaveFileNameW` / `SHBrowseForFolderW` on a separate thread, with a hidden owner window; non-blocking |
| Drag out | `windows/drag.rs` | OLE `DoDragDrop` with an `IDataObject` carrying text (`CF_UNICODETEXT`) and files (`CF_HDROP`); optional drag image via the shell drag helper |
| Drop in | `windows/drop.rs` | A window-owned `IDropTarget` reporting files, text and the pointer's position (winit's target reports files alone) |
| Taskbar badge | `windows/badge.rs` | `ITaskbarList3::SetOverlayIcon` over each window's taskbar button, re-applied on `TaskbarButtonCreated` |
| Appearance | `windows/appearance.rs` | Light/dark from `AppsUseLightTheme`, text size from `TextScaleFactor`, font smoothing from `SystemParametersInfoW`; watched from a background thread |
| Touchpad | `windows/touchpad.rs` | Pans and pinches of a precision touchpad through Direct Manipulation viewports |
| Frame clock | `windows/frame_clock.rs` | Redraws in step with desktop composition via `DwmFlush`; falls back to a timer |
| Sizing frame | `windows/frame.rs` | The system's resize borders outside an undecorated window's content, so content reaches the edges |
| Rescale | `windows/rescale.rs` | Moves a window to the rectangle `WM_DPICHANGED` suggests, sizing it once |
| Screens | `windows/screens.rs` | Work areas (monitor minus taskbar) and change notifications (`WM_DISPLAYCHANGE`, `SPI_SETWORKAREA`) |
| IME | `windows/ime.rs` | Places the composition window at the caret's upper-left for Chinese and Japanese input methods |
| Snap Layouts | `windows/caption.rs` | Marks a window's maximize button (`HTMAXBUTTON`) so Windows 11 shows Snap Layouts on the app's own title bar |
| Misc | `platform/windows.rs` | `AppUserModelID`, click-through layered windows, owned windows, wheel `MK_CONTROL` tracking |

## Platform API

These are the public, cross-platform calls a Windows application makes. Their
Windows behaviour is what the backend implements.

### Application options

```rust
// src/app.rs
pub fn app_id(mut self, id: impl Into<String>) -> Options;      // AppUserModelID
pub fn click_through(mut self, click_through: bool) -> Options; // layered, pointer passes through
pub fn text_scale(mut self, scale: TextScale) -> Options;       // TextScale::System | Fixed(f32)

pub enum TextScale { System, Fixed(f32) }
pub enum Appearance { System, Light, Dark }
```

`app_id` sets the process `AppUserModelID` (`SetCurrentProcessExplicitAppUserModelID`),
by which the taskbar groups the windows. `text_scale(TextScale::System)` follows
the system text size — on Windows the `TextScaleFactor` accessibility setting
(100–225 %), read from the registry. `click_through(true)` makes the pointer
pass through the window: winit's `set_cursor_hittest(false)` plus, for a
window without alpha, `SetLayeredWindowAttributes(..., 255, LWA_ALPHA)` so the
layered window still shows.

### Window controls (`Ui`)

```rust
// src/window.rs
pub fn set_click_through(&mut self, click_through: bool);        // change it later
pub fn set_badge(&mut self, text: impl Display);                 // taskbar overlay icon
pub fn clear_badge(&mut self);
pub fn show_window_menu(&mut self, x: impl Length, y: impl Length);
pub fn focus_window(&mut self);
pub fn request_attention(&mut self, attention: Attention);
pub fn set_window_maximized(&mut self, maximized: bool);
pub fn minimize_window(&mut self);
pub fn set_window_position(&mut self, x: impl Length, y: impl Length);
pub fn set_window_size(&mut self, width: impl Length, height: impl Length);
```

- **Badge.** `set_badge` draws the text in `ink` on `fill` and shows it as an
  overlay icon on every window's taskbar button; it fits about two characters.
  Each window is subclassed so the badge is set again when the taskbar creates
  its button (which happens some time after the window is shown, and drops
  overlays set earlier).
- **Window menu.** `show_window_menu` calls winit's `show_window_menu`, which
  is supported on Windows.
- **Owned windows.** A window opened from another stays above it, hides while
  it is minimized and is destroyed with it
  (`WindowAttributesExtWindows::with_owner_window`); its minimize button is
  removed so it does not minimize alone.

### Clipboard

```rust
// src/clipboard.rs
pub struct ClipboardImage { /* ... */ }
impl ClipboardImage {
    pub fn size(&self) -> (u32, u32);
    pub fn png(&self) -> &[u8];
    pub fn into_png(self) -> Vec<u8>;
    pub fn from_png(png: impl Into<Vec<u8>>) -> Option<ClipboardImage>;
    pub fn from_bitmap(bitmap: &Bitmap) -> Option<ClipboardImage>;
}
```

Copied text always arrives with `\n` newlines; text the app puts on the
clipboard is written with `\r\n`. Images are written twice — as the `PNG`
clipboard format that browsers and other programs read first, and as
`CF_DIBV5`, which the system turns into the other bitmap forms — and read
back as `PNG` first, else `CF_DIBV5`/`CF_DIB`.

### File dialogs

```rust
// src/file_dialog.rs
pub enum FileDialogKind { OpenFile, OpenFiles, OpenFolder, SaveFile }

pub struct FileDialog {
    pub kind: FileDialogKind,
    pub title: Option<String>,
    pub directory: Option<PathBuf>,
    pub file_name: Option<String>,
    pub filters: Vec<FileFilter>,
}
impl FileDialog {
    pub fn open_file() -> FileDialog;
    pub fn open_files() -> FileDialog;
    pub fn open_folder() -> FileDialog;
    pub fn save_file() -> FileDialog;
    pub fn title(mut self, title: impl Into<String>) -> FileDialog;
    pub fn directory(mut self, directory: impl Into<PathBuf>) -> FileDialog;
    pub fn file_name(mut self, name: impl Into<String>) -> FileDialog;
    pub fn filter(mut self, name: impl Into<String>, extensions: &[&str]) -> FileDialog;
}

pub enum FileDialogOutcome<'a> {
    Chosen(&'a [PathBuf]),
    Cancelled,
    Unavailable,
}

// Ui (src/file_dialog.rs)
pub fn show_file_dialog(&mut self, key: impl Hash, dialog: FileDialog);
pub fn file_dialog_result(&self, key: impl Hash) -> Option<&[PathBuf]>;
pub fn file_dialog_outcome(&self, key: impl Hash) -> Option<FileDialogOutcome<'_>>;
```

On Windows the dialog runs on a separate thread (`guirs-file-dialog`) behind a
hidden owner window, with the main window disabled until it closes — so the
call never blocks the event loop. Filters become `name\0*.a;*.b\0` pairs;
multiple selection returns the folder followed by the file names, joined into
full paths. `Cancelled` is told from a failure by `CommDlgExtendedError()`.
A second `show_file_dialog` while one is open is ignored.

### Drag out and drop in

```rust
// src/drag_out.rs
pub struct DragOut { /* ... */ }
impl DragOut {
    pub fn text(text: impl Into<String>) -> DragOut;
    pub fn files<P: Into<PathBuf>>(paths: impl IntoIterator<Item = P>) -> DragOut;
    pub fn as_text(&self) -> Option<&str>;
    pub fn as_files(&self) -> &[PathBuf];
    pub fn is_empty(&self) -> bool;
    pub fn label(&self) -> String;
}

pub enum DragEnd { Dropped, Cancelled }

// Ui (src/ui/drag.rs)
pub fn drag_out(&mut self, response: &Response, payload: impl FnOnce() -> DragOut)
    -> Option<DragEnd>;

// Ui (src/ui.rs)
pub fn dropped_files(&self) -> &[PathBuf];
pub fn dropped_text(&self) -> Option<&str>;
```

`drag_out` starts an OLE drag from the widget (`DragOut::text` as
`CF_UNICODETEXT` with `\r\n` line breaks, `DragOut::files` as `CF_HDROP`) and
returns `Some(DragEnd)` on the frame after the drag ends: `Dropped` when it
was accepted, `Cancelled` otherwise (including Escape). Windows 11's Snap
Layouts aside, a drop is always a copy — the source keeps its data.

Incoming drops come through the window's own `IDropTarget` (winit's reports
files alone and not where). While something is over the window,
`dropped_files` and `dropped_text` hold what was dropped on that frame, and
the pointer's position is where it landed; `input.file_hover` and
`input.text_hover` are set while a drag with files or text is over the window.

### Title bar

GUIRS draws its own title bar. On Windows:

- `title_bar_insets()` returns zero (there are no system buttons to keep clear
  of; that is macOS).
- `title_bar_double_click()` maximizes or restores the window.
- The built-in title bar marks its maximize button with the backend's
  `set_maximize_button(window, Option<Rect>)` (physical pixels of the client
  area), which subclasses the window so the marked rect hits as `HTMAXBUTTON`
  and Windows 11 offers Snap Layouts there; clicks on the button are turned
  back into client mouse messages.

### Input details

- **Wheel.** A message hook (`with_msg_hook`) records whether each
  `WM_MOUSEWHEEL`/`WM_MOUSEHWHEEL` carried `MK_CONTROL` — a precision
  touchpad's pinch — which the key state may not report. Wheel steps follow
  the system settings `SPI_GETWHEELSCROLLLINES` and `SPI_GETWHEELSCROLLCHARS`
  (a whole line per notch; touchpads send fractions).
- **Touchpad gestures.** Direct Manipulation viewports turn two-finger pans
  and pinches into scroll and zoom about the pointer, with inertia after the
  fingers lift; the viewport is asked for its movement once a frame while a
  gesture runs.
- **IME.** The composition window is placed at the caret's upper-left corner
  (`ImmSetCompositionWindow`), where Chinese and Japanese candidate windows
  expect it; Korean keeps winit's lower-left placement.
- **Shortcuts.** `Command` does not exist; Ctrl is the modifier. On non-Latin
  layouts, shortcuts with Ctrl match the Latin letter at the key's place on a
  US layout.

### Rendering and window management

- **Frame clock.** A background thread (`guirs frame clock`) calls `DwmFlush`
  and then requests a redraw, so animation runs at the composition rate; it
  falls back to timers without composition, and never delays window closing
  (the thread holds the window weakly and is not waited for). The first frame
  is drawn before the window is shown, as hidden Windows windows get no
  `WM_PAINT`.
- **Sizing frame.** An undecorated window keeps the system's `WS_THICKFRAME`
  borders outside its content: `WM_NCCALCSIZE` and `WM_GETMINMAXINFO` are
  adjusted, and `request_inner_size` adds the frame the winit sizes leave out.
- **Rescale.** On `WM_DPICHANGED` the window is placed at the rectangle the
  system suggests and sized once (frame included; a maximized window takes the
  suggested rectangle whole), instead of winit's own placement, which can
  bounce a window between scales.
- **Screens.** Work areas come from `GetMonitorInfoW`; a hidden window on a
  thread of its own receives `WM_DISPLAYCHANGE` and work-area changes and
  notifies the app.

## Notes

- **Feature gates.** The whole module is behind `#[cfg(windows)]`. The
  `[target.'cfg(windows)'.dependencies]` section of `Cargo.toml` selects the
  `windows-sys` features (`Win32_Graphics_Dwm`, `Win32_System_DataExchange`,
  `Win32_UI_Shell`, …) and, for COM, the `windows` crate with
  `Win32_Graphics_DirectManipulation`, `Win32_System_Ole`, `Win32_UI_Shell`
  and others. There are no Cargo feature flags a user toggles: the backend is
  all-or-nothing with the target platform.
- **OLE.** Drag-and-drop initializes OLE once per thread
  (`OleInitialize`); a window that declines drag-and-drop skips it.
- **Threads.** Background threads the backend creates: the appearance watcher
  (`guirs-appearance`), the screens watcher (`guirs-screens`), the frame clock
  (`guirs frame clock`) and one per open file dialog
  (`guirs-file-dialog`).
- **Subclasses.** The badge, Snap Layouts button, sizing frame and rescale
  features subclass the window (comctl32 `SetWindowSubclass`), each with a
  distinct id, and remove themselves on `WM_NCDESTROY`.
- **Unsafe code.** Every `unsafe` block in the backend carries a `// SAFETY:`
  comment; the module opts out of the lint with `#![allow(unsafe_code)]` at
  the top.
- **Non-Windows parity.** Every entry point has a stub on other platforms
  (file dialogs via the portal or `zenity`/`kdialog` on Linux, drag-out on
  macOS, `None`/no-op elsewhere), so application code needs no `#[cfg]`.

## Where to go next

- `docs/reference/app.md` — `Options`, `App`, `run`, and window options.
- `docs/reference/context-input.md` — how scroll, pinch and dropped input
  reach widgets.
- `docs/reference/widgets-advanced.md` — the title bar widget whose maximize
  button takes Snap Layouts.
- The source: `guirs/src/platform.rs` (the facade) and
  `guirs/src/platform/windows/` (the backend), with
  `guirs/examples/windows.rs` and the tests in
  `guirs/tests/integration/windows.rs` as working examples.

---

Windows backend reference: what `guirs/src/platform/windows*` implements over
winit, and the public API (`Options`, `Ui`, `FileDialog`, `DragOut`,
`ClipboardImage`) that reaches it. Internal only — `pub(crate)` throughout.
