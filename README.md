<div align="center">
  <img src="docs/images/icon-256.png" width="96" alt="GUIRS">
  <h1>GUIRS</h1>
  <p>Native desktop apps in Rust, rendered on the CPU.</p>
  <p>
    <a href="https://guirs.io">Website</a> ·
    <a href="https://guirs.io/guides/guide/">Documentation</a> ·
    <a href="https://guirs.io/components/">Components</a> ·
    <a href="README.zh-CN.md">简体中文</a>
  </p>
  <p>
    <a href="https://github.com/rust-nation/guirs/actions/workflows/ci.yml"><img src="https://github.com/rust-nation/guirs/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License"></a>
    <a href="Cargo.toml"><img src="https://img.shields.io/badge/rust-1.89%2B-orange.svg" alt="Rust 1.89+"></a>
  </p>
</div>

GUIRS is a native UI framework for Rust desktop applications. It renders entirely on the CPU, requires no GPU, and an 800×600 window uses only 28 MB of memory.

<p align="center">
  <img src="docs/images/storybook-inputs-dark.png" width="24%" alt="GUIRS Storybook: Inputs, OTP, InputGroup and Stats">
  <img src="docs/images/storybook-code-dark.png" width="24%" alt="GUIRS Storybook: CodeBlock, Trace, Marker and Chat">
  <img src="docs/images/storybook-nav-dark.png" width="24%" alt="GUIRS Storybook: Navigation components">
  <img src="docs/images/storybook-media-dark.png" width="24%" alt="GUIRS Storybook: Media and layout components">
</p>

