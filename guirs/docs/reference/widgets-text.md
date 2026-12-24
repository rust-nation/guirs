# Text and display widgets

English

Reference for the text and display widgets of GUIRS: text, text inputs, the
time field, rich text paragraphs, description lists, calendars and date
pickers, the color picker, icons, images and avatars. These are the widgets a
screen's content is made of; the basic input widgets are covered separately by
the basic input widgets page.

All signatures below are taken from the source in `guirs/src/ui/text.rs`,
`text_input.rs`, `time_input.rs`, `rich_text.rs`, `description_list.rs`,
`calendar.rs`, `color_picker.rs`, `icon.rs`, `image.rs` and `avatar.rs`.

## Overview

Every widget is declared by a method on `Ui` and set up through a builder
(`Element`) before it is drawn. Widgets that hold a value write it directly
into application state passed as `&mut`, and return a `Response` that reports
what happened this frame:

```rust
if ui.time_input(&mut alarm).changed() {
    // Set the alarm.
}
```

`Response` methods used throughout this page (defined in
`guirs/src/ui/widget.rs`):

| Method | Meaning |
| --- | --- |
| `changed() -> bool` | The widget's value changed this frame. |
| `submitted() -> bool` | Enter completed the input this frame (text and time inputs). |
| `clicked() -> bool` | A click completed this frame. |
| `hovered() -> bool` | The pointer is over the widget. |
| `focused() -> bool` / `lost_focus() -> bool` | Keyboard focus state. |

Besides the per-widget builders shown below, every `Element` accepts generic
methods such as `.disabled(bool)`, `.tooltip(impl Display)` and accessibility
methods; they are documented with the other `Element` methods and are not
repeated per widget.

## Text

Declared with `Ui::text`. A piece of text wraps to its container's width in
the inherited color and size. Headings and titles are texts of their own:

```rust
pub fn text(&mut self, text: impl Display) -> Element<'_, 'a, Text>;
pub fn heading(&mut self, text: impl Display) -> Element<'_, 'a, Text>;
pub fn title(&mut self, text: impl Display) -> Element<'_, 'a, Text>;
```

`heading` is bold at the theme's heading size, `title` bold at the theme's
title size; both are announced as headings by screen readers, plain text as a
label. Sizes follow the window's text scale, like the theme's sizes do.

Builder methods on `Element<'_, '_, Text>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `text_size` | `fn(self, size: impl Length) -> Self` | The font size in logical pixels, at a text scale of 1. |
| `text_xs` / `text_sm` / `text_base` | `fn(self) -> Self` | 12 px, the theme's small size, the theme's base size. |
| `text_lg` / `text_xl` / `text_2xl` | `fn(self) -> Self` | 18 px, 20 px, 24 px. |
| `line_height` | `fn(self, height: impl Length) -> Self` | The height of each line, glyphs centered in it. |
| `letter_spacing` | `fn(self, spacing: impl Length) -> Self` | Extra spacing between text units; negative tightens. |
| `text_color` | `fn(self, color: Color) -> Self` | The text color. |
| `muted` | `fn(self) -> Self` | The secondary text color (`Theme::muted_foreground`). |
| `font_weight` | `fn(self, weight: FontWeight) -> Self` | The weight of the strokes. |
| `font_thin` … `font_black` | `fn(self) -> Self` | Weights 100 (`THIN`) through 900 (`BLACK`); also `font_normal` (400). |
| `italic` / `not_italic` | `fn(self) -> Self` | Italic; upright, in place of the italic a container gives. |
| `font` | `fn(self, font: FontKind) -> Self` | A built-in kind, or a stack registered with `Options::fonts`. |
| `mono` | `fn(self) -> Self` | Monospaced font; short for `.font(FontKind::Mono)`. |
| `tabular_nums` | `fn(self, tabular: bool) -> Self` | Digits of one width, so numbers line up in columns. |
| `text_align` | `fn(self, align: Align) -> Self` | The alignment of each line when the widget is wider than its text. |
| `text_left` / `text_center` / `text_right` | `fn(self) -> Self` | Shortcuts for start, center and end. |
| `selectable` | `fn(self) -> Self` | Lets the user select and copy the text; a right click opens a copy menu. |
| `truncate` | `fn(self) -> Self` | One line, shortened with an ellipsis when it does not fit. |
| `line_clamp` | `fn(self, lines: u32) -> Self` | Wraps to at most `lines` lines, the last ending with an ellipsis. |
| `w` | `fn(self, width: impl Into<Sizing>) -> Self` | The width; a plain length is fixed. |
| `w_fill` | `fn(self) -> Self` | Takes the remaining width. |

```rust
let danger = ui.theme().danger;
ui.text("Insufficient balance").font_bold().text_color(danger);
ui.text("Order 20261118").mono().selectable();
ui.text("Shortened when it does not fit on one line").truncate().muted();
```

## TextInput

Declared with `Ui::text_input`. A single-line input editing `value`: it fills
the width by default, takes focus on click, and accepts typing, IME input and
editing keys. Enter in a single line sets `submitted()`. Its edits can be
undone while it is shown, until the application changes `value` itself. A
right click opens its edit menu. `Ui::textarea` is the same with
`multiline(3)`:

```rust
pub fn text_input<'u>(&'u mut self, value: &'u mut String)
    -> Element<'u, 'a, TextInput<'u>>;
