# Theming, styling and support modules

English

Reference for how GUIRS applications are themed and styled, and for the support
modules that surround the widget layer: internationalization and the framework's
own text, stable widget ids, calendar dates and times of day, the accessibility
tree, and the action and keymap system.

The public surface lives in `guirs/src/theme.rs`, `guirs/src/style.rs`,
`guirs/src/i18n.rs`, `guirs/src/locale.rs`, `guirs/src/id.rs`,
`guirs/src/date.rs`, `guirs/src/access.rs` and `guirs/src/action.rs`. All
signatures below are taken from the source.

## Overview

- **Theme** (`Theme`, `BaseColor`). A copyable record of design tokens — colors,
  font sizes, control heights, radii, spacing, motion. Applications start from
  `Theme::light()` or `Theme::dark()`, adjust it with builder methods, and set
  the result with `Options::theme` or `Ui::set_themes`. A window keeps a light
  and a dark theme and picks one by the appearance setting; its text size
  (`TextScale`) is applied to both with `Theme::with_text_scale`.
- **Style** (`Style` and friends). Layout and appearance values for containers:
  direction, sizing, padding, gap, alignment, background, gradient, border,
  radius, shadow, focus ring and opacity. `Style::row()` and its builder methods
  are accepted by `Ui::container`, `Ui::row`, `Ui::column` and every other
  container.
- **Internationalization** (`i18n`). Application text is written in Fluent
  files (`.ftl`), one or more per language, installed as a `Translations` catalog
  at startup. The `t!` macro looks messages up lazily, at display time. The
  framework's own text (alert buttons, calendar headings, edit menus) is not
  Fluent: it is the `Locale` record, with built-in values for English, Chinese
  (Simplified and Traditional), Japanese and Korean, overridable field by field.
- **Ids** (`Id`). Widgets get a stable id each frame, derived from their parent
  and their position or key; `Id` is an opaque handle used for focus, hit
  testing and the accessibility tree.
- **Dates** (`Date`, `Time`). Proleptic Gregorian calendar dates and times of
  day to the minute, without time zones: the values of `Ui::calendar`,
  `Ui::date_picker` and `Ui::time_input`.
- **Accessibility** (`access`). Widgets record an `Access` node while they are
  built; the tree is assembled as an AccessKit `TreeUpdate` only while assistive
  technology is on. Requests from assistive technology come back through
  `Context::accessibility_action`.
- **Actions** (`Action`, `Keymap`). Commands declared with the `actions!` macro,
  triggered by key bindings, buttons and menu items, resolved through a
  process-wide `Keymap`.

## Public API

### `Theme`

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Theme {
    /* colors */
    pub background: Color,          pub foreground: Color,
    pub surface: Color,             pub muted: Color,
    pub muted_foreground: Color,    pub border: Color,
    pub border_strong: Color,       pub accent: Color,
    pub accent_hover: Color,        pub accent_active: Color,
    pub accent_foreground: Color,   pub secondary: Color,
    pub secondary_foreground: Color, pub danger: Color,
    pub danger_hover: Color,        pub danger_active: Color,
    pub danger_foreground: Color,   pub success: Color,
    pub success_foreground: Color,  pub warning: Color,
    pub warning_foreground: Color,  pub ring: Color,
    pub shadow: Color,              pub scrim: Color,
    pub tooltip: Color,             pub tooltip_foreground: Color,
    pub selection: Color,
    /* type */
    pub font_size: f32,             pub font_size_sm: f32,
    pub font_size_heading: f32,     pub font_size_title: f32,
    pub text_scale: f32,
    /* shape and rhythm */
    pub radius_sm: f32,             pub radius: f32,
    pub radius_lg: f32,
    pub control_height_sm: f32,     pub control_height: f32,
    pub control_height_lg: f32,     pub row_height: f32,
    pub spacing: f32,               pub motion: f32,
    pub disabled_opacity: f32,
}
```

New fields may be added, so end struct literals with `..Theme::light()` or
`..Theme::dark()`. `font_size` is 13 on macOS and 14 elsewhere; `text_scale`
records how far the sizes have been scaled beyond that (1.0 unscaled).

Methods:

```rust
impl Theme {
    pub fn light() -> Theme;
    pub fn dark() -> Theme;
    pub fn is_dark(&self) -> bool;                       // background luminance < 0.5