> **GUIRS 0.3** is the current release series. Support for each platform is listed under [Platforms](#platforms).

## Features

- **Native.** Applications compile to machine code, with no browser or script runtime. Windows, input methods, the clipboard, file dialogs and accessibility use the operating system's own interfaces.
- **Lightweight.** An idle 800×600 window uses 28 MB of memory. The `hello` example builds to a 3 MB executable and opens its window within 100 ms on macOS.
- **Fast.** An idle window draws nothing, and a change redraws only the affected region. A full 800×600 frame takes about 0.1 ms; scrolling a 100,000-row list takes about 0.2 ms per frame. See [Performance](https://guirs.io/guides/performance/).
- **Immediate mode.** The interface is a function of the application's state. Widgets return their results where they are called, so `if ui.button("Save").clicked()` is a complete click handler, and application data never needs to be synchronized with the interface.
- **Chained styling.** Layout and appearance are set with chained methods such as `.p(24).gap(12)`. A theme is a set of named colors and sizes, with light and dark variants and five gray scales.
- **40+ UI widgets**, including sortable tables with multiple selection, trees, virtual lists, searchable selects, date and color pickers, dialogs, sheets, menus and toasts.

## Quick start

```toml
[dependencies]
guirs = "0.1.0"
```

```rust
use guirs::{App, Options, Ui};

#[derive(Default)]
struct Counter {
    count: u32,
    name: String,
}

impl App for Counter {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().p(24).gap(12).children(|ui| {
            ui.heading(format_args!("Clicked {} times", self.count));
            if ui.button("Click").primary().clicked() {
                self.count += 1;
            }
            ui.text_input(&mut self.name).placeholder("Name");
            ui.progress((f64::from(self.count) / 10.0).min(1.0)).w(200);
        });
    }
}

fn main() -> Result<(), guirs::Error> {
    guirs::run(Options::default(), Counter::default())
}
```

[Getting started](https://guirs.io/guides/guide/) builds a first application step by step.

## Widgets

| Group | Widgets |
|---|---|
| Text and display | Text, Icon, Image, Avatar, Badge, Alert, Kbd, Skeleton, Spinner, Progress, Empty, Stat, Indicator, Divider, Code Block, Marker, Item, Bubble, Message, Attachment |
| Inputs and controls | Button, Toggle, Toggle Group, Checkbox, Radio, Switch, Slider, Range Slider, Color Picker, Number Input, Text Input, Textarea, Input Group, Input OTP, Select, Combobox, Date Picker, Calendar, Tabs, Sidebar Item, Collapsible, Accordion, Editor |
| Forms and flows | Field, Form, Questionnaire, Steps, Trace |
| Data and charts | List, Table, Tree, Bar Chart, Reorderable, Marquee |
| Popups and menus | Popover, Dialog, Sheet, Drawer, Alert Dialog, Floating Panel, Command Palette, Dropdown Menu, Context Menu, Menu Bar, Toast, Tooltip |
| Navigation and layout | Row, Column, Flow, Grid, Stack, Container, Card, Carousel, Resizable, Scroll, Join, Separator, Spacer, Breakpoint |
| Custom drawing | Canvas, Custom |

Each widget is shown live, with its code and options, at [guirs.io/components](https://guirs.io/components/). On the desktop, run the `catalog` example.

The built-in icons are browsable at [guirs.io/icons](https://guirs.io/icons/). They are also published on their own as [`guirs-icons`](guirs-icons), a crate with no dependencies that provides each icon as geometry or SVG for use with any renderer.

## Documentation

The full documentation is published at [guirs.io](https://guirs.io).

Guides:

- [Getting started](https://guirs.io/guides/guide/)
- [Layout](https://guirs.io/guides/layout/)
- [Theming](https://guirs.io/guides/theming/)
- [Internationalization](https://guirs.io/guides/i18n/)
- [Custom widgets](https://guirs.io/guides/widgets/)
- [Packaging and distribution](https://guirs.io/guides/distribution/)

Project:

- [Design](https://guirs.io/guides/design/): goals, the frame model and API principles
- [Performance](https://guirs.io/guides/performance/): performance budgets and comparisons
- [Roadmap](https://guirs.io/guides/roadmap/): platform support and planned work
- [Versioning](https://guirs.io/guides/versioning/): compatibility guarantees
- [Changelog](CHANGELOG.md)

## Component Showcase

<p>
  <img src="docs/images/storybook-inputs-dark.png" width="49%" alt="Input Group, Input OTP, TextInput, and Stat & Join">
  <img src="docs/images/storybook-code-dark.png" width="49%" alt="Code Block, Trace, Marker & Item, and Bubble & Message">
</p>
<p>
  <img src="docs/images/storybook-nav-dark.png" width="49%" alt="Carousel, Bar Chart, Command Palette, and Questionnaire">
  <img src="docs/images/storybook-media-dark.png" width="49%" alt="RGBA Bitmap Image, Waveform, Cells, and multilingual script shaping">
</p>

## Rendering Backend (CPU or GPU)

GUIRS draws frames on the CPU and presents them with `softbuffer` by default. Enable the optional `gpu` feature to present through `wgpu` (with automatic fallback to CPU if no compatible adapter is available):

```toml
[dependencies]
guirs = { version = "0.1.0", features = ["gpu"] }
```

```rust
use guirs::{Options, RenderBackend};

let cpu = Options::new("My App").cpu();
let gpu = Options::new("My App").gpu();
let auto = Options::new("My App").backend(RenderBackend::Auto); // default
```

On Windows, the `gpu` feature defaults to DX12 when `WGPU_BACKEND` is unset. Override anytime with `WGPU_BACKEND=vulkan` or `WGPU_BACKEND=gl`.

## Commands

```bash
# Build, test, and lint the workspace
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings

# Interactive Storybook (68 stories, responsive layouts, live controls)
cargo run -p guirs-storybook
cargo run -p guirs-storybook -- --story code-block
cargo run -p guirs-storybook --features gpu -- --gpu   # optional wgpu presenter
cargo run -p guirs-storybook --features reload        # live hot-reloading

# Render visual snapshot sheets to target/snapshots/
cargo run -p guirs-snapshots -- storybook
cargo run -p guirs-snapshots -- gallery menu-bar chinese
```

## Examples

```bash
cargo run --release -p guirs --example hello    # text, buttons, a checkbox and an input
cargo run --release -p guirs --example gallery  # every widget, adapting to the width
cargo run --release -p guirs --example catalog  # the widget catalog, one widget per row
cargo run --release -p guirs --example list     # a virtual list of 100,000 rows
cargo run --release -p guirs --example canvas   # canvas animation
cargo run --release -p guirs --example icons    # every built-in icon, searchable
cargo run --release -p guirs --example theme    # appearance, accent, font size, radius, density
cargo run --release -p guirs --example windows  # several windows sharing one application
cargo run --release -p guirs --example overlay  # a click-through always-on-top stopwatch overlay
cargo run --release -p guirs --example i18n --features i18n  # text from Fluent files, switchable live
cargo run --release -p guirs --example multi_agent  # one window per agent, woken from a channel
cargo run --release -p guirs --example profile  # frame cost by content, offscreen, no window
```

## Workspace

The repository builds several crates together:

- [`guirs`](guirs) — the UI framework itself
- [`guirs-render`](guirs-render) — the CPU renderer (no GPU, no shader compiler)
- [`guirs-icons`](guirs-icons) — the built-in icon set as geometry or SVG
- [`guirs-desktop`](guirs-desktop) — desktop integration: single instance, tray icon, global shortcuts
- [`guirs-notify`](guirs-notify) — OS notifications, with click feedback
- [`guirs-test`](guirs-test) — drive an app without a window, find widgets by role, compare snapshots
- [`guirs-bench`](guirs-bench) — frame-time and memory benchmarks against the budgets

## Platforms

| Platform | Minimum | Status |
|---|---|---|
| macOS | 13 | Verified |
| Windows | 10 | Verified |
| Linux | glibc 2.28 | Verified |
| iOS | 16 | Experimental; verified in the simulator |
| Android | 8 (API 26) | Experimental; verified in the emulator |

See the [roadmap](https://guirs.io/guides/roadmap/) for details.

## Contributing

Contributions are welcome. [`CONTRIBUTING.md`](.github/CONTRIBUTING.md) covers the development setup, required checks and conventions. All participants are expected to follow the [code of conduct](.github/CODE_OF_CONDUCT.md). Security issues are reported as described in [`SECURITY.md`](.github/SECURITY.md).

## Acknowledgements

GUIRS would not have been possible without these projects:

- [GPUI](https://www.gpui.rs)
- [shadcn/ui](https://ui.shadcn.com)
- [SwiftUI](https://developer.apple.com/swiftui/)
- [Tailwind CSS](https://tailwindcss.com)
- [HarfRust](https://github.com/harfbuzz/harfrust), [Skrifa](https://github.com/googlefonts/fontations), [zeno](https://github.com/dfrg/zeno), [winit](https://github.com/rust-windowing/winit), [softbuffer](https://github.com/rust-windowing/softbuffer) and [AccessKit](https://accesskit.dev).

## Friends

- [Winc](https://winc.si)
- [DEEIX AI](https://deeix.com), where GUIRS originated
- [LINUX DO](https://linux.do)

## License

Licensed under the [MIT License](LICENSE). The renderer was split out from [Winc](https://github.com/DEEIX-AI/Winc); see [`NOTICE`](NOTICE).
