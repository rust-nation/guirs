# Application lifecycle

English

Reference for the application types of GUIRS: how an application is defined, how
`run` starts the event loop, how windows are configured and opened, and how
control reaches the UI layer.

The public surface lives in `guirs/src/app.rs` and `guirs/src/window.rs`; the
event loop, the per-window state and the touch gesture handling are the private
modules `guirs/src/app/runner.rs`, `guirs/src/app/view.rs` and
`guirs/src/app/touch.rs`. All signatures below are taken from the source.

## Overview

A GUIRS application is a type that implements the `App` trait, handed to
`guirs::run` together with an `Options` value:

```rust
use guirs::{App, Options, Ui};

struct Hello;

impl App for Hello {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.heading("Hello");
    }
}

fn main() -> Result<(), guirs::Error> {
    guirs::run(Options::new("Hello").size(480, 320), Hello)
}
```

`run` opens the main window (`Window::MAIN`) and runs until the app quits —
by default once all windows have closed, or earlier through `Ui::quit` or
`AppControl::quit`.

All windows share one `App`: every open window calls `App::ui` when it draws a
frame, and `Ui::window` tells which window is being built. Window-specific
state belongs in the `App` value; window identity is the `Window` type.

Internally, `run` builds a `winit` event loop whose user event is the private
`runner::Event`, wraps the app in a `Runner`, and hands it to
`EventLoop::run_app`. The `Runner` owns one `View` per window — interface state
(`Context`), the system window, the renderer and the accessibility adapter —
and turns system events into `Input` and frames on demand.

## Public API

### Trait `App`

```rust
pub trait App: 'static {
    fn ui(&mut self, ui: &mut Ui<'_>);
    fn paint(&mut self, tag: u32, frame: &mut Frame<'_>, rect: Rect) { /* no-op */ }
    fn close_requested(&mut self, window: Window) -> bool { true }
    fn update(&mut self, app: &mut AppControl<'_>) { /* quits when no windows */ }
}
```

| Method | When it runs | Default |
|---|---|---|
| `ui` | Every frame of every window, to declare the interface. | required |
| `paint` | While an area declared with `Ui::custom_area` is redrawn; may run more than once per frame. Draw only; leave state changes to `ui`. | no-op |
| `close_requested` | When the user closes a window. Returning `false` keeps it open. | `true` |
| `update` | At startup, when a `Waker` wakes the app, after a window closes, when the app is reopened (macOS), before any window draws, and also with no window open. | quits once no window is open |

`update` is where an app reads what other threads sent it — such as clicks on a
tray icon — and opens or closes windows through `AppControl`. An app that keeps
running without windows must call `AppControl::quit` itself to exit.

### Entry points

```rust
pub fn run(options: Options, app: impl App) -> Result<(), Error>;            // desktop, web
pub fn run(android: AndroidApp, options: Options, app: impl App) -> Result<(), Error>; // Android
pub fn run_in_background(options: Options, app: impl App) -> Result<(), Error>; // not iOS/Android/web
```

- `run` opens the main window and returns once the app quits. On Android,
  `android` comes from `android_main`; suspending releases the window but keeps
  interface state.
- `run_in_background` runs without opening a window, for a tray or menu bar
  app. Its `options` supply only the settings all windows share (theme,
  appearance, fonts, keymap, locale). With the default `update`, the app quits
  at once. On macOS, set `LSUIElement` in `Info.plist` to hide the Dock icon.
- All three return `Err(Error)` if the event loop, window or renderer cannot
  be created, for example without a font. On the web the browser owns the event
  loop, so `run` returns once the app is scheduled; a window that cannot open
  later is reported on standard error.

`AndroidApp` is re-exported as `guirs::AndroidApp` (from
`winit::platform::android::activity`).

### `AppControl<'a>`

Received by `App::update`; opens and closes windows and quits when no window
is being built. Requests are carried out after `update` returns.

```rust
pub struct AppControl<'a> { /* fields are private */ }
impl std::fmt::Debug for AppControl<'_>
```