    pub fn with_base_color(self, base: BaseColor) -> Theme;  // #[must_use]
    pub fn with_accent(self, accent: Color) -> Theme;        // #[must_use]
    pub fn with_font_size(self, size: impl Length) -> Theme; // #[must_use]
    pub fn with_text_scale(self, scale: f32) -> Theme;       // #[must_use]
    pub fn text_size(&self, size: impl Length) -> f32;
    pub fn with_radius(self, radius: impl Length) -> Theme;  // #[must_use]
    pub fn compact(self) -> Theme;                           // #[must_use]
}
```

- `with_base_color` sets the grays (backgrounds, text, borders, muted fills,
  secondary, tooltip) from a Tailwind-like family; accents stay as they are.
- `with_accent` derives `accent_hover`, `accent_active`, `accent_foreground`
  (white or black, whichever reaches WCAG 4.5:1), `ring` and `selection`.
- `with_font_size` sets the body size and scales the other font sizes in
  proportion, to whole pixels; control and row heights grow with larger text
  and stay with smaller (they are made for text up to 14 px).
- `with_text_scale` scales text like a system text-size setting, from 0.5 to 3.
  It *replaces* the theme's `text_scale`, so a theme taken from `Ui::theme`
  (which already includes the system's text size) is not scaled twice. Body and
  smaller sizes scale in proportion; larger sizes grow by as many *pixels* as
  body text, so headings grow less; heights grow by as many pixels too.
- `text_size` applies the same scaling to an arbitrary size, the way text sizes
  set on text and containers go through.
- `with_radius` sets the base radius, scaling `radius_sm` (× 2/3) and
  `radius_lg` (× 5/3) with it; 0 gives square corners.
- `compact` returns a denser variant: heights × 7/8, spacing × 3/4, same fonts.

`Theme::blend(&self, to: &Theme, t: f32) -> Theme` is `pub(crate)`: it fades the
colors from one theme to another during theme transitions.

### `BaseColor`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum BaseColor { Neutral, Stone, #[default] Zinc, Gray, Slate }
```

A family of grays for `Theme::with_base_color`; the default themes are zinc.

### Selecting and scoping themes

On `Options` (at startup), `Ui` (effective immediately) and `Context`:

```rust
impl Options {
    pub fn theme(self, theme: Theme) -> Options;
    pub fn themes(mut self, light: Theme, dark: Theme) -> Options;
}

impl Ui<'_> {
    pub fn theme(&self) -> Theme;
    pub fn set_theme(&mut self, theme: Theme);            // both appearances
    pub fn set_themes(&mut self, light: Theme, dark: Theme);
    pub fn set_appearance(&mut self, appearance: Appearance);
    pub fn set_text_scale(&mut self, scale: TextScale);
    pub fn with_theme<R>(&mut self, theme: Theme, f: impl FnOnce(&mut Ui<'a>) -> R) -> R;
}

impl Context {
    pub fn theme(&self) -> &Theme;
    pub fn set_theme(&mut self, theme: Theme);
    pub fn set_themes(&mut self, light: Theme, dark: Theme);
    pub fn set_appearance(&mut self, appearance: Appearance);
    pub fn set_text_scale(&mut self, scale: TextScale);
}
```

`Appearance` and `TextScale` are public enums from `guirs`:

```rust
#[derive(...)] #[non_exhaustive]
pub enum Appearance { #[default] System, Light, Dark }

#[derive(...)] #[non_exhaustive]
pub enum TextScale { #[default] System, Fixed(f32) }
```

`Ui::with_theme` builds and paints what `f` adds with `theme` while the rest of
the window keeps the app's theme. The scoped theme follows appearance changes
and transitions, and is shown at the window's text size.

### `Style` and styling types

All lengths are logical pixels; every `impl Length` parameter accepts `f32`,
`f64`, `i32`, `u32` or `usize` literals:

```rust
pub trait Length: Copy { fn px(self) -> f32; }
```

```rust
pub enum Sizing { Fit, Grow(f32), Fixed(f32), Percent(f32) }
impl Sizing { pub const FILL: Sizing; }          // Grow(1.0)
impl<L: Length> From<L> for Sizing               // a plain length is Fixed
```

```rust
pub enum Direction { Row, Column, Stack }

pub enum Align { Start, Center, End, Between, Stretch, Baseline, Around, Evenly }
```

`Between` applies only along the layout direction; `Stretch` and `Baseline`
only across it; elsewhere they act as `Start`.

```rust
pub struct Edges { pub left: f32, pub right: f32, pub top: f32, pub bottom: f32 }
impl Edges { pub fn all(v: impl Length) -> Edges; pub fn xy(x: impl Length, y: impl Length) -> Edges; }

pub struct Inset { pub left: Option<f32>, pub right: Option<f32>, pub top: Option<f32>, pub bottom: Option<f32> }
```

Shadows and gradients:

