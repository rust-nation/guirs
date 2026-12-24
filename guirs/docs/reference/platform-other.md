# Platform backends: Linux, Android, the web and shared helpers

Reference for the remaining platform backends of GUIRS: the Linux and other
Unix desktops backend (`guirs/src/platform/linux.rs` and its children under
`guirs/src/platform/linux/`), the Android backend (`guirs/src/platform/android.rs`
and `android/frame_clock.rs`), the web backend (`guirs/src/platform/web.rs`),
and the shared helpers `drops.rs`, `screens.rs`, `time.rs` and `badge_icon.rs`.
It covers what each backend implements on top of winit and its exact
(crate-internal) signatures. For the public API these features surface through
`Ui` and `AppControl`, see [Context](context.md) and [Services](services.md);
the macOS/iOS and Windows backends are covered in
[platform-apple.md](platform-apple.md) and [platform-windows.md](platform-windows.md).

## Overview

`guirs/src/platform.rs` compiles exactly one backend per target:

```rust
// guirs/src/platform.rs
#[cfg(target_os = "android")]
pub(crate) mod android;
#[cfg(any(windows, test))]
mod badge_icon;
#[cfg(any(windows, target_os = "macos"))]
pub(crate) mod drops;
#[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
mod linux;
pub(crate) mod screens;
mod time;
#[cfg(target_arch = "wasm32")]
pub(crate) mod web;
```

- **Linux** (`all(unix, not(any(target_vendor = "apple", target_os = "android")))`)
  covers X11 desktops and Wayland sessions, speaking X11 through `x11rb`,
  Wayland through `wayland-client`, and the desktop over a hand-written
  D-Bus client. It backs the clipboard (text and PNG images), file dialogs,
  appearance and font settings, screen work areas and window parenting.
- **Android** (`target_os = "android"`) talks to the JVM through `jni`,
  backing insets, system bars, dark mode, the clipboard, text input and frame
  pacing for `GuirsActivity` (with a fallback to plain `NativeActivity`).
- **Web** (`target_arch = "wasm32"`) bridges the page: the canvas, the
  clipboard, the local date, panic logging and frame measurement.
- **Shared helpers** compile on all (or several) targets and hold the pieces
  the backends have in common: drop-target state, screen layout and
  coordinate conversion, the local date and user id, and the badge image.

Everything below is `pub(crate)` or `pub(super)`: the backends are internal
implementation details reached only through `platform.rs`, which dispatches to
them with `#[cfg(...)]` arms and normalizes the results (for example newline
conventions in the clipboard) before the rest of the crate sees them.

## Linux and other Unix desktops (`linux.rs`)

A single file owns the X11 side: clipboard, work areas, screen watching,
compositing detection and window parenting. Wayland gets its own paths, and
X11 is reached through `XWayland` on Wayland sessions.

```rust
// Whether `window` is a Wayland window rather than an X11 one.
pub(crate) fn is_wayland(window: &winit::window::Window) -> bool

// Makes `window`, created hidden, stay over `parent`: on Wayland as its parent
// toplevel, on X11 as the window it is transient for.
pub(crate) fn set_parent(window: &Window, parent: &Window)

// Marks the place of X11 `window`, not yet shown, as the one to show it at,
// `(x, y)` in physical pixels, via WM_NORMAL_HINTS; `None` without X11.
pub(crate) fn hint_position(window: &Window, (x, y): (i32, i32)) -> Option<()>

// Reads the work areas of the current desktop; `None` without an X server.
pub(crate) fn work_areas() -> Option<WorkAreas>

// Calls `changed` when the X screen changes size or the work areas or desktop
// change: on a connection and thread of their own. Nothing without an X server.
pub(crate) fn watch_screens(changed: impl Fn() + Send + Sync + 'static)

// Whether a compositing manager runs on the default X screen (owns
// `_NET_WM_CM_Sn`), so that windows show their alpha.
pub(crate) fn composited() -> bool
```

`WorkAreas` reports where windows may go, in physical pixels:

```rust
pub(crate) struct WorkAreas {
    pub(super) each: Vec<guirs_render::Rect>,       // per screen: _GTK_WORKAREAS_D<desktop>
    pub(super) all: Option<guirs_render::Rect>,     // whole desktop: _NET_WORKAREA
}

impl WorkAreas {
    // The work area of the screen at `bounds`: its own where listed, else the
    // whole desktop's.
    pub(crate) fn within(&self, bounds: guirs_render::Rect) -> Option<guirs_render::Rect>
}
```

### Clipboard (`linux.rs`)

The X11 `CLIPBOARD` selection, served by a background thread (`guirs-clipboard`)
that owns the connection and answers other programs' requests. Our text is sent
whole, so text over the X11 request limit is not served; large data to and from
other programs travels in `INCR` parts (256 KiB each, at most eight transfers
kept at once, 256 MiB read limit, 500 ms waits). The connection is made on
first use; a failure is not retried.

```rust
pub(crate) fn text() -> Option<String>       // UTF8_STRING, or our own text
pub(crate) fn image() -> Option<Vec<u8>>     // image/png, or our own PNG

pub(crate) fn set_text(text: &str)           // take ownership with UTF-8 text
pub(crate) fn set_image(png: &[u8])          // take ownership with a PNG file
```

While we own the clipboard, `text` and `image` answer from memory without a
round trip: owning it with text makes `image` return `None`, and the reverse.

### File dialogs (`linux/file_dialog.rs`)

Backs `Ui::show_file_dialog` on Unix desktops. The dialog is waited for on a
separate thread (`guirs-file-dialog`) so the event loop never blocks.

```rust
// Shows `dialog` over `window` and returns the export of a Wayland window,
// which keeps it the dialog's parent until dropped, before the window.
pub(crate) fn show(window: &Window, dialog: FileDialog, done: Done) -> Option<Exported>
```

Three backends are tried in order:

1. **The desktop portal** (`org.freedesktop.portal.FileChooser`) — what
   sandboxes such as Flatpak allow. The request is watched over D-Bus with a
   25 s startup timeout; filters, initial directory, initial file name and the
   multi-select/directory/save variants map onto its options.
2. **`zenity`** and **`kdialog`** — tried in turn, KDE trying `kdialog` first
   (by `XDG_CURRENT_DESKTOP`). Exit code 1 means cancelled; a missing or
   failing program is skipped.
3. With none of them, `done(None)` reports that no dialog could be shown.

Extensions become case-insensitive glob patterns (`*.ext` as `*.[eE][xX][tT]`),
matching the other platforms; paths are handled as raw bytes so non-UTF-8 file
names survive.

### Wayland export and parenting (`linux/wayland.rs`)

```rust
// An exported window, exported until dropped. Drop it before the window.
pub(crate) struct Exported {
    pub(super) handle: String,   // the portal's form: `wayland:` and the handle
    // ... the proxy, event queue and connection it owns
}

// Exports `window` through zxdg_exporter_v2 if it is a Wayland window;
// `None` otherwise or if the compositor cannot.
pub(super) fn export(window: &Window) -> Option<Exported>

// Makes the Wayland `window` stay over `parent` via xdg_toplevel::set_parent.
pub(super) fn set_parent(window: &Window, parent: &Window) -> Option<()>
```

`Exported` exists so the *portal's* dialog window — owned by another
application — can stand over our window as over its parent. `platform.rs`
exposes it as the `DialogParent` type on Unix desktops and `()` elsewhere.

### Desktop portal settings (`linux/portal.rs`)

The XDG desktop portal (`org.freedesktop.portal.Settings`) supplies what winit
does not on X11 or Wayland: the light/dark appearance, GNOME's font settings
and its text scaling factor. A background thread (`guirs-portal`) subscribes
to `SettingChanged` and re-reads on every change; without a bus or portal the
appearance is light and the font settings and scale are unknown.

```rust
// Follows the settings in the background, calling `changed`. Starts once.
pub(crate) fn watch(changed: impl Fn() + Send + 'static)

// The appearance; `None` if unavailable. Waits up to 100 ms at first.
pub(crate) fn dark() -> Option<bool>

// GNOME's font settings; `None` if unavailable. Waits up to 100 ms at first.
pub(crate) fn fonts() -> Option<DesktopTextSettings>

// GNOME's text scaling factor; `None` if unavailable. Waits up to 100 ms at first.
pub(crate) fn text_scale() -> Option<f32>
```