pub fn textarea<'u>(&'u mut self, value: &'u mut String)
    -> Element<'u, 'a, TextInput<'u>>;
```

Builder methods on `Element<'_, '_, TextInput<'_>>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `placeholder` | `fn(self, text: impl Display) -> Self` | Text shown while empty. |
| `w` / `w_fill` | `fn(self, …) -> Self` | The width; `w_fill` is the default. |
| `h` / `h_fill` | `fn(self, …) -> Self` | The height of a multiline input, instead of its rows. |
| `small` / `large` | `fn(self) -> Self` | The theme's small / large control size. |
| `multiline` | `fn(self, rows: u32) -> Self` | Shows `rows` rows of wrapping text; Enter inserts a line break. |
| `max_rows` | `fn(self, rows: u32) -> Self` | Lets a multiline input grow with its text, up to `rows`, then scroll. |
| `mono` | `fn(self) -> Self` | Shows the text in the monospace font. |
| `no_wrap` | `fn(self) -> Self` | Keeps each multiline line whole and scrolls across. |
| `autofocus` | `fn(self) -> Self` | Takes the focus when first shown. |
| `unframed` | `fn(self) -> Self` | Drops the frame and padding, for a box of the app's own. |
| `password` | `fn(self) -> Self` | Draws every character as a dot; blocks copy and cut; single-line. |
| `revealable` | `fn(self) -> Self` | Adds a button that shows and hides a password input's text. |
| `read_only` | `fn(self) -> Self` | Read-only; the text can still be selected and copied. |
| `max_length` | `fn(self, length: usize) -> Self` | Limits typing and pasting to `length` characters. |
| `icon` / `icon_end` | `fn(self, icon: impl Into<IconSource>) -> Self` | An icon before / after the text; a multiline input ignores them. |
| `clearable` | `fn(self) -> Self` | Shows a clear button at the end while there is text. |
| `highlight` | `fn(self, range: Range<usize>, color: Color) -> Self` | Paints `color` behind the bytes `range`, as the matches of a search; call once per range. |

The caret and selection are read and driven from the application:

```rust
pub fn text_selection(&self, input: &Response) -> Option<TextSelection>;
pub fn replace_text(&mut self, input: &Response, range: Range<usize>, text: &str);
pub fn select_text(&mut self, input: &Response, range: Range<usize>);
```

`TextSelection` (positions count the bytes of the value, so they index the
`String` the application holds) has the fields `caret: usize`,
`anchor: usize` and `caret_rect: Rect`, and `range() -> Range<usize>` for the
selected bytes. `replace_text` is an undo step of its own and does not focus
the input; `select_text` puts the caret at the end of `range`, or at `range`
itself when it is empty.