```rust
pub struct Shadow { pub blur: f32, pub offset: f32, pub color: Color }

pub struct BoxShadow { /* blur, offset: (f32, f32), spread: f32, color — fields are private */ }
impl BoxShadow {
    pub fn new(blur: impl Length, color: Color) -> Self;
    pub fn offset(self, x: impl Length, y: impl Length) -> Self;
    pub fn spread(self, distance: impl Length) -> Self;
}

pub struct Gradient { /* shape, colors, stop positions — fields are private */ }
impl Gradient {
    pub fn linear(angle: f32, from: Color, to: Color) -> Gradient;  // degrees, clockwise from up
    pub fn radial(from: Color, to: Color) -> Gradient;
    pub fn via(self, color: Color) -> Gradient;    // middle stop, halfway by default
    pub fn from_at(self, at: f32) -> Gradient;     // hold the first color until `at` (0–1)
    pub fn via_at(self, at: f32) -> Gradient;
    pub fn to_at(self, at: f32) -> Gradient;       // hold the last color after `at`
}
```

A `Gradient` holds up to three stops (colors at 8 bits per channel, positions
in 1/65535); for more stops, draw with `Painter::fill_gradient`.

```rust
#[derive(...)] #[non_exhaustive] pub enum BorderStyle { #[default] Solid, Dashed, Dotted }
```

`Style` itself:

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Style {
    pub direction: Direction,
    pub width: Sizing, pub height: Sizing,
    pub min_width: f32, pub max_width: f32,      // min wins over max
    pub min_height: f32, pub max_height: f32,
    pub padding: Edges, pub gap: f32,
    pub main: Align, pub cross: Align,
    pub background: Option<Color>,
    pub gradient: Option<Gradient>,
    pub radius: Corners,
    pub border: Option<(f32, Color)>,
    pub border_sides: [Option<(f32, Color)>; 4], // (top, right, bottom, left)
    pub border_style: BorderStyle,
    pub clip: bool,
    pub shadow: Option<Shadow>,                  // vertical offset
    pub shadow_offset_x: f32, pub shadow_spread: f32,
    pub ring: Option<(f32, Color)>,              // focus ring outside the border
    pub opacity: f32,
    pub wrap: bool, pub column_min: f32,
    pub align_self: Option<Align>, pub justify_self: Option<Align>,
    pub aspect_ratio: Option<f32>,
    pub gap_x: Option<f32>, pub gap_y: Option<f32>,
    pub layout_priority: f32,
    pub columns: u32, pub col_span: u32,
    pub offset: (f32, f32),
    pub margin: Edges,
    pub absolute: bool, pub inset: Inset,
}
```

End struct literals with `..Style::default()`. Constructors and the builder
methods (all taking and returning `Style`):

```rust
impl Style {
    pub fn row() -> Style;            // children centered vertically
    pub fn column() -> Style;
    pub fn stack() -> Style;          // on top of each other
    pub fn grid_cols(columns: u32) -> Style;   // full-width, `columns` equal columns
    pub fn grid(column_min: impl Length) -> Style; // as many columns as fit

    // sizing
    pub fn w(self, width: impl Into<Sizing>) -> Style;
    pub fn h(self, height: impl Into<Sizing>) -> Style;
    pub fn size(self, width: impl Into<Sizing>, height: impl Into<Sizing>) -> Style;
    pub fn w_fill(self) -> Style;  pub fn w_fit(self) -> Style;
    pub fn h_fill(self) -> Style;  pub fn h_fit(self) -> Style;
    pub fn fill(self) -> Style;
    pub fn min_w(self, size: impl Length) -> Style;  pub fn max_w(self, size: impl Length) -> Style;
    pub fn min_h(self, size: impl Length) -> Style;  pub fn max_h(self, size: impl Length) -> Style;

    // padding and margin
    pub fn p(self, padding: impl Length) -> Style;
    pub fn px(self, padding: impl Length) -> Style;
    pub fn py(self, padding: impl Length) -> Style;
    pub fn pt(self, padding: impl Length) -> Style;
    pub fn pr(self, padding: impl Length) -> Style;
    pub fn pb(self, padding: impl Length) -> Style;
    pub fn pl(self, padding: impl Length) -> Style;
    pub fn padding(self, padding: Edges) -> Style;
    pub fn m(self, margin: impl Length) -> Style;
    pub fn mx(self, margin: impl Length) -> Style;
    pub fn my(self, margin: impl Length) -> Style;
    pub fn mt(self, margin: impl Length) -> Style;
    pub fn mr(self, margin: impl Length) -> Style;
    pub fn mb(self, margin: impl Length) -> Style;
    pub fn ml(self, margin: impl Length) -> Style;
    pub fn margin(self, margin: Edges) -> Style;

    // absolute positioning
    pub fn absolute(self) -> Style;
    pub fn top(self, distance: impl Length) -> Style;
    pub fn right(self, distance: impl Length) -> Style;
    pub fn bottom(self, distance: impl Length) -> Style;
    pub fn left(self, distance: impl Length) -> Style;
    pub fn inset(self, distance: impl Length) -> Style;
    pub fn inset_x(self, distance: impl Length) -> Style;
    pub fn inset_y(self, distance: impl Length) -> Style;