The first read blocks callers for at most `FIRST_READ` (100 ms), before the
first window; afterwards answers are immediate. `Answer<T>` is the shared
cell behind these:

```rust
pub(super) struct Answer<T> { /* Mutex<Option<Option<T>>> + Condvar */ }

impl<T: Copy + PartialEq> Answer<T> {
    pub(super) const fn new() -> Self
    // Waits up to `wait` for the first answer, then records unavailable.
    pub(super) fn read(&self, wait: Duration) -> Option<T>
    // Stores an answer; `replace` overwrites an earlier one. Returns whether a
    // value that may have been read changed, so windows must ask again.
    pub(super) fn publish(&self, answer: Option<T>, replace: bool) -> bool
}
```

Appearance mapping: only `color-scheme` value `1` (prefer dark) is dark; `0`
(no preference, GNOME's default light) and `2` (prefer light) are light.
Font settings map `font-antialiasing` (`none`, `grayscale`, `rgba` with
`font-rgba-order` `rgb`/`bgr`/`vrgb`/`vbgr`) and `font-hinting`
(`none` → off, `slight`/`medium`/`full` → on) onto `DesktopTextSettings`.

### XSETTINGS (`linux/xsettings.rs`)

On X11 the font settings come from XSETTINGS instead, which settings daemons
publish on `_XSETTINGS_S<n>`, taking precedence over the `Xft.*` X resources.
A background thread (`guirs-xsettings`) reads them, then reads again whenever
either the settings or the owner change.

```rust
// Follows the settings in the background, calling `changed`. Starts once.
pub(crate) fn watch(changed: impl Fn() + Send + 'static)

// `None` if unavailable; waits up to 100 ms at first.
pub(crate) fn fonts() -> Option<DesktopTextSettings>
```

`platform.rs` picks the source by window: `portal::fonts()` on Wayland,
`xsettings::fonts()` on X11 (started only once an X11 window exists, so that
connecting to X from Wayland cannot start `XWayland` for nothing).

### D-Bus (`linux/dbus.rs`)

A connection to the session bus with messages encoded and decoded here — the
portal's settings and file chooser need only a few calls and signals, too few
for a library.

```rust
// Connects to the session bus and authenticates; `None` without one.
// Tries the address from the environment, then abstract and path sockets.
pub(super) fn connect() -> Option<UnixStream>

// Sends `Hello` and returns the unique name the bus gives the connection.
pub(super) fn hello(bus: &mut UnixStream) -> Option<String>

// Subscribes with a match rule.
pub(super) fn add_match(bus: &mut impl Write, serial: u32, rule: &str) -> Option<()>

// Encodes a method call `member` of `interface` on `path` of `destination`,
// with a body of type `signature`, and returns its bytes.
pub(super) fn call(
    serial: u32, destination: &str, path: &str,
    interface: &str, member: &str, signature: &str, body: Writer,
) -> Vec<u8>

// A body of strings, the common argument shape of the portal's reads.
pub(super) fn strings(strings: &[&str]) -> Writer
```

Received messages come back as `Message` (with `kind: Kind` — `Return`,
`Error`, `Signal`, `Other` — plus `big`, `reply_to`, `path`, `member`,
`sender` and `body`) through `Message::read(bus: &mut impl Read)`, which
returns `None` on disconnect, bad format or an oversized part (64 MiB limit).
`Writer` builds bodies (`u32`, `bool`, `string`, `signature`, `bytes`,
`array`, `structure`, `entry`) and `Body` reads them (`u32`, `string`,
`signature`, `array`, `entries`, `skip`, `variant`), yielding `Value` that
unwraps as `number() -> Option<u32>`, `real() -> Option<f64>` or
`text() -> Option<&str>`.

## Android (`android.rs`, `android/frame_clock.rs`)

Android features through JNI: insets, system bar icons, dark mode, clipboard
and input method support through the input view of `GuirsActivity`; and frame
callbacks through the NDK. The activity is expected to be `dev.guirs.GuirsActivity`
(its Java side hosts the input method and runs calls that need the UI thread);
with plain `NativeActivity` the module degrades gracefully.

```rust
// Returns whether the activity is `GuirsActivity`.
pub(crate) fn guirs_activity() -> bool

// Stores the activity and registers the native methods of `GuirsActivity`
// (textEvent, backEvent, insetsChanged). Called once at startup.
pub(crate) fn set_app(app: &AndroidApp)

// Sets how the UI thread wakes the event loop; the latest event loop's.
pub(crate) fn set_wake(wake: impl Fn() + Send + 'static)
```

### Text input and insets

The Java side pushes IME text, back presses and window insets through three
registered native methods; the Rust side queues them for the next frame and
wakes the event loop. `TextEvent` (defined in `platform.rs`) carries
`Commit(String)`, `Preedit(String)` and `Key(crate::input::Key)`; `kind` codes
0–4 map commit, preedit, Backspace, Enter and named keys.

```rust
// Returns whether the insets changed since the last call.
pub(crate) fn take_insets_changed() -> bool

pub(crate) fn text_pending() -> bool

// Takes the text events queued since the last call.
pub(crate) fn take_text_events() -> Vec<TextEvent>

// With `GuirsActivity`, starts or ends text input by focus (restarting if
// `switched`) and returns true; `false` means winit handles input instead.
pub(crate) fn sync_text_input(focused: bool, switched: bool) -> bool

// Shows the keyboard: the activity's input view, or `show_soft_input` without it.
pub(crate) fn show_keyboard()
```

### System appearance, clipboard, bars and back

```rust
// Whether night mode is on (`Configuration.uiMode`); false when unknown.
pub(crate) fn night_mode() -> bool

// The font size as a scale: `Configuration.fontScale`, 1 when unknown.
pub(crate) fn font_scale() -> f32

pub(crate) fn clipboard_text() -> Option<String>     // primary clip, coerced to text
pub(crate) fn set_clipboard_text(text: &str)         // ClipData::newPlainText

// Insets covered by system bars, cutouts and keyboard, in physical pixels:
// left, top, right, bottom. `None` before Android 11 (API 30), which does not
// force drawing under the bars.
pub(crate) fn insets() -> Option<[i32; 4]>

// Light themes get dark system bar icons. Requires Android 11 (API 30).
pub(crate) fn set_bar_appearance(dark: bool)

// Has system back press Escape while GUIRS has a popup or dialog that Escape
// closes; otherwise it goes on to the system, which leaves the app.
pub(crate) fn set_back_handled(handled: bool)
```

`night_mode` backs `system_dark`, `font_scale` backs `TextScale::System`, the
clipboard pair backs `Ui::clipboard_text`/`set_clipboard_text`, and `insets`
back the safe-area margins of full-screen mobile windows.

### Frame clock (`android/frame_clock.rs`)

Requests a redraw on each display refresh while running, from the system's
choreographer frame callbacks (API 24+), as `DisplayLink` does on Apple
platforms. Each pending callback holds a reference to the clock's state, so a
callback arriving after the clock stopped or was dropped does nothing.

```rust
pub(crate) struct FrameClock(Rc<Tick>);

impl FrameClock {
    // Call on the event loop's thread, whose looper delivers the callbacks.
    // `None` without a choreographer.
    pub(crate) fn new(window: &Arc<Window>) -> Option<FrameClock>

    // Requests a redraw on each refresh while `running`, none otherwise.
    pub(crate) fn set_running(&mut self, running: bool)
}
```

Dropping the clock stops the callbacks; `platform.rs` uses it through
`Native::clock` and `Native::set_animating`, exactly as the Apple and Windows
frame clocks.

## The web (`web.rs`)

The browser target: the page's canvas, clipboard, local date and console.
There is no event loop of our own beyond winit's web support, so the module is
small and stateless apart from a thread-local for copied text.

```rust
// Draws into the page's canvas with `id` (default `guirs`), sized by the
// page; without one, appends a canvas of the requested size to the body.
pub(crate) fn attach(attributes: WindowAttributes, id: Option<&str>) -> WindowAttributes

// Whether the page runs on a Mac, iPhone or iPad, going by the user agent.
// Drives shortcut conventions (Command vs Control) in the browser.
pub(crate) fn apple() -> bool
```

### Clipboard

Reading the system clipboard is asynchronous in a browser, so pasting sees
only what this application copied:

```rust
pub(crate) fn clipboard_text() -> Option<String>   // what was copied here

// Also writes the system clipboard (`navigator.clipboard.writeText`), which
// the browser may refuse; a refused write is silenced.
pub(crate) fn set_clipboard_text(text: &str)
```

There is no image clipboard on the web: `platform.rs` returns `None` for
`clipboard_image` and ignores `set_clipboard_image`.

### Date, errors and frame measurement

```rust
// Local (year, month, day), from `js_sys::Date`; backs `time::local_date`.
pub(crate) fn local_date() -> (i32, u8, u8)

// Logs `guirs: <message>` to the console; stderr goes nowhere in a browser.
pub(crate) fn error(message: &str)

// Without a hook a panic is only an `unreachable` trap with no message.
pub(crate) fn log_panics()

// Reports a frame to the page if it defined the `guirsFrames` array, as
// [end, duration_ms, drawn (0|1), damaged] entries, for measuring.
pub(crate) fn frame_drawn(duration: Duration, drawn: bool, damaged: f32)
```

## Shared helpers

These modules serve more than one backend, or all of them.

### Drop targets (`drops.rs`)

What other programs drag over a window and drop on it, as a system's drop
target reports it, kept until the window reads it once a frame. Compiled on
Windows and macOS (`#[cfg(any(windows, target_os = "macos"))]`), which are the
platforms with a real drop target; elsewhere winit reports files as window
events.

```rust
// What a drag carries that a window takes. A drag of files may carry their
// names as text too, which is not text to insert: files are not also text.
pub(crate) struct Kinds { pub files: bool, pub text: bool }
impl Kinds { pub fn any(self) -> bool }            // files || text

// What is dragged over a window now.
pub(crate) struct Hover {
    pub kinds: Kinds,
    pub at: (f32, f32),                            // logical pixels of the window
}

// What changed since the window last read.
pub(crate) struct Drops {
    pub hover: Option<Hover>,                      // None when nothing is over it
    pub files: Vec<PathBuf>,
    pub text: Option<String>,
    pub at: Option<(f32, f32)>,                    // where something dropped
}

// The state of one window's drop target, shared by the system's calls and
// the window.
pub(crate) struct DropState { /* RefCell<Drops> + Cell<bool> */ }

impl DropState {
    pub(crate) fn over(&self, hover: Hover)                        // drag enters or moves
    pub(crate) fn left(&self)                                      // drag leaves
    pub(crate) fn dropped(&self, files: Vec<PathBuf>, text: Option<String>, at: (f32, f32))
    pub(crate) fn take(&self) -> Option<Drops>                     // None if nothing changed
}
```

`take` returns everything accumulated since the last call and clears it,
including the hover, so a drop and its position are consumed together.

### Screens (`screens.rs`)

Where the screens are in logical pixels, the coordinates windows are placed
in. On macOS the system's own coordinates are logical; elsewhere screens sit
side by side in physical pixels, and with different scales, dividing each by
its own would leave gaps or overlaps — so they are laid out from the main
screen outward, each next to a screen it touches, as browsers do.

```rust
// A screen in physical and logical pixels.
pub(crate) struct Screen {
    pub physical: Rect,
    pub logical: Rect,
    pub scale: f32,
    pub primary: bool,
}

impl Screen {
    pub(crate) fn new(physical: Rect, scale: f32, primary: bool) -> Screen
    // `area`, a part of the screen in physical pixels, in logical ones.
    pub(crate) fn logical_area(&self, area: Rect) -> Rect
}

// Places screens that share one physical space side by side in logical
// pixels: from the main one, each next to a screen it touches.
pub(crate) fn lay_out(screens: &mut [Screen])

// A point in physical pixels, in logical ones (of the nearest screen).
pub(crate) fn to_logical(screens: &[Screen], point: (f32, f32)) -> Option<(f32, f32)>

// A point in logical pixels, in physical ones (of the nearest screen).
pub(crate) fn to_physical(screens: &[Screen], point: (f32, f32)) -> Option<(f32, f32)>

// The screens of `monitors`, laid out (except on macOS), with the monitors
// in the same order.
pub(crate) fn read(
    monitors: impl Iterator<Item = MonitorHandle>,
    primary: Option<MonitorHandle>,
) -> (Vec<MonitorHandle>, Vec<Screen>)

// The bounds of `monitor` in physical pixels.
pub(crate) fn bounds(monitor: &MonitorHandle) -> Rect

// Where `window` is: its top left corner in logical pixels. `None` on mobile
// and the web.
pub(crate) fn position_of(window: &Window) -> Option<(f32, f32)>

// Where a window's top left corner at `(x, y)` in logical pixels goes; falls
// back to the window's scale where no screen is known.
pub(crate) fn position_at(
    monitors: impl Iterator<Item = MonitorHandle>,
    primary: Option<MonitorHandle>,
    (x, y): (f32, f32),
) -> Position
```

`platform.rs` builds `Monitor` values (logical bounds, work area, scale,
primary) on top of `screens::read`, combining them with the per-platform work
areas from `windows.rs`, `apple.rs` or `linux::WorkAreas`.

### Time and identity (`time.rs`)

Today's local date (std only gives UTC) and the current user id:

```rust
// An instant for measuring time: std::time::Instant off the web, web_time's
// on it. Re-exported as platform::Instant.
pub(crate) use Instant;

// Local (year, month, day): localtime_r on Unix, GetLocalTime on Windows,
// UTC on platforms with neither. The web backend supplies its own.
pub(crate) fn local_date() -> (i32, u8, u8)

// The current user id, getuid on Unix desktops; backs D-Bus socket paths.
#[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
pub(crate) fn user_id() -> u32
```

`local_date` backs date widgets and file dialog start folders; `user_id` is
what `dbus::connect` needs to find the session bus socket.

### Badge icon (`badge_icon.rs`)

The badge drawn as an image, for systems that show the application badge as a
picture over its taskbar button (Windows; compiled `#[cfg(any(windows, test))]`).

```rust
// Draws `text` centered on a disc of `fill` in a `size` × `size` pixel
// square, in `ink`, bold, as straight-alpha ARGB pixels from the top left.
// Text too wide for the disc is made smaller. `None` if no font can draw.
pub(crate) fn draw(text: &str, size: u32, fill: Color, ink: Color) -> Option<Vec<u32>>
```

It renders with the same offscreen `guirs_render` renderer as the UI: a white
disc's coverage supplies the alpha channel, and the glyph coverage blends
`fill` toward `ink`, so the result matches the fonts the application uses.

## Notes

- **All internal.** Every signature above is `pub(crate)` or `pub(super)`;
  applications reach these features only through the public API listed under
  "Public surface it backs" in the tables of
  [platform-apple.md](platform-apple.md) and [platform-windows.md](platform-windows.md).
- **Threading.** The Linux backend keeps three named background threads
  (`guirs-clipboard`, `guirs-portal`, `guirs-xsettings`) plus one per screen
  watcher (`guirs-screens`) and one per file dialog (`guirs-file-dialog`);
  Android's native methods arrive on the UI thread and are queued for the
  event loop through the wake callback.
- **Graceful degradation.** Every backend answers "not available" rather than
  failing: `None` without an X server, bus, portal, dialog program,
  choreographer or canvas, and the clipboard on the web only reflects what the
  application itself copied.
- **No D-Bus library.** The portal and file chooser use a hand-written
  encoder/decoder in `linux/dbus.rs` — a few calls and signals did not justify
  a dependency.

## Where to go next

- [platform-apple.md](platform-apple.md) and
  [platform-windows.md](platform-windows.md) — the other backends this one
  mirrors (clipboard, dialogs, frame clocks, drops).
- [Services](services.md) — `FileDialog` and the clipboard types the backends
  serve.
- [Context](context.md) — how input and appearance changes reach the
  application.
- `guirs/src/platform.rs` — the dispatcher that routes each feature to this
  backend, Apple, Windows or the web.
- The documentation vault under `knowledge/` (module notes, findings and
  decisions) for the recorded design decisions about the platform layer.

---

The Linux, Android and web backends fill what winit lacks there: an X11
clipboard with portal and CLI file dialogs, portal- and XSETTINGS-sourced
appearance and fonts, JNI-borne insets, bars, IME and frame callbacks, and a
browser canvas, clipboard and console. The shared helpers (drops, screens,
time, badge icons) give every backend the same vocabulary, all of it
crate-internal behind `platform.rs`.
