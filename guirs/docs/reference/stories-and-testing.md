# Stories and testing

English

Reference for how GUIRS is exercised: the runnable stories and Storybook
workshop in `guirs/stories/`, the integration test suite in `guirs/tests/`, and
the doctest harness in `guirs/src/doctest.rs` that keeps the code in the
documentation honest. The source files themselves are the authority; this page
catalogs what each one is for.

## Overview

GUIRS is exercised at three levels, each answering a different question:

- **Stories** (`guirs/stories/`) answer *what the library feels like to
  build with*. Each is a complete program runnable with
  `cargo run -p guirs --example <name>` (some need features, noted below).
- **Integration tests** (`guirs/tests/`) answer *does the library behave as
  documented*. They drive whole applications through the `guirs-test` harness,
  offscreen, asserting on widgets, accessibility, damage and allocation.
- **Doctests** answer *does the documentation still compile and run*. Every
  `///` example in the crate's doc comments, and the code in the `docs/`
  guides, executes against the real library on `cargo test`.

The three levels share one rule: nothing in this crate is demonstrated or
tested against a mock. Examples use the same public API as applications;
tests run real frames; doctests run real frames too.

## Stories

The crate ships thirteen story programs. Shared building blocks live in
`guirs/stories/common/` (catalog, gallery, icons, picture modules), and the
Fluent translation files for the i18n story live in
`guirs/stories/locales/`.

| Story | Demonstrates |
| --- | --- |
| `storybook.rs` | Interactive Storybook workshop with 42 stories, live controls, actions log, docs/code snippets, viewport presets, and theme switching (`stories/storybook/stories.rs`). |
| `hello.rs` | Basic widgets: a counter, a checkbox, text entry and a send button in a minimal `App`. |
| `catalog.rs` | The widget catalog, one widget per row, with tags and search (`common/catalog.rs` holds the shared UI). |
| `gallery.rs` | The widget gallery composed in a single window: templates, zones and a masonry layout (`common/gallery.rs`). |
| `icons.rs` | Every built-in icon in a searchable grid; clicking an icon copies its name (`common/icons.rs`). |
| `list.rs` | A virtual list of 100,000 rows: culling, row reuse and `reveal`. |
| `canvas.rs` | Recording draw commands with `ui.canvas` and animating at the refresh rate. |
| `overlay.rs` | A stopwatch in an overlay: an undecorated window that stays above others, shows what is behind it around its rounded shape, and lets the pointer through while locked. |
| `windows.rs` | Notes edited in their own windows, plus a settings window that restyles them all — the multi-window API. |
| `theme.rs` | Switching appearance, grays, accent, font size, radius and density at runtime, with custom swatches. |
| `i18n.rs` | Application text from Fluent files in the user's language, switchable while running. Run with `--features i18n`. |
| `multi_agent.rs` | A multi-agent launcher: each agent runs a task in its own window, reporting progress from a background thread through a channel that wakes the application; the coordinator can reopen a closed agent's window. |
| `profile.rs` | Offscreen frame-cost measurement (no window, no GPU): separates layout, text shaping, vector fill and memory bandwidth, and shows what damage tracking saves. Run with `--release`. |

Most examples open a real window. `profile.rs` is the exception: it draws
offscreen and prints timings, which is why it is run in release mode.

## Tests

The suite lives in `guirs/tests/` and is organized in two tiers.

### Standalone test programs

Four test binaries at the top of `guirs/tests/` each earn their own program:

| File | Contract |
| --- | --- |
| `tests/chrome.rs` | The contract every control keeps, whatever it looks like: pointer registration, Tab stop and the description for assistive technology. Each control goes through `Ui::chrome`, so the file walks the simple controls and asks the same questions of all of them. |
| `tests/damage.rs` | That a change to what a kind holds is damage, and that no change is not. Content kinds hash what they hold; these tests check that a new string repaints and the same string stays put. |
| `tests/i18n.rs` | Translations in Fluent files: lookup, fallback, checks, and the language switch that the framework's own text follows. Gated on `#[cfg(feature = "i18n")]`. |
| `tests/zero_alloc.rs` | That a settled frame allocates nothing, using a counting global allocator. |

`tests/fixtures/` holds binary assets the image tests need (e.g. `red.jpg`).

### Integration modules