| Method | Signature | Effect |
|---|---|---|
| `windows` | `&self -> &[Window]` | The open windows. |
| `is_window_visible` | `&self, window: Window -> bool` | Open and shown: not hidden with `hide_window`, nor over a hidden window. A minimized window counts as shown. |
| `is_window_minimized` | `&self, window: Window -> bool` | Whether the window is minimized; `false` where the system does not say, as on Wayland. |
| `reopened` | `&self -> bool` | Whether the user opened the app again while it runs (macOS Dock icon); always `false` elsewhere. |
| `open_window` | `&mut self, window: Window, options: Options` | Opens `window` after `update` returns, or raises it if open, showing it if hidden. The main window can open again as `Window::MAIN`. |
| `close_window` | `&mut self, window: Window` | Closes `window` without asking `App::close_requested`. Ignored if not open. |
| `request_close` | `&mut self, window: Window` | Closes `window` if the app agrees, as the close button does. |
| `hide_window` | `&mut self, window: Window` | Hides `window` without closing it. |
| `show_window` | `&mut self, window: Window` | Shows `window` hidden with `hide_window` or opened with `Options::visible` off, with the windows over it that hid with it; it takes the keyboard as when it opened. |
| `focus_window` | `&mut self, window: Window` | Brings `window` to the front with the keyboard, showing it if hidden and restoring it if minimized. On Wayland it asks for attention instead. |
| `minimize_window` | `&mut self, window: Window` | Minimizes `window`; `focus_window` brings it back. |
| `quit` | `&mut self` | Closes all windows and returns from `run`/`run_in_background` after `update` returns. |
| `waker` | `&self -> Waker` | A waker that runs `update` and then draws the open windows, from any thread. |

### `Waker`

```rust
#[derive(Clone)]
pub struct Waker(Arc<dyn Fn() + Send + Sync>);

impl Waker {
    pub fn new(wake: impl Fn() + Send + Sync + 'static) -> Waker;
    pub fn wake(&self);
}
```

Wakes the app from any thread, such as when background work finishes:
`App::update` runs, then the open windows draw. Also available inside a frame
as `Ui::waker`.

### `Options`

Window options, created with `Options::new(title)` and configured with builder
methods. Fields may be added between releases: prefer the methods or
`..Options::default()` over a struct literal.

```rust
pub fn new(title: impl Into<String>) -> Options;
```

Fields (all public):

| Field | Type | Default | Meaning |
|---|---|---|---|
| `title` | `String` | `"GUIRS"` | Window title. |
| `size` | `(f32, f32)` | `(800.0, 600.0)` | Content size in logical pixels. |
| `position` | `Option<(f32, f32)>` | `None` | Position in logical pixels; `None` for the system default. |
| `centered` | `bool` | `false` | Open in the middle of the screen, or of the parent. |
| `min_size` / `max_size` | `Option<(f32, f32)>` | `None` | Minimum / maximum content size. |
| `resizable` | `bool` | `true` | User resizable. |
| `fullscreen` | `bool` | `false` | Start in full screen. |
| `maximized` | `bool` | `false` | Open maximized (zoomed on macOS). |
| `always_on_top` | `bool` | `false` | Keep above other windows. |
| `decorations` | `bool` | `true` | The system's title bar and border. |
| `transparent` | `bool` | `false` | Show what is behind where nothing is drawn. |
| `click_through` | `bool` | `false` | Let the pointer through to what is behind. |
| `focused` | `bool` | `true` | Take the keyboard focus when opening. |
| `visible` | `bool` | `true` | Show the window when it opens. |
| `skip_taskbar` | `bool` | `false` | Leave the window out of the taskbar (Windows). |
| `parent` | `Option<Window>` | `None` | The window it stays over and closes with. |
| `integrated_title_bar` | `bool` | `false` | Extend the content into the title bar (macOS). |
| `icon` | `Option<Bitmap>` | `None` | Title bar and taskbar icon (Windows, Linux). |
| `app_id` | `Option<String>` | `None` | The application's identity to the desktop, shared by all windows. |
| `appearance` | `Appearance` | `Appearance::System` | Light, dark or system appearance. |
| `text_scale` | `TextScale` | `TextScale::System` | The system's text size, or a fixed scale. |
| `themes` | `(Theme, Theme)` | `(Theme::light(), Theme::dark())` | Light and dark themes. |
| `fonts` | `FontSet` | default | The fonts and their weights. |
| `keymap` | `Keymap` | `Keymap::new()` | Key bindings, shared by all windows; only the main window's are used. |
| `locale` | `Locale` | `Locale::en()` | Built-in text, such as alert dialog buttons. |
| `zoom` | `f32` | `1.0` | Interface zoom factor, shared by all windows. |
| `canvas` (web) | `Option<String>` | `None` | `id` of the page's `<canvas>` to draw into. |

