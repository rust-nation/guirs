# API overview

Reference for the public API of the `guirs` crate (version 0.3.0, edition 2024,
Rust 1.89). The signatures below are copied from the source in `guirs/src/`.

## Overview

GUIRS is an immediate-mode UI framework rendered on the CPU. Each frame, the
application declares the interface through [`App::ui`](app.md) and every widget
returns its result on the spot (`if ui.button("OK").clicked() { … }`). The tree
is then laid out and drawn by the CPU; no GPU context is created.

The public API has two layers:

- **App layer** — [`App`], [`Ui`], the widgets, [`Style`] and [`Theme`].
  Enough to build any interface.
- **Host layer** — [`Context`], [`Input`], [`FrameOutput`] and [`Offscreen`],
  to drive frames in tests or from your own event loop.

One crate serves desktop (Windows, macOS, Linux), mobile (Android, iOS) and
the web (`wasm32`). Windowing uses `winit`; drawing and text go through the
companion crate `guirs-render`, whose main types are re-exported at the crate
root.

## Public API

### Entry points

| Item | Signature | Notes |
| --- | --- | --- |
| `run` | `pub fn run(options: Options, app: impl App) -> Result<(), Error>` | Opens the main window and runs `app` until it quits. Not on Android. |
| `run_in_background` | `pub fn run_in_background(options: Options, app: impl App) -> Result<(), Error>` | Runs without a window, for tray/menu-bar apps; `App::update` opens windows. Desktop only. |
| `run` (Android) | `pub fn run(android: AndroidApp, options: Options, app: impl App) -> Result<(), Error>` | Called from `android_main` with the `AndroidApp` received there. |

### Application types

| Item | Kind | Role |
| --- | --- | --- |
| `App` | trait | The application. `fn ui(&mut self, ui: &mut Ui<'_>)` declares each frame; optional `paint(&mut self, tag: u32, frame: &mut Frame<'_>, rect: Rect)`, `close_requested(&mut self, window: Window) -> bool` and `update(&mut self, app: &mut AppControl<'_>)`. |
| `AppControl<'a>` | struct | Opens, closes, hides, shows, focuses and minimizes windows (`open_window(Window, Options)`, `close_window`, `request_close`, `hide_window`, `show_window`, `focus_window`, `minimize_window`), lists them (`windows() -> &[Window]`, `is_window_visible`, `is_window_minimized`, `reopened()`), quits (`quit()`) and yields a `waker() -> Waker`. Used inside `App::update`. |
| `Options` | struct | Window and app options: `title`, `size`, `position`, `min_size`/`max_size`, `resizable`, `fullscreen`, `maximized`, `always_on_top`, `decorations`, `transparent`, `click_through`, `focused`, `visible`, `skip_taskbar`, `parent`, `integrated_title_bar`, `icon`, `app_id`, `appearance`, `text_scale`, `themes: (Theme, Theme)`, `fonts: FontSet`, `keymap`, `locale`, `zoom`. Built with `Options::new(title: impl Into<String>)` and chaining setters (`size`, `min_size`, `centered`, `appearance(Appearance)`, `themes(light, dark)`, `theme(Theme)`, `font`/`mono_font(FontSpec)`, `fonts(FontSet)`, `keymap`, `locale`, `zoom`, `icon`, `app_id`, …). |
| `Appearance` | enum | `System` (default), `Light`, `Dark`. |
| `TextScale` | enum | `System` (default) or `Fixed(f32)` from 0.5 to 3. |
| `Waker` | struct | `Waker::new(wake: impl Fn() + Send + Sync + 'static)` and `wake(&self)`. Cloneable; wakes the app from any thread so `App::update` runs and the windows redraw. |
| `Error` | struct | Opaque reason why running failed (`Debug`, `Display`, `std::error::Error`). |
| `AndroidApp` | struct | The Android handle, re-exported only on `target_os = "android"`. |

### The interface builder

`Ui` (from `ui.rs`) is the handle passed to `App::ui`. Widgets are methods on
`Ui` that return their result in place: `ui.button("OK").clicked()`,
`ui.checkbox(&mut flag, "Label")`, `ui.text_input(&mut string)`,
`ui.heading(...)`, `ui.canvas(w, h).paint(…)`, `ui.custom_area(tag, rect)`,
`ui.list(...)` for visible-rows-only lists, `ui.key(...)` for list items,
`ui.flow(...)` for wrapped rows, `ui.grid(...)` for width-fitted columns,
`ui.waker()` for redraws from other threads, and `ui.quit()`.