    // flow and alignment
    pub fn gap(self, gap: impl Length) -> Style;
    pub fn gap_x(self, gap: impl Length) -> Style;
    pub fn gap_y(self, gap: impl Length) -> Style;
    pub fn justify_start(self) -> Style;
    pub fn justify_center(self) -> Style;
    pub fn justify_end(self) -> Style;
    pub fn justify_between(self) -> Style;
    pub fn justify_around(self) -> Style;
    pub fn justify_evenly(self) -> Style;
    pub fn items_start(self) -> Style;
    pub fn items_center(self) -> Style;
    pub fn items_end(self) -> Style;
    pub fn items_stretch(self) -> Style;
    pub fn items_baseline(self) -> Style;
    pub fn self_start(self) -> Style;
    pub fn self_center(self) -> Style;
    pub fn self_end(self) -> Style;
    pub fn self_stretch(self) -> Style;
    pub fn justify_self_start(self) -> Style;
    pub fn justify_self_center(self) -> Style;
    pub fn justify_self_end(self) -> Style;
    pub fn justify_self_stretch(self) -> Style;
    pub fn center(self) -> Style;
    pub fn flex_row(self) -> Style;
    pub fn flex_col(self) -> Style;
    pub fn flex_wrap(self) -> Style;
    pub fn flex_nowrap(self) -> Style;
    pub fn layout_priority(self, priority: f32) -> Style;
    pub fn col_span(self, columns: u32) -> Style;
    pub fn offset(self, x: impl Length, y: impl Length) -> Style;
    pub fn aspect_ratio(self, ratio: f32) -> Style;

    // appearance
    pub fn bg(self, color: Color) -> Style;
    pub fn bg_gradient(self, gradient: Gradient) -> Style;
    pub fn rounded(self, radius: impl Length) -> Style;
    pub fn rounded_t(self, radius: impl Length) -> Style;
    pub fn rounded_r(self, radius: impl Length) -> Style;
    pub fn rounded_b(self, radius: impl Length) -> Style;
    pub fn rounded_l(self, radius: impl Length) -> Style;
    pub fn rounded_tl(self, radius: impl Length) -> Style;
    pub fn rounded_tr(self, radius: impl Length) -> Style;
    pub fn rounded_br(self, radius: impl Length) -> Style;
    pub fn rounded_bl(self, radius: impl Length) -> Style;
    pub fn border(self, width: impl Length, color: Color) -> Style;   // whole physical pixels
    pub fn border_t(self, width: impl Length, color: Color) -> Style;
    pub fn border_r(self, width: impl Length, color: Color) -> Style;
    pub fn border_b(self, width: impl Length, color: Color) -> Style;
    pub fn border_l(self, width: impl Length, color: Color) -> Style;
    pub fn border_x(self, width: impl Length, color: Color) -> Style;
    pub fn border_y(self, width: impl Length, color: Color) -> Style;
    pub fn border_dashed(self) -> Style;
    pub fn border_dotted(self) -> Style;
    pub fn border_solid(self) -> Style;
    pub fn border_none(self) -> Style;
    pub fn overflow_hidden(self) -> Style;
    pub fn overflow_visible(self) -> Style;
    pub fn shadow(self, blur: impl Length, offset: impl Length, color: Color) -> Style;
    pub fn box_shadow(self, shadow: BoxShadow) -> Style;
    pub fn ring(self, width: impl Length, color: Color) -> Style;
    pub fn opacity(self, opacity: f32) -> Style;

    // conditionals and theme helpers
    pub fn when(self, condition: bool, f: impl FnOnce(Style) -> Style) -> Style;
    pub fn when_some<T>(self, value: Option<T>, f: impl FnOnce(Style, T) -> Style) -> Style;
    pub fn focus_ring(self, theme: &Theme, t: f32) -> Style;
    pub fn item(theme: &Theme, lit: f32) -> Style;
    pub fn dimmed(self, theme: &Theme, disabled: bool) -> Style;
}
```

- `focus_ring` adds the theme's ring at strength `t` (0–1) at width
  `Theme`-derived `FOCUS_RING` = 3.0 logical px, following the corner radius;
  it goes inside the box where the window's edge or a scroll area would cut it.
- `item` is a row as in a menu, list, tree, sidebar or accordion: the theme's
  `row_height` (grown with larger text), a small radius, 8 px horizontal padding
  (`ITEM_PADDING`), and the muted fill at strength `lit` (0–1).
- `dimmed` fades the subtree to `theme.disabled_opacity` when `disabled`.

`Look` and the `blend_color` / `blend_line` / `blend_gradient` /
`blend_shadow` helpers are `pub(crate)`: they carry the appearance fields an
interaction state (hover, pressed, focus) changes, and blend them during style
transitions.

### `i18n` — application translations

Available with the `i18n` feature. Fluent files (`.ftl`), one or more per
language, are shared by the whole process:

```rust
pub struct Translations { /* private */ }
impl Default for Translations { ... }