Builder methods, each `#[must_use]` and taking `self`:

`size(width, height)` · `position(x, y)` · `centered()` · `min_size(w, h)` ·
`max_size(w, h)` · `resizable(bool)` · `fullscreen(bool)` · `maximized(bool)` ·
`always_on_top(bool)` · `decorations(bool)` · `transparent(bool)` ·
`click_through(bool)` · `focused(bool)` · `visible(bool)` ·
`skip_taskbar(bool)` · `parent(Window)` · `integrated_title_bar(bool)` ·
`app_id(id)` · `icon(Bitmap)` · `appearance(Appearance)` ·
`text_scale(TextScale)` · `theme(Theme)` · `themes(light, dark)` ·
`keymap(Keymap)` · `locale(Locale)` · `zoom(f32)` · `font(FontSpec)` ·
`mono_font(FontSpec)` · `fonts(FontSet)` · `canvas(id)` (web only)

### Supporting enums

```rust
pub enum Appearance { System, Light, Dark }        // Default: System
pub enum TextScale { System, Fixed(f32) }          // Fixed is 0.5..3
pub enum Attention { Informational, Critical }     // #[non_exhaustive]
```

`TextScale::Fixed(1.0)` gives the platform's sizes whatever the system's
setting. `Attention` is what `Ui::request_attention` asks for: `Informational`
is a passing signal (Dock bounce, taskbar flash), `Critical` lasts until the
user responds.

### `Window`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Window(Id);

impl Window {
    pub const MAIN: Window;                 // the window opened by run
    pub fn named(key: impl Hash) -> Window; // the same name is always the same window
}
```

Other windows are opened by name with `Ui::open_window` or
`AppControl::open_window`. Windows of the same kind are told apart by number:
`Window::named(("document", 1))` differs from `Window::named(("document", 2))`.

`window.rs` also defines:

- `TitleBarInsets { left: f32, right: f32, height: f32 }` with
  `TitleBarInsets::new(left, right, height)` — where the window buttons of an
  integrated title bar are, as returned by `Ui::title_bar_insets`; all zero
  with the system title bar and in full screen.
- `Monitor { bounds: Rect, work_area: Rect, scale: f32, primary: bool }` — a
  screen in logical pixels, as returned by `Ui::monitors` and
  `Ui::window_monitor`.

### `Ui` window methods

Declared in `window.rs`; these are how a running frame drives its own window.
Requests made here are carried out after the frame, like `AppControl` after
`update`.

| Method | Signature | Effect |
|---|---|---|
| `window` | `&self -> Window` | The window being built. |
| `open_window` | `&mut self, window: Window, options: Options` | Opens `window` after this frame, or raises it if open. Per-window settings in `options` apply to the new window; theme, appearance, fonts, keymap and locale are shared and ignored. |
| `close_window` | `&mut self` | Closes this window after the frame, without asking `App::close_requested`. |
| `request_close` | `&mut self` | Closes this window as the close button does: `close_requested` is asked for the windows over it and then this one; either all close or none does. |
| `hide_window` | `&mut self` | Hides this window; it keeps its state. Ignored on Wayland once shown, on the web and on mobile. |
| `is_window_open` | `&self, window: Window -> bool` | Whether `window` is open. |
| `title_bar_insets` | `&self -> TitleBarInsets` | Insets of an integrated title bar. |
| `window_position` | `&self -> Option<(f32, f32)>` | Where the window is, with the title bar; `None` on Wayland, the web and mobile. |
| `monitors` | `&self -> &[Monitor]` | The screens, re-read when they change. Empty on the web and mobile. |
| `window_monitor` | `&self -> Option<Monitor>` | The screen with most of this window on it. |
| `set_window_position` | `&mut self, x: impl Length, y: impl Length` | Moves the window after the frame. Ignored on Wayland and mobile. |
| `set_window_size` | `&mut self, width: impl Length, height: impl Length` | Resizes the content after the frame. Ignored on mobile. |
| `minimize_window` | `&mut self` | Minimizes after the frame. Ignored on the web and mobile. |
| `window_maximized` | `&self -> bool` | Whether the window is maximized (zoomed on macOS). |
| `set_window_maximized` | `&mut self, maximized: bool` | Maximizes or restores after the frame. |
| `set_click_through` | `&mut self, click_through: bool` | Lets the pointer through or not. |
| `drag_window` | `&mut self` | Moves the window with the pointer while it is held down. |
| `show_window_menu` | `&mut self, x: impl Length, y: impl Length` | Shows the window's system menu (Windows). |
| `window_focused` | `&self -> bool` | Whether this window has the keyboard. |
| `focus_window` | `&mut self` | Brings this window to the front with the keyboard after the frame. |
| `request_attention` | `&mut self, attention: Attention` | Asks for attention without taking focus; ends when focused or cancelled. |
| `cancel_attention` | `&mut self` | Stops asking for attention. |
| `set_badge` | `&mut self, text: impl Display` | Shows text on the app icon (macOS Dock, Windows taskbar). |
| `clear_badge` | `&mut self` | Removes the badge. |

`Ui` also implements `HasWindowHandle` and `HasDisplayHandle`
(`guirs::raw_window_handle`), so platform APIs and foreign dialogs can take the
native window. Both return `Err(HandleError::Unavailable)` without a window.

### `Error`

```rust
#[derive(Debug)]
pub struct Error(pub(crate) String);