`guirs/tests/integration/` contains the per-area tests, built as **one**
program (`tests/integration/main.rs`) so that a change links and starts one
test binary instead of one per file. `main.rs` declares `mod common;` plus one
module per area:

`access`, `accordion`, `actions`, `api`, `avatar`, `bidi`, `breadcrumb`,
`calendar`, `color_picker`, `combobox`, `controls`, `custom_widgets`,
`description_list`, `design`, `dialog`, `drawer`, `dropdown_menu`, `editing`,
`floating_panel`, `focus`, `focus_return`, `font_inheritance`, `form`,
`frame`, `icons`, `ime`, `interaction`, `jpeg`, `keys`, `layout_model`,
`local`, `locale`, `menu_bar`, `modal_focus`, `nesting`, `number`,
`pagination`, `parallel`, `partial`, `password`, `paths`, `pointer_dnd`,
`popups`, `radio_group`, `requests`, `resizable`, `rich_text`,
`rounded_clip`, `scroll_smooth`, `scrollbars`, `select`, `selection`,
`sheet`, `skeleton`, `sorting`, `states`, `steps`, `stick_to_end`,
`submenu`, `table_selection`, `theme`, `toggle`, `tree`, `values`,
`variants`, `webp`, `widgets`, `windows`, `zoom`.

The module names map one-to-one onto the areas of the library: one module per
widget family (`widgets.rs`, `controls.rs`, `tree.rs`, …), one per platform
or framework service (`access.rs`, `ime.rs`, `locale.rs`, …), and one per
cross-cutting property (`layout_model.rs`, `focus_return.rs`,
`table_selection.rs`, …). File names, not headers, are the index: a test
module is named for the area it pins down.

`common.rs` holds the shared setup. Tests drive whole apps through
`guirs-test`, not through widgets in isolation:

- `window(app)` runs an app in a 400 × 300 window, the size most tests are
  written for; `sized(app, w, h)` picks another size.
- The returned `Harness` drives frames, synthesizes pointer and keyboard
  input, and exposes the accessibility tree (checked against
  `accesskit_consumer`).
- Helpers such as `rect_center(r)` locate widgets from the `Response::rect()`
  values the app records.

A typical module defines one small `App` whose `ui` builds the widgets under
test, keeps their `Response` rects in fields, and then asserts on geometry,
state changes, key handling and the accessibility tree across driven frames.
`access.rs` is the largest example of the pattern; `widgets.rs` shows it in
miniature.

## Doctests

Doc comments are executable. Two mechanisms run them:

- **`guirs::doctest`** (`guirs/src/doctest.rs`) runs doc examples offscreen
  for two frames, so a `///` snippet that builds UI is not only compiled but
  executed:
  - `doctest::show(ui)` runs the interface declared by a closure;
  - `doctest::run(app)` runs an app's `update`, then two frames of its
    interface in a 400 × 300 `Offscreen` target (frames are skipped when no
    font can be found);
  - `doctest::update(f)` runs `f` as `App::update` with the main window open.
  Around twenty modules use this — `button.rs`, `container.rs`, `menu.rs`,
  `table.rs`, `scroll.rs` and others — usually hidden behind `# ` lines:

  ```rust
  /// # guirs::doctest::show(move |ui| {
  /// if ui.action(Command::Rescan) {
  ///     // Scan again.
  /// }
  /// ui.button("Rescan").icon(IconName::Refresh).action(Command::Rescan);
  /// # });
  /// ```
- **The `docs/` guides as doctests.** `src/lib.rs` has a `#[cfg(doctest)]`
  module that `include_str!`s each guide — `guide.md`, `layout.md`,
  `theming.md`, `widgets.md`, `distribution.md`, `i18n.md` (feature-gated) —
  plus the `zh-CN/` translations of the first four, so the tutorial prose and
  its code blocks are tested by `cargo test` like any other code.

The effect is that snippets cannot drift: a signature change that breaks a doc
example, a guide, or a translated guide fails the build.

## Where to go next

- `docs/testing.md` — the tutorial: how to write a test with `guirs-test`,
  step by step, from setup through the pointer, keyboard and frames.
- `docs/reference/widgets-basic.md` and its siblings — the widget API that
  the examples and tests exercise.
- `docs/guide.md` — the guide whose code is run as a doctest on every
  `cargo test`.
- `guirs-test/` — the harness crate itself, for the full `Harness` and
  `Setup` API.