```rust
if ui.text_input(&mut query).placeholder("Search").clearable().submitted() {
    // Start searching after Enter.
}
let input = ui.textarea(&mut notes);
for range in matches {
    input = input.highlight(range, found);
}
```

## TimeInput

Declared with `Ui::time_input`. A field for a time of day: the hour and the
minute, and the morning or afternoon where the locale counts to 12. Each
segment is a Tab stop of its own; type its digits, or step it with Up and
Down or with the buttons beside the field, which step the segment last
focused. `value` is `None` until both the hour and the minute are given.

```rust
pub fn time_input<'u>(
    &'u mut self,
    value: &'u mut Option<Time>,
) -> Element<'u, 'a, TimeInput<'u>>;
```

Builder methods on `Element<'_, '_, TimeInput<'_>>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `min` / `max` | `fn(self, time: Time) -> Self` | The earliest / latest time; a typed or stepped time outside becomes it. A range does not reach over midnight. |
| `step` | `fn(self, minutes: u8) -> Self` | The minutes Up and Down go by, from the full hour; any minute can still be typed. |
| `w` / `w_fill` | `fn(self, …) -> Self` | The field's width; the buttons stay beside it. |
| `small` / `large` | `fn(self) -> Self` | The small / large size of controls. |

```rust
let mut meeting = None;
if ui.time_input(&mut meeting).step(15).changed() {
    // Schedule the meeting.
}
```

## RichText

Declared with `Ui::rich_text`. A paragraph made of runs that each have their
own style: bold, italic, inline code, colors, links and tags, declared in
order by `build`. The runs wrap together as one text, select together and
copy as plain text. Links and tags take a key of any type `K`; they are
reached with Tab and activated with Enter or Space, like buttons.

```rust
pub fn rich_text<K>(
    &mut self,
    build: impl FnOnce(&mut RichTextUi<'_, 'a, K>),
) -> Element<'_, 'a, RichText<K>>;
```

Run declarations on `RichTextUi`:

| Method | Signature | Effect |
| --- | --- | --- |
| `text` | `fn(&mut self, text: impl Display) -> TextRun<'_>` | Text in the paragraph's style; `\n` starts a new line. |
| `bold` | `fn(&mut self, text: impl Display) -> TextRun<'_>` | Bold text. |
| `italic` | `fn(&mut self, text: impl Display) -> TextRun<'_>` | Italic text. |
| `code` | `fn(&mut self, text: impl Display) -> TextRun<'_>` | Inline code: monospaced, on the muted background. |
| `link` | `fn(&mut self, text: impl Display, key: K) -> TextRun<'_>` | A link in the accent color, underlined under the pointer; may wrap across lines. |
| `tag` | `fn(&mut self, text: impl Display, key: K) -> TextRun<'_>` | A tag, such as a mention or topic: a pill like a neutral badge, kept on one line. |

Each `TextRun` chains its own settings: `font_weight(weight: FontWeight)`,
`font_bold()`, `italic()` / `not_italic()`, `mono()`, `text_color(color)`,
`muted()`, `underline()`, `line_through()`, `bg(color)` and
`tabular_nums(tabular: bool)`.