impl std::fmt::Display for Error { /* the message */ }
impl std::error::Error for Error {}
```

Why running failed: the event loop, a window or the renderer could not be
created, for example without a font.

### `doctest` helpers

`guirs::doctest` runs examples without a window; it is public so that
documentation examples and tests can build interfaces offscreen.

```rust
pub fn show(ui: impl FnMut(&mut Ui<'_>) + 'static);          // declares an interface
pub fn update(f: impl FnOnce(&mut AppControl<'_>));           // runs f as App::update
pub fn run(app: impl App);                                    // update, then two frames
```

- `update` calls `f` with an `AppControl` that sees the main window open and
  collects its requests without carrying them out.
- `run` calls the app's `update`, then draws two frames of its interface into
  an `Offscreen` target of 400 × 300 at scale 1.0; the frames are skipped when
  no font can be found.

## Usage

### A multi-window app

```rust
use guirs::{App, Options, Ui, Window};

#[derive(Default)]
struct Notes {
    autosave: bool,
}

impl App for Notes {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if ui.window() == Window::named("settings") {
            ui.switch(&mut self.autosave, "Autosave");
            return;
        }
        if ui.button("Settings…").clicked() {
            ui.open_window(Window::named("settings"), Options::new("Settings").size(360, 240));
        }
    }
}

fn main() -> Result<(), guirs::Error> {
    guirs::run(Options::new("Notes"), Notes::default())
}
```

### Confirming a close and quitting

```rust
use guirs::{App, Ui, Window};

struct Editor {
    dirty: bool,
    confirming: bool,
}

impl App for Editor {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.checkbox(&mut self.dirty, "Unsaved changes");
        if std::mem::take(&mut self.confirming) {
            ui.open_dialog("discard");
        }
        let discard = ui
            .alert_dialog("discard", "Discard changes?")
            .confirm("Discard")
            .danger();
        if discard.confirmed() {
            self.dirty = false;
            ui.quit();
        }
    }

    fn close_requested(&mut self, _window: Window) -> bool {
        self.confirming = self.dirty;
        !self.dirty
    }
}
```

### A tray app that stays alive without windows

```rust
use guirs::{App, AppControl, Options, Ui, Window};

struct Reminder {
    opened: bool,
}

impl App for Reminder {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.text("Time for a break");
    }

    fn update(&mut self, app: &mut AppControl<'_>) {
        // Open the window once, then keep running after it closes.
        if !std::mem::replace(&mut self.opened, true) {
            app.open_window(Window::named("reminder"), Options::new("Reminder"));
        }
    }
}

fn main() -> Result<(), guirs::Error> {
    guirs::run_in_background(Options::new("Reminder"), Reminder { opened: false })
}
```

### Waking the app from another thread

```rust
use guirs::{App, AppControl, Ui};

struct Fetcher {
    done: Option<std::sync::mpsc::Receiver<()>>,
}