impl Translations {
    pub fn new() -> Translations;
    pub fn add(mut self, tag: &str, file: impl Into<Cow<'static, str>>) -> Translations;
    pub fn locale(mut self, tag: &str, locale: Locale) -> Translations;
    pub fn check(&self) -> Vec<String>;
    pub fn install(self);
}
```

- The first language added is the *source* language; a message missing from
  another language falls back to it, and a message missing from both shows its
  id.
- `locale` attaches the framework's own `Locale` for a language without a
  built-in one; built-in languages need nothing.
- `check` returns one line per problem (files that do not parse, messages a
  language lacks or that the source lacks, mismatched variables), for use in a
  test.
- `install` makes these the process's translations and picks the first of the
  user's `preferred_languages()` the catalog includes, or the source language.

```rust
pub fn language() -> Option<String>;      // current tag, None before install
pub fn languages() -> Vec<String>;        // installed tags, source first
pub fn set_language(tag: &str) -> bool;   // prefer Ui::set_language inside an app
```

Messages are looked up at display time, so widgets show them without an
intermediate `String`:

```rust
pub struct Message<'a> { /* id, args — private */ }
pub struct Arg<'a>(/* FluentValue */);
impl From for Arg<'_>: i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64, &str, &String, String

impl<'a> Message<'a> {
    pub fn new(id: &'a str) -> Message<'a>;              // "message.attribute" selects an attribute
    pub fn arg(mut self, name: &'a str, value: impl Into<Arg<'a>>) -> Message<'a>;
}
impl fmt::Display for Message<'_>;
```

The `t!` macro builds them:

```rust
t!($id $(, $name:ident = $value:expr)* $(,)?)
// t!("save")                  → Message::new("save")
// t!("greeting", name = "Ada") → Message::new("greeting").arg("name", "Ada")
```

`Ui::set_language(&mut self, tag: &str) -> bool` switches the installed
translations *and* the framework's own text in every window, returning whether
a language matched.

### `Locale` — the framework's own text

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Locale {
    /* dialog and edit-menu text */
    pub ok: &'static str,           pub cancel: &'static str,
    pub cut: &'static str,          pub copy: &'static str,
    pub paste: &'static str,        pub select_all: &'static str,
    pub decrease: &'static str,     pub increase: &'static str,
    pub clear: &'static str,        pub close: &'static str,
    pub show_password: &'static str, pub hide_password: &'static str,
    pub search: &'static str,       pub no_results: &'static str,
    pub create: &'static str,       // with {text}
    /* calendar and time */
    pub months: [&'static str; 12],       // January first
    pub weekdays: [&'static str; 7],      // Monday first
    pub month_heading: &'static str,      // with {month} and {year}
    pub week_starts_on_sunday: bool,
    pub previous_month: &'static str,     pub next_month: &'static str,
    pub twelve_hour_clock: bool,          pub day_period_first: bool,
    pub am: &'static str,           pub pm: &'static str,
    pub hour: &'static str,         pub minute: &'static str,
    pub day_period: &'static str,
    /* pagination, steps, pickers, color picker, file dialogs */
    pub pagination: &'static str,   pub previous_page: &'static str,
    pub next_page: &'static str,    pub page: &'static str,      // with {page}
    pub current_page: &'static str, // with {page}
    pub breadcrumb: &'static str,   pub steps: &'static str,
    pub step_done: &'static str,    pub step_failed: &'static str, // with {step}
    pub pick_date: &'static str,    pub pick_date_range: &'static str,
    pub minimum: &'static str,      pub maximum: &'static str,
    pub saturation_brightness: &'static str, pub hue: &'static str,
    pub opacity: &'static str,
    pub open_file: &'static str,    pub open_folder: &'static str,
    pub save_file: &'static str,
}
```

The struct is `#[non_exhaustive]`; new fields may be added. Constructors:

```rust
impl Locale {
    pub const fn en() -> Locale;      // default
    pub const fn zh_cn() -> Locale;
    pub const fn zh_tw() -> Locale;
    pub const fn ja() -> Locale;
    pub const fn ko() -> Locale;
    pub fn for_language(tag: &str) -> Option<Locale>;
    pub fn system() -> Locale;
}
impl Default for Locale { ... }       // Locale::en()

pub fn preferred_languages() -> Vec<String>;
```

- `for_language` matches a tag such as `"en-US"`, `"zh-Hans-CN"` or `"ja"`.
  Chinese tags with `Hant`, `TW`, `HK` or `MO` get Traditional Chinese, other
  Chinese tags Simplified. Case is ignored and `_` separates as `-` does.
- `system` returns the built-in locale for the first preferred language that
  has one, or English.
- `preferred_languages` returns the user's preferred language tags,
  most preferred first, from the system's language settings (the browser on the
  web); empty when the system does not say.

Set it with `Options::locale(self, locale: Locale) -> Options`,
`Ui::set_locale(&mut self, locale: Locale)` (effective immediately) or
`Ui::locale(&self) -> Locale`; individual fields may be overridden before
passing it on. Application text is not translated by `Locale` — that is
`i18n`'s job.

### `Id` — stable widget ids

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Id(/* private u64 */);
```

A widget id, stable across frames: derived from the parent id and a position or
explicit key, hashed with a 64-bit multiplicative `FxHash`. There is no public
constructor; widgets expose their id through their response, and the type is a
comparable, hashable handle for focus, hit testing and the accessibility tree.
`IdMap` and `IdSet` (hash maps and sets pre-hashed with `FxHasher`) are
`pub(crate)` per-frame caches.

### `Date` and `Time`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date { /* year: i32, month: u8, day: u8 — private */ }

impl Date {
    pub const fn new(year: i32, month: u8, day: u8) -> Option<Date>;
    pub fn today() -> Date;                       // system time zone
    pub const fn year(self) -> i32;               // 1–9999
    pub const fn month(self) -> u8;               // 1–12
    pub const fn day(self) -> u8;                 // 1–31
    pub const fn weekday(self) -> u8;             // 0 = Monday … 6 = Sunday
    pub const fn days_until(self, other: Date) -> i64;
    pub const fn add_days(self, days: i64) -> Date;
    pub const fn add_months(self, months: i32) -> Date;
}
impl fmt::Display for Date;                       // "2024-02-29"

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Time { /* hour: u8, minute: u8 — private */ }

impl Time {
    pub const fn new(hour: u8, minute: u8) -> Option<Time>;   // hour < 24, minute < 60
    pub const fn hour(self) -> u8;                // 0–23
    pub const fn minute(self) -> u8;              // 0–59
}
impl fmt::Display for Time;                       // "09:05"
```

`Date::new` returns `None` when there is no such day or the year is outside
1–9999. `add_days` and `add_months` clamp to the supported years; `add_months`
maps a missing day (January 31 + 1 month) to the month's last day. Ordered by
time; both are the values of the calendar, date picker and time input widgets.

### Accessibility

Widgets record their description as they are built; the tree is assembled only
while assistive technology is on. The public surface, on `Context`:

```rust
impl Context {
    /// This frame's accessibility tree as a full AccessKit tree update.
    pub fn accessibility(&self) -> accesskit::TreeUpdate;

    /// Performs an action requested by assistive technology and returns
    /// whether it is supported.
    pub fn accessibility_action(&mut self, request: accesskit::ActionRequest) -> bool;
}
```

`accessibility_action` supports `Action::Click`, `Action::Focus`,
`Action::SetValue` (text, or a number for spin buttons) and
`Action::Increment` / `Action::Decrement` (a slider steps with Up / Down).
Requests apply next frame, in the order they arrived, each to its own target,
and are dropped when their target is hidden behind a modal. Typed input and
pointer clicks of the same pass go first.

The roles advertise the actions they support: buttons, checkboxes, radio
buttons, switches, options, menu items, tabs, links, tree items and comboboxes
accept click and focus; text inputs accept focus and set-value; sliders and
spin buttons accept focus, set-value, increment and decrement. Disabled
controls accept only focus when they keep it, and read-only inputs never accept
`SetValue`.

The `Access` record itself and the `AccessRequest` queue are `pub(crate)`;
applications and hosts interact through the two `Context` methods above and the
`guirs::accesskit` re-export.

### Actions and keymaps

```rust
pub trait Action: Copy + Eq + 'static {
    fn name(self) -> &'static str;        // keymap name, unique within the type,
                                          // without spaces, `=` or `,`
    fn all() -> &'static [Self];          // declaration order
}
```

The `actions!` macro declares an enum of actions with their names and derives
`Debug`, `Clone`, `Copy`, `PartialEq`, `Eq` and `Hash`:

```rust
guirs::actions! {
    $(#[$meta])*
    $vis enum $name {
        $($(#[$variant_meta])* $variant:ident = $text:literal),* $(,)?
    }
}
```

```rust
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Keymap { /* bindings: Vec<(Shortcut, ActionKey)> — private */ }

impl Keymap {
    pub fn new() -> Keymap;
    #[must_use]
    pub fn bind<A: Action>(mut self, key: &str, action: A) -> Keymap;
    pub fn keys<A: Action>(&self, action: A) -> impl Iterator<Item = Shortcut> + '_;
    pub fn with_overrides<A: Action>(&self, text: &str) -> (Keymap, Vec<KeymapProblem>);
    pub fn to_text<A: Action>(&self) -> String;
}
```

- `bind` parses `key` with `Shortcut::parse` (e.g. `"mod-s"`, `"f5"`) and takes
  it from any other action. In debug builds it panics on an unreadable or taken
  key; release builds skip unreadable keys.
- `keys` returns the action's keys that exist on this platform, in binding
  order; an action may have several shortcuts.
- `with_overrides` reads lines `name = key, key` (blank lines and `#` comments
  ignored; no keys unbinds the action) and returns the new keymap plus the
  unusable lines. A key taken from another action is reported and moved.
- `to_text` writes the bindings in the format `with_overrides` reads.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum KeymapProblem {
    Syntax { line: usize },
    UnknownAction { line: usize, name: String },
    UnknownKey { line: usize, key: String },
    Taken { line: usize, key: String, other: &'static str },
}
impl fmt::Display for KeymapProblem;   // e.g. "line 1: unknown key `hyper-x`"
impl std::error::Error for KeymapProblem {}
```

On `Ui`:

```rust
impl Ui<'_> {
    pub fn action<A: Action>(&self, action: A) -> bool;
    pub fn trigger<A: Action>(&mut self, action: A);
    pub fn set_action_enabled<A: Action>(&mut self, action: A, enabled: bool);
    pub fn key_for<A: Action>(&self, action: A) -> Option<Shortcut>;
    pub fn keymap(&self) -> &Keymap;
    pub fn set_keymap(&mut self, keymap: Keymap);
}
```

- `action` reports whether `action` was triggered by a key, a bound widget or
  `Ui::trigger` — once, even if the button is declared later; disabled actions
  are never reported; keys are ignored while a focused widget handles them and
  while a modal dialog is open unless the call is inside it.
- `trigger` triggers `action`; `Ui::action` reports it in the next build pass,
  within the same frame.
- `set_action_enabled` enables or disables `action`, including its keys and
  bound widgets; declare it every frame before the widgets that use it.
- `key_for` returns the first key of the action on this platform, for showing
  hints; `keymap` and `set_keymap` read and replace the keymap, which is shared
  by all windows. Set it at startup with
  `Options::keymap(self, keymap: Keymap) -> Options`.

## Usage

### A custom theme

```rust
use guirs::{BaseColor, Color, Theme};

let accent = Color::hex(0x16a34a);
let light = Theme::light()
    .with_base_color(BaseColor::Stone)
    .with_accent(accent)
    .with_font_size(15.0)
    .with_radius(8.0);
let dark = Theme::dark()
    .with_base_color(BaseColor::Stone)
    .with_accent(accent);
let options = guirs::Options::new("Notes").themes(light, dark);
```

### Appearance, text size and scoped themes

```rust
if ui.select(&mut appearance, &[
    (Appearance::System, "System"),
    (Appearance::Light, "Light"),
    (Appearance::Dark, "Dark"),
]).changed() {
    ui.set_appearance(appearance);
}

// A sidebar with smaller text and lower controls, at the window's text size.
let compact = ui.theme().compact().with_font_size(12);
ui.with_theme(compact, |ui| {
    ui.text_input(&mut query).placeholder("Search");
});
```

### A toolbar style

```rust
fn toolbar(t: &guirs::Theme) -> guirs::Style {
    guirs::Style::row()
        .w_fill()
        .px(16)
        .py(8)
        .gap(8)
        .bg(t.surface)
        .border(1, t.border)
        .rounded(t.radius)
}
```

### Installing translations and switching language

```rust
use guirs::i18n::Translations;
use guirs::t;

fn translations() -> Translations {
    Translations::new()
        .add("en-US", "save = Save\nfiles = { $count ->\n [one] One file\n *[other] { $count } files\n}")
        .add("zh-CN", "save = 保存\nfiles = { $count } 个文件")
}

fn main() {
    translations().install();
    guirs::i18n::set_language("en-US");
    assert_eq!(t!("save").to_string(), "Save");
    assert_eq!(t!("files", count = 1).to_string(), "One file");
}
```

In the UI, prefer `ui.set_language(&tag)`, which also switches the framework's
own text and redraws every window; check completeness in a test with
`translations().check()`.

### Overriding the framework's text

```rust
use guirs::Locale;

let mut german = Locale::en();
german.cancel = "Abbrechen";
let options = guirs::Options::new("Notizen").locale(german);
```

### Actions and a keymap

```rust
use guirs::{Keymap, Options};

guirs::actions! {
    /// The editor's commands.
    pub enum Command {
        Save = "save",
        Find = "find",
    }
}

let keymap = Keymap::new()
    .bind("mod-s", Command::Save)
    .bind("mod-f", Command::Find)
    .bind("f3", Command::Find);
let options = Options::new("Editor").keymap(keymap);

// In `ui`:
if ui.action(Command::Save) { save(); }
ui.button("Save").action(Command::Save);
if let Some(key) = ui.key_for(Command::Find) {
    ui.row().gap(6).children(|ui| { ui.text("Search"); ui.kbd(key); });
}
```

Loading user overrides:

```rust
let defaults = Keymap::new().bind("mod-s", Command::Save).bind("mod-f", Command::Find);
let text = "# my keys\nfind = mod-k\n";
let (keymap, problems) = defaults.with_overrides::<Command>(text);
// problems lists unknown actions, unknown keys and keys taken from another action.
```

### Reading the accessibility tree and acting on requests

```rust
use guirs::accesskit::{Action, ActionRequest, Role, TreeId};

let tree = ctx.accessibility();
let (button, _) = tree.nodes.iter().find(|(_, n)| n.role() == Role::Button).unwrap();
let request = ActionRequest {
    action: Action::Click,
    target_tree: TreeId::ROOT,
    target_node: *button,
    data: None,
};
assert!(ctx.accessibility_action(request)); // applied at the next ctx.frame
```

### Dates

```rust
use guirs::Date;

let date = Date::new(2024, 2, 29).unwrap();
assert_eq!(date.to_string(), "2024-02-29");
assert_eq!(date.weekday(), 3);                       // Thursday: 0 = Monday
assert_eq!(date.add_months(1), Date::new(2024, 3, 29).unwrap());
assert_eq!(Date::new(2024, 1, 31).unwrap().add_months(1), Date::new(2024, 2, 29).unwrap());
assert!(Date::new(2023, 2, 29).is_none());
```

## Notes

- `Theme` and `Style` are `Copy` and cheap to pass by value; both may gain
  fields, so end struct literals with `..Theme::light()` / `..Style::default()`
  (and `Locale` is `#[non_exhaustive]`).
- Sizes read from `Ui::theme()` already include the window's text size
  (`TextScale`), so custom controls sized from them match the built-in ones;
  sizes passed to `Theme::with_font_size` and `Theme::with_text_scale` are at a
  text scale of 1. When drawing text on a canvas at an explicit size, pass it
  through `Theme::text_size` so it scales with the system setting.
- Theme changes apply immediately and fade in once something is shown; a theme
  set every frame still arrives. Scoped themes (`Ui::with_theme`) do not cause
  an extra layout pass. `motion: 0.0` in a theme turns transitions off.
- Borders are drawn inside the edges and whole physical pixels wide, the same
  on every side, so a 1 px border stays one pixel below 200% display scale.
- The i18n catalog is process-wide and static: install once at startup.
  `t!` messages resolve at display time against the current language, falling
  back to the source language and then to the id itself, so widgets never hold
  a stale `String`.
- `Locale::system()` follows the system language; an application written in one
  language should pass that language's locale instead, so its dialogs do not
  mix two languages.
- `Date` covers years 1–9999 and has no time zone; `Date::today()` uses the
  system's. Arithmetic clamps instead of panicking.
- The accessibility tree is only built while assistive technology is connected;
  ids, roles, labels and actions come from what widgets recorded while building,
  so a control that is not built this frame is not in the tree.
- `Keymap::bind` is `#[must_use]` and validates in debug builds; release builds
  silently skip keys `Shortcut::parse` cannot read.
- Where to find types: `Theme`, `BaseColor` from `guirs::theme`; `Style`,
  `Sizing`, `Direction`, `Align`, `Edges`, `Inset`, `Shadow`, `BoxShadow`,
  `Gradient`, `BorderStyle`, `Length` from `guirs::style`; `Locale` and
  `preferred_languages` from the crate root; `Date`, `Time` from `guirs::date`;
  `Action`, `Keymap`, `KeymapProblem` from `guirs::action`; `Id` from
  `guirs::id`; `accesskit` re-exported from the crate root.

## Where to go next

- [Application lifecycle](app.md) — `Options::theme`, `Options::locale` and
  `Options::keymap` in context, and how settings propagate to windows.
- [Context](context.md) — `Context::theme`, `Context::set_themes`,
  `Context::accessibility` and driving frames offscreen.
- [Custom widgets](widgets-advanced.md) — taking colors, radii and heights from
  `ui.theme()` so custom widgets follow themes and text size.
- The Fluent specification, for the syntax accepted in `.ftl` files (selectors,
  attributes, function references).

---

`Theme` holds the design tokens every widget paints with, `Style` describes the
layout and appearance of containers, and `Locale` and the `i18n` catalog supply
the framework's and the application's text. Around them, `Date` and `Time`
feed the pickers, `Id` keeps widgets stable across frames, `access` turns the
frame into an AccessKit tree, and `actions!` with `Keymap` wires commands to
keys, buttons and menu items.