Layout is declared with `Style`: `Style::row()`, `Style::column()`, chainable
short methods such as `.p(24)`, `.gap(12)`, `.bg(color)`, `.rounded(6)`,
`.w_fill()`. Widget builders take further settings, e.g.
`ui.button("OK").w_fill()`.

### Widgets

All widget types are re-exported at the crate root from `ui.rs`. The full set:

`Accordion`, `AccordionItem`, `AccordionUi`, `Alert`, `AlertDialog`, `Avatar`,
`AvatarGroup`, `Badge`, `Bitmap`, `Breadcrumb`, `BreadcrumbItem`,
`BreadcrumbUi`, `Button`, `ButtonVariant`, `Calendar`, `CalendarRange`,
`Canvas`, `Checkbox`, `Collapsible`, `ColorPicker`, `Combobox`, `Container`,
`ContextMenu`, `CustomArea`, `DatePicker`, `DateRangePicker`,
`DescriptionItem`, `DescriptionList`, `DescriptionListUi`, `Dialog`, `Drawer`,
`DropTarget`, `DropdownMenu`, `Element`, `Empty`, `Field`, `FloatingPanel`,
`Form`, `HoverCard`, `Icon`, `IconCategory`, `IconName`, `IconSource`, `Image`,
`Ime`, `Kbd`, `KeyedList`, `List`, `Menu`, `MenuBar`, `MenuItem`, `Num`,
`NumberInput`, `Pagination`, `Painter`, `Popover`, `Progress`, `Radio`,
`RadioGroup`, `RadioGroupUi`, `RadioItem`, `RangeSlider`, `Reorderable`,
`Resizable`, `ResizableSecond`, `Response`, `RichText`, `RichTextUi`,
`ScrollMetrics`, `Scrollbar`, `Segmented`, `SegmentedItem`, `SegmentedUi`,
`Select`, `Sheet`, `SidebarItem`, `Slider`, `Sort`, `SortDirection`, `Spinner`,
`StepItem`, `Steps`, `StepsUi`, `Submenu`, `Switch`, `Table`, `TableColumn`,
`TableResponse`, `TableRow`, `Tabs`, `Text`, `TextInput`, `TextRun`,
`TextSelection`, `TimeInput`, `Toast`, `ToastPosition`, `Toggle`,
`ToggleGroup`, `ToggleGroupUi`, `ToggleItem`, `Tone`, `Tooltip`, `Tree`,
`TreeItem`, `TreeUi`, `Ui`, `Widget`, `ImageError`.

`Response` is what widgets return; `Widget` is the trait a custom widget
implements to be placed with `ui.add`.

### Styling and theming

From `style.rs` and `theme.rs`:

- `Style`, `Align`, `Direction`, `Edges`, `Gradient`, `Inset`, `Length`,
  `Sizing`, `Shadow`, `BoxShadow`, `BorderStyle`
- `Theme`, `BaseColor`

### Drawing and text (re-exported from `guirs-render`)

`Color`, `ColorStop`, `Corners`, `Covered`, `TextDirection`, `FillRule`,
`Font`, `FontError`, `FontKind`, `FontSet`, `FontSpec`, `FontStack`,
`FontSystem`, `FontWeight`, `FontWeights`, `Frame`, `GenericFamily`,
`GradientShape`, `LineCap`, `LineJoin`, `Metrics`, `Path`, `Rect`, `Snapshot`,
`Stroke`, `StrokeStyle`, `SubpixelOrder`, `TextAntialias`, `TextCluster`.

`Frame` is the drawing handle given to `App::paint` and to `Ui::canvas`
painters; `Rect` and `Path` describe what to draw.

### Input, windows, and the host layer

| Item | Source | Role |
| --- | --- | --- |
| `Input`, `Key`, `KeyCode`, `Mods`, `Shortcut`, `Pinch`, `CursorIcon` | `input.rs` | Keyboard and pointer state for the host layer and shortcuts. |
| `Context`, `FrameOutput` | `context.rs` | Drive frames without the built-in event loop. |
| `Offscreen` | `offscreen.rs` | Draw into a bitmap without a window, for tests and exports. |
| `Window`, `Monitor`, `Attention`, `TitleBarInsets` | `window.rs` | Window identity (including `Window::MAIN` and `Window::named`) and monitors. |
| `FileDialog`, `FileDialogKind`, `FileDialogOutcome`, `FileFilter` | `file_dialog.rs` | Open and save dialogs. |
| `DragOut`, `DragEnd` | `drag_out.rs` | Start a drag out of the window. |
| `ClipboardImage` | `clipboard.rs` | Put an image on the clipboard. |
| `Date`, `Time` | `date.rs` | Calendar date and time of day. |
| `Locale`, `preferred_languages` | `locale.rs` | The system's languages, used by built-in text. |
| `Easing`, `Motion` | `motion.rs` | Animation curves and motion values. |
| `Id` | `id.rs` | Stable identifiers. |
| `Action`, `Keymap`, `KeymapProblem` | `action.rs` | Key bindings. |
| `accesskit`, `winit::raw_window_handle` | external | Re-exported for accessibility and window interop. |