impl App for Fetcher {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.text("Fetching…");
    }

    fn update(&mut self, app: &mut AppControl<'_>) {
        if let Some(done) = self.done.take() {
            if done.try_recv().is_ok() {
                ui.quit();
            }
        }
    }
}
```

A `Waker` obtained from `AppControl::waker` (or `Ui::waker`) is `Send`; hand it
to a thread and call `waker.wake()` when the work is done — `update` runs, then
the open windows draw.

## Notes

Gotchas found in the source:

- **Requests are deferred.** Everything `AppControl` and `Ui` do to windows —
  open, close, hide, focus, quit — is queued in a `Requests` value and carried
  out after `update` or the frame returns. Opening and closing windows from
  inside `ui` is safe, but the effects are not visible until the next frame;
  `App::update` runs again after windows close (`Runner::update` recurses when
  the window count dropped), which is when state derived from the window set
  can be refreshed.
- **Shared settings come from the first `Options`.** Theme, appearance, locale,
  text scale, zoom, keymap and locale are shared by all windows: the `Runner`
  syncs a change made in any window to the others (`Runner::frame`), and the
  corresponding fields of later `Options` are ignored. `app_id` is likewise
  taken only from the options the application starts with.
- **Windows are created invisible.** `View::attributes` builds every window
  with `with_visible(false)`; the window shows after its first frame, once the
  size it asked for has been taken, and after the window it has as `parent`.
  A `parent` window closes before its parent, and hides with it.
- **`close_requested` is asked transitively.** Closing a window asks it for
  the window and each window over it, those over another first; a single
  refusal keeps all of them open. On macOS the Quit menu item, Command + Q and
  the Dock ask each open window in turn, and a logout or shutdown quits
  without asking.
- **Platform gaps.** Mobile (iOS and Android) has a single window: `open_window`
  is ignored there. On Wayland the compositor places windows, and a window
  cannot hide, position itself, or take focus on request (it asks for
  attention instead). The web and mobile ignore `maximized`,
  `always_on_top`, `hide_window` and badges.
- **The event loop wakes on demand.** `Runner::about_to_wait` polls every
  view for timed work (touch press/tap timing, animation frames, Android inset
  polling, renderer cache purging) and sets `ControlFlow::WaitUntil` to the
  earliest deadline, or `ControlFlow::Wait`. Nothing redraws unless the
  interface, an animation, or a `Waker` asks for it; frames without a change
  are not drawn.
- **Tracing.** Set the environment variable `GUIRS_TRACE` to log events,
  frames, window opens and closes, and startup timings ("window created",
  "renderer created", "first frame drawn", …) to standard error, to find
  needless redraws.
- **Touch input is synthesized.** `app/touch.rs` tracks the first two fingers:
  one taps, scrolls and long-presses, two pinch. A press is reported when the
  finger lifts as a tap, movement beyond the touch slop cancels the press and
  scrolls instead, and a press held 500 ms (`LONG_PRESS`) becomes a secondary
  press. Widgets that handle drags declare it with `ui.grab`, so their press
  arrives on touch down. The behavior is pinned down by the unit tests in
  `app/touch/tests.rs`.
- **The web returns early.** The browser owns the event loop, so `run` returns
  once the app is scheduled (`Runner::error` carries an error for the caller
  on other platforms); each window draws into the page's `<canvas>`, named
  with `Options::canvas` or `guirs` by default.

## Where to go next

- Guide — a tour of building an application, windows first.
- [Custom widgets](widgets-advanced.md) — what runs inside `App::ui`, and how to
  write your own widgets.
- [Layout](layout.md) — arranging the interface a window declares.
- Architecture — how the runner, views and renderer fit
  into the rest of the crate.
- Desktop integration — dialogs, drag and drop, menus and the
  platform behaviors the runner drives.
- `knowledge/modules/src-app.md` and `knowledge/modules/src.md` — the
  archeology-doc notes for these modules.

---

The application is a user type implementing `App`; `run` (or `run_in_background`,
or `run` with an `AndroidApp`) starts the winit event loop wrapped in a private
`Runner` that owns one `View` per `Window`. `App::update` manages the window set
through `AppControl`, every frame calls `App::ui` with a `Ui` bound to one
window, and `Options` configures each window and the settings all of them share.