Builder methods on `Element<'_, '_, RichText<K>>` (the paragraph's defaults
for runs without their own): `text_size`, `text_sm`, `line_height`,
`tabular_nums`, `text_color`, `muted`, `text_align`, `selectable`,
`truncate`, `line_clamp`, `w` and `w_fill`, as for [`Text`](#text). Placing
the paragraph returns what was clicked:

| Method | Signature | Effect |
| --- | --- | --- |
| `clicked_key` | `fn(self) -> Option<K>` | The key of the link or tag clicked, or activated with Enter or Space. |
| `middle_clicked_key` | `fn(self) -> Option<K>` | The key of one clicked with the middle button, such as to open in a new tab. |
| `key_with_response` | `fn(self) -> (Option<K>, Response)` | The key with the paragraph's response, telling a click from a middle click. |

```rust
let clicked = ui
    .rich_text(|t| {
        t.text("Assigned to ");
        t.tag("@alice", Target::User(7));
        t.text(". See ");
        t.link("the plan", Target::Plan);
        t.text(" and run ");
        t.code("cargo test");
        t.text(" ");
        t.bold("now").italic();
    })
    .clicked_key();
if clicked.is_some() {
    shown = clicked;
}
```

A paragraph without links or tags still names `K`, such as
`ui.rich_text::<()>(|t| …)`.

## DescriptionList

Declared with `Ui::description_list`. Read-only values beside their labels,
such as the details of an order or a file. The muted labels share a column
sized to the widest label where space allows; long labels and text values
wrap. Screen readers read it as a description list, each label as the term
its value describes. For values the user edits, use a `form`; for many
records with the same values, a `table`.

```rust
pub fn description_list(&mut self) -> DescriptionList<'_, 'a>;
```

| Type | Method | Signature | Effect |
| --- | --- | --- | --- |
| `DescriptionList` | `vertical` | `fn(self) -> Self` | Always puts each label above its value. |
| `DescriptionList` | `children` | `fn<R>(self, f: impl FnOnce(&mut DescriptionListUi<'_, 'a>) -> R) -> R` | Declares the items. |
| `DescriptionListUi` | `item` | `fn(&mut self, label: impl Display) -> DescriptionItem<'_, 'a>` | An item named `label`, waiting for its value. |
| `DescriptionListUi` | `key` | `fn<R>(&mut self, key: impl Hash, f: impl FnOnce(&mut DescriptionListUi<'_, 'a>) -> R) -> R` | Identifies the items in `f` by `key`, so focus and other widget state stay with their value when items move, appear or disappear. |
| `DescriptionItem` | `text` | `fn(self, text: impl Display)` | Places the item with `text` as its value. |
| `DescriptionItem` | `children` | `fn<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R` | Places the item with the value declared by `f`, such as a badge or a button to copy it, and returns the result of `f`. |

```rust
ui.description_list().children(|list| {
    list.item("Status").children(|ui| {
        ui.badge("Shipped").success();
    });
    list.item("Customer").children(|ui| {
        opened |= ui.button("Ada Lovelace").link().clicked();
    });
    list.item("Ordered").text("12 May 2026");
});
```

## Calendar

Four widgets over the same month grid, declared with `Ui::calendar`,
`Ui::date_picker`, `Ui::calendar_range` and `Ui::date_range_picker`. A
calendar shows one month with `value` selected: clicking a day sets `value`,
and the arrow buttons change the month. While focused, the arrow keys move by
a day or week, Home and End go to the ends of the week, and Page Up and Page
Down move by a month. Today is marked with a dot; names and the first weekday
come from the `Locale`. A picker is a button showing the value as
`2026-03-09` (or `2026-03-09 – 2026-03-15` for a range), which opens the
matching calendar.

```rust
pub fn calendar<'u>(&'u mut self, value: &'u mut Option<Date>)
    -> Element<'u, 'a, Calendar<'u>>;
pub fn date_picker<'u>(&'u mut self, value: &'u mut Option<Date>)
    -> Element<'u, 'a, DatePicker<'u>>;
pub fn calendar_range<'u>(&'u mut self, value: &'u mut Option<(Date, Date)>)
    -> Element<'u, 'a, CalendarRange<'u>>;
pub fn date_range_picker<'u>(&'u mut self, value: &'u mut Option<(Date, Date)>)
    -> Element<'u, 'a, DateRangePicker<'u>>;
```

A range is chosen in either order: the first click picks one end and the
second the other, or one drag from one end to the other; clicking the same
day twice chooses that day alone. While the second day is awaited, the range
follows the pointer, and Escape gives a range begun up.

Builder methods on the `Element` of each of the four:

| Method | Signature | Effect |
| --- | --- | --- |
| `disabled_dates` | `fn(self, dates: &[Date]) -> Self` | Disables these dates: dimmed, and cannot be chosen. Neither end of a range can be one, though a range may reach across one. |
| `disabled_weekdays` | `fn(self, weekdays: &[u8]) -> Self` | Disables these days of every week, numbered as `Date::weekday` does: Monday is 0. |
| `min` / `max` | `fn(self, date: Date) -> Self` | The earliest / latest choosable day; days outside are dimmed. |

The two pickers add:

| Method | Signature | Effect |
| --- | --- | --- |
| `placeholder` | `fn(self, text: impl Display) -> Self` | The text shown without a value, by default the locale's "Pick a date" / "Pick a date range". |
| `w` / `w_fill` | `fn(self, …) -> Self` | The button's width; by default it fits the value and the placeholder. |

```rust
let mut stay: Option<(Date, Date)> = None;
ui.calendar_range(&mut stay).min(Date::today()).disabled_weekdays(&[5, 6]);
if let Some((arrival, departure)) = stay {
    let nights = arrival.days_until(departure);
    ui.text(format_args!("{nights} nights"));
}
```

## ColorPicker

Declared with `Ui::color_picker`. A picker for `value`: a button showing the
color and its hex code, which opens a panel to choose another by saturation
and brightness, by hue, or by typing a hex code. In the panel the area and
each bar are a Tab stop; the arrows move by 1% (or 1° of hue), Home and End
go to the ends, and Shift moves ten times as far. Presets are buttons.

```rust
pub fn color_picker<'u>(
    &'u mut self,
    value: &'u mut Color,
) -> Element<'u, 'a, ColorPicker<'u>>;
```

Builder methods on `Element<'u, '_, ColorPicker<'u>>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `alpha` | `fn(self) -> Self` | Adds a bar for the opacity, and shows it in the hex code as two more digits. |
| `presets` | `fn(self, colors: &'u [Color]) -> Self` | Colors offered as swatches under the hex code; a click chooses one. |

```rust
let presets = [Color::hex(0xdc2626), Color::hex(0x16a34a), Color::hex(0x2563eb)];
let mut shade = Color::hex(0x000000).alpha(0.4);
if ui.color_picker(&mut shade).alpha().presets(&presets).changed() {
    // Use the new color.
}
```

## Icon

Declared with `Ui::icon`. An icon from the `guirs-icons` set, drawn as
strokes, in the text color and 2 logical pixels larger than the font size.
Color and size follow the settings of its containers.

```rust
pub fn icon(&mut self, name: IconName) -> Element<'_, 'a, Icon>;
```

Builder methods on `Element<'_, '_, Icon>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `size` | `fn(self, size: impl Length) -> Self` | The side length in logical pixels. |
| `text_color` | `fn(self, color: Color) -> Self` | The color. |

Two re-exports from the `guirs-icons` crate are used with it: `IconName`,
the names of the icons, and `IconCategory` (there named `Category`), the
groups of related icons.

What an icon of another widget shows is an `IconSource`:

```rust
#[non_exhaustive]
pub enum IconSource {
    Named(IconName),
    Bitmap(Bitmap),
}
```

Setters such as `Ui::button`'s `icon` take either, through `impl
Into<IconSource>`. A built-in icon is drawn in the widget's text color; a
bitmap keeps its aspect ratio within the icon's square and dims with a
disabled widget.

```rust
ui.row().gap(8).children(|ui| {
    ui.icon(IconName::Folder);
    ui.text("Documents");
});
let danger = ui.theme().danger;
ui.icon(IconName::Warning).size(20).text_color(danger);
```

## Image

Declared with `Ui::image`. Shows a `Bitmap`, one logical pixel per pixel
unless sized. Without `alt`, the image is decorative and not announced.

```rust
pub fn image(&mut self, bitmap: &Bitmap) -> Element<'_, 'a, Image>;
```

Builder methods on `Element<'_, '_, Image>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `alt` | `fn(self, text: impl Display) -> Self` | The accessible name. |
| `size` | `fn(self, width: impl Into<Sizing>, height: impl Into<Sizing>) -> Self` | The width and height; a plain length is a fixed size. |
| `w` / `h` | `fn(self, …) -> Self` | The width / height alone. |

A `Bitmap` is a bitmap of non-premultiplied RGBA pixels in rows; clones share
the data. Each bitmap made counts as a new image and is drawn again, so keep
one across frames and make another only when its pixels change. Drawn
smaller, a bitmap is averaged once at each size and kept while it is shown.

```rust
impl Bitmap {
    pub fn from_rgba(width: u32, height: u32, rgba: impl Into<Arc<[u8]>>)
        -> Option<Bitmap>;
    pub fn from_png(bytes: &[u8]) -> Result<Bitmap, ImageError>;
    pub fn from_jpeg(bytes: &[u8]) -> Result<Bitmap, ImageError>;  // feature `jpeg`
    pub fn from_webp(bytes: &[u8]) -> Result<Bitmap, ImageError>;  // feature `webp`
    pub fn size(&self) -> (u32, u32);
    pub fn rgba(&self) -> &[u8];
}
```

`from_rgba` returns `None` unless `rgba` is `width × height × 4` bytes. The
decoders turn a PNG of any color type and bit depth, a baseline or
progressive JPEG, or a lossy, lossless or animated (first frame) WebP into
8-bit RGBA, and return an `ImageError` for an invalid image or a decoded
image over 256 MB. Decode other formats yourself and use `from_rgba`.

```rust
let (w, h) = photo.size();
// Scale to a width of 200, keeping the aspect ratio.
ui.image(&photo).size(200, 200.0 * h as f32 / w as f32).alt("Profile photo");
```

## Avatar

Declared with `Ui::avatar`. An avatar for the person called `name`: a round
picture once given an `image`, and until then the initials of the name. The
name is what assistive technology reads. The initials are the first letters
of the first two words, in capitals ("GH" for "Grace Hopper"); a name written
as one word in Chinese characters or Korean Hangul shows its last two
characters instead ("小明" for "王小明"). Without a picture, the avatar uses
the theme's muted colors.

```rust
pub fn avatar<'u>(&'u mut self, name: impl Display)
    -> Element<'u, 'a, Avatar<'u>>;
```

Builder methods on `Element<'u, '_, Avatar<'u>>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `image` | `fn(self, bitmap: &'u Bitmap) -> Self` | The picture, cropped to a circle around its middle. |
| `bg` | `fn(self, color: Color) -> Self` | The background color behind the initials. |
| `bg_gradient` | `fn(self, gradient: Gradient) -> Self` | Paints a gradient over the initials' background color, inside the circle. |
| `text_color` | `fn(self, color: Color) -> Self` | The color of the initials. |
| `small` / `large` | `fn(self) -> Self` | The small / large size, as high as a small / large control. |
| `size` | `fn(self, size: impl Length) -> Self` | The diameter, by default the height of a control. |

`Ui::avatar_group` declares a group of avatars that overlap, each with a ring
in the window's background color. Each covers a quarter of the one before it;
give them all the same size, as the first one sets the overlap.

```rust
pub fn avatar_group(&mut self) -> AvatarGroup<'_, 'a>;
```

| Type | Method | Signature | Effect |
| --- | --- | --- | --- |
| `AvatarGroup` | `max` | `fn(self, max: usize) -> Self` | Shows at most `max` avatars, and counts the rest in one more, as "+3". |
| `AvatarGroup` | `children` | `fn<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R` | Declares the avatars with `f`; anything else declared there sits among them. |

```rust
ui.avatar_group().max(3).children(|ui| {
    for name in people {
        ui.avatar(name);
    }
});
```

## Where to go next

- Basic input widgets: `widgets-basic.md`, for buttons, checkboxes, selects
  and the other widgets a form is built from, and for the full list of
  `Response` and `Element` methods.
- Layout: `layout.md`, for the containers whose width text wraps to and whose
  font and color settings text inherits.
- Input and focus: `context-input.md`, for how keyboard input, focus and
  context menus reach text inputs and selectable text.
- The application: `app.md`, for how the frames that declare these widgets
  are driven.