### Submodules

- `guirs::i18n` (feature `i18n`) — Fluent translations: `Translations`,
  `Message`, `set_language`, and the `t!` macro
  (`t!("greeting", name = "Ada")`), re-exported at the crate root.
- `guirs::doctest` — `#[doc(hidden)]`; harness used by the guides compiled as
  doc tests. Not part of the supported API.

### The `framework` module

`guirs/src/framework/` is a façade that gathers the application types under
one name. Its files re-export from where the types are defined, so that
`guirs::framework::App` and `guirs::App` would be the same type:

| File | Re-exports |
| --- | --- |
| `framework/app.rs` | `App`, `AppControl`, `Appearance`, `Error`, `Options`, `TextScale`, `Waker`, `run`; `run_in_background` (desktop); `AndroidApp` (Android) |
| `framework/control.rs` | `AppControl` |
| `framework/error.rs` | `Error` |
| `framework/options.rs` | `Options` |
| `framework/ui.rs` | everything in `crate::ui` (`Ui`, the widgets, `ImageError`) |
| `framework/waker.rs` | `Waker` |

Note: `lib.rs` does not currently declare `mod framework;`, so the module is
not part of the compiled crate today. The flat re-exports at the crate root
(`guirs::App`, `guirs::Ui`, `guirs::run`, …) are the public API to program
against.

## Features

Declared in `guirs/Cargo.toml`; all are off by default (`default = []`).

| Feature | Gates | Notes |
| --- | --- | --- |
| `jpeg` | JPEG decoding via `zune-jpeg`: `Bitmap::from_jpeg` | |
| `webp` | WebP decoding via `image-webp`: `Bitmap::from_webp` | |
| `png` | Nothing; PNG decoding is always built in | Kept so builds enabling it still work. |
| `word-break` | Thai, Lao, Khmer and Myanmar word breaking between words instead of between characters | Their dictionaries add about 1.1 MB. |
| `i18n` | `guirs::i18n` and the `t!` macro, via `fluent-bundle`, `fluent-syntax`, `fluent-langneg`, `unic-langid` | Translations of the application's text in Fluent files. |

Hard dependencies (always compiled): `guirs-render`, `guirs-icons`, `winit`,
`unicode-segmentation`, `unicode-bidi`, `sys-locale`, `icu_segmenter`, and
`accesskit` + `accesskit_winit` for accessibility. Platform dependencies are
selected by `cfg` (Win32 on Windows, x11rb/Wayland on Unix desktops, JNI on
Android, `web-sys` on `wasm32`). docs.rs builds with `all-features = true`.

## Quick start

Add the crate:

```toml
[dependencies]
guirs = "0.3.0"
```

A counter window, using only the crate root API:

```rust,no_run
use guirs::{App, Options, Style, Ui};

#[derive(Default)]
struct Counter {
    count: u32,
    name: String,
}

impl App for Counter {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(24).gap(12)).children(|ui| {
            ui.heading(format_args!("Clicked {} times", self.count));
            if ui.button("Click").clicked() {
                self.count += 1;
            }
            ui.text_input(&mut self.name).placeholder("Name");
            let progress = self.count as f32 / 10.0;
            ui.canvas(200, 8).paint(|p| {
                let (w, h) = p.size();
                let accent = p.theme().accent;
                p.rounded(
                    guirs::Rect::new(0.0, 0.0, w * progress.min(1.0), h),
                    4.0,
                    accent,
                );
            });
        });
    }
}

fn main() -> Result<(), guirs::Error> {
    guirs::run(Options::new("Counter").size(480, 320), Counter::default())
}
```

What happens each frame: `App::ui` declares the interface, widgets return
their results immediately, the tree is laid out and drawn on the CPU, and only
the areas that changed are redrawn.

## Where to go next

- [guide.md](guide.md) — the guided introduction.
- [Widgets](widgets-basic.md) — built-in widgets and writing custom ones.
- [layout.md](layout.md) — the layout model.
- [theming.md](theming.md) — themes, colors and text scale.
- [i18n](theming.md) — translations and the `t!` macro.
- [Testing](examples-and-testing.md) — tests without a window with `guirs-test`.
- Distribution — packaging and shipping (see the docs site). — packaging and shipping.
- Architecture — how the crate works inside (see the docs site). — how the crate works inside.
