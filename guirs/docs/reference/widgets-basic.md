# Basic input widgets

English

Reference for the basic input widgets of GUIRS: buttons, checkboxes, radios,
switches, toggles, toggle groups, sliders, selects, comboboxes, segmented
controls and number inputs. These are the widgets a form or toolbar is built
from; text entry is covered separately by the text input widgets.

All signatures below are taken from the source in `guirs/src/ui/button.rs`,
`checkbox.rs`, `radio.rs`, `switch.rs`, `toggle.rs`, `toggle_group.rs`,
`slider.rs`, `select.rs`, `combobox.rs`, `segmented.rs` and `number.rs`.

## Overview

Every widget is declared by a method on `Ui` and set up through a builder
(`Element`) before it is drawn. The declaration writes the widget's value
directly into application state passed as `&mut`, and returns a `Response`
that reports what happened this frame:

```rust
if ui.button("Add").clicked() {
    count += 1;
}
if ui.checkbox(&mut agreed, "I accept the terms").changed() {
    // React to the new value.
}
```

`Response` methods used throughout this page (defined in
`guirs/src/ui/widget.rs`):

| Method | Meaning |
| --- | --- |
| `clicked() -> bool` | A click completed this frame; Space or Enter on a focused widget also counts. |
| `changed() -> bool` | The widget's value changed this frame. |
| `hovered() -> bool` | The pointer is over the widget. |
| `pressed() -> bool` | A press is held on the widget. |
| `released() -> bool` | A press ended this frame, wherever the pointer was. |
| `focused() -> bool` / `lost_focus() -> bool` | Keyboard focus state. |
| `secondary_clicked() -> bool`, `middle_clicked() -> bool`, `double_clicked() -> bool` | Other click kinds. |

Besides the per-widget builders shown below, every `Element` accepts generic
methods such as `.disabled(bool)`, `.tooltip(impl Display)`, sizing methods
and accessibility methods; they are documented with the other `Element`
methods and are not repeated per widget.

## Button

Declared with `Ui::button`. A button is neutral by default; a variant such as
`primary` or `danger` sets its look.

```rust
pub fn button(&mut self, text: impl Display) -> Element<'_, 'a, Button>;
```

Variants (enum `ButtonVariant`): `Primary`, `Secondary` (default), `Outline`,
`Ghost`, `Danger`, `Link`. Set with `.variant(variant)` or the shortcuts
below.

Builder methods on `Element<'_, '_, Button>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `variant` | `fn(self, variant: ButtonVariant) -> Self` | The look. |
| `primary` | `fn(self) -> Self` | Main action: accent background. |
| `outline` | `fn(self) -> Self` | Transparent with a border. |
| `ghost` | `fn(self) -> Self` | No background until hovered. |
| `danger` | `fn(self) -> Self` | Destructive action: red background. |
| `link` | `fn(self) -> Self` | Accent text without a background. |
| `small` / `large` | `fn(self) -> Self` | The small / large size. |
| `w` | `fn(self, width: impl Into<Sizing>) -> Self` | The width; a plain length is fixed. |
| `w_fill` | `fn(self) -> Self` | Takes the remaining width. |
| `icon` | `fn(self, icon: impl Into<IconSource>) -> Self` | Icon before the text. |
| `icon_end` | `fn(self, icon: impl Into<IconSource>) -> Self` | Icon after the text. |
| `icon_only` | `fn(self) -> Self` | Shows only the icon; the text stays the accessible name. Debug builds require a `.tooltip(…)`. |
| `loading` | `fn(self, loading: bool) -> Self` | Shows a spinner instead of the icon and ignores clicks. |
| `focusable_when_disabled` | `fn(self, on: bool) -> Self` | Keeps the button focusable while disabled, without activation. |
| `action` | `fn<A: Action>(mut self, action: A) -> Self` | Triggers `action` on click; handled with `Ui::action`. The tooltip shows the action's first key, and the button is disabled while the action is. |

```rust
ui.button("Save").primary().w_fill();
ui.button("Cancel").outline().small();
ui.button("Delete").icon(IconName::Trash).danger().disabled(true);
ui.button("Refresh").icon(IconName::Refresh).ghost().icon_only().tooltip("Refresh");
```

## Checkbox

Declared with `Ui::checkbox`. Toggles `checked` when clicked, or with Space
while focused.

```rust
pub fn checkbox<'u>(
    &'u mut self,
    checked: &'u mut bool,
    text: impl Display,
) -> Element<'u, 'a, Checkbox<'u>>;
```

Builder methods on `Element<'_, '_, Checkbox<'_>>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `indeterminate` | `fn(self, indeterminate: bool) -> Self` | Shows a dash instead of the check mark; the box is then neither checked nor unchecked. Clicking an indeterminate checkbox checks it. |

```rust
let count = items.iter().filter(|on| **on).count();
let mut all = count == items.len();
let some = count > 0 && !all;
if ui.checkbox(&mut all, "Select all").indeterminate(some).changed() {
    items.fill(all);
}
```

## Radio

Two forms: standalone radios declared one by one with `Ui::radio`, and a
group laid out and named as one with `Ui::radio_group`.

```rust
pub fn radio<'u, V: PartialEq>(
    &'u mut self,
    current: &'u mut V,
    value: V,
    text: impl Display,
) -> Element<'u, 'a, Radio<'u, V>>;

pub fn radio_group<'u, V: PartialEq>(
    &'u mut self,
    value: &'u mut V,
) -> RadioGroup<'u, 'a, V>;
```

Radios sharing `current` form a group, told apart by where `current` is
stored — keep it in one place across frames, such as a field of the app. The
group is one Tab stop: arrows (Up/Left previous, Down/Right next, wrapping)
select and skip disabled buttons.

`RadioGroup` builder methods:

| Method | Signature | Effect |
| --- | --- | --- |
| `horizontal` | `fn(self) -> Self` | Lays the radios out in a wrapping row instead of a column. |
| `aria_label` | `fn(mut self, text: impl Display) -> Self` | Names the group for screen readers. |
| `aria_description` | `fn(mut self, text: impl Display) -> Self` | Extra description for assistive technology. |
| `children` | `fn(self, f: impl FnOnce(&mut RadioGroupUi<'_, 'a, '_, V>)) -> bool` | Declares the radios; returns whether one was chosen this frame. |

`RadioGroupUi::item` declares one radio:

```rust
pub fn item(&mut self, value: V, text: impl Display)
    -> Element<'_, 'a, RadioItem<'_, V>>;
```

```rust
let changed = ui.radio_group(&mut theme).aria_label("Theme").children(|group| {
    group.item(0, "System");
    group.item(1, "Light");
    group.item(2, "Dark");
});
if changed {
    // Apply the theme.
}
```

## Switch

Declared with `Ui::switch`. Toggles `on` when clicked, or with Space while
focused. Use for a setting; a `toggle` suits an option that applies at once.

```rust
pub fn switch<'u>(
    &'u mut self,
    on: &'u mut bool,
    text: impl Display,
) -> Element<'u, 'a, Switch<'u>>;
```

Builder methods on `Element<'_, '_, Switch<'_>>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `min_w` | `fn(self, width: impl Length) -> Self` | Minimum layout and pointer-target width in logical pixels, including any label. Non-positive or non-finite removes it. |
| `min_h` | `fn(self, height: impl Length) -> Self` | Minimum layout and pointer-target height; the track stays centered. Non-positive or non-finite removes it. |

```rust
ui.switch(&mut sync, "Sync").tooltip("Keep this device in sync");
if ui.switch(&mut autosave, "Autosave").changed() {
    // Store the new setting.
}
```

## Toggle

Declared with `Ui::toggle`. A button that stays pressed: a click, Space or
Enter flips `pressed`. For an option that applies at once and reads as a
state of what is shown, such as bold text.

```rust
pub fn toggle<'u>(
    &'u mut self,
    pressed: &'u mut bool,
    text: impl Display,
) -> Element<'u, 'a, Toggle<'u>>;
```

Builder methods on `Element<'_, '_, Toggle<'_>>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `outline` | `fn(self) -> Self` | A border around it, for a toggle that stands alone. |
| `small` / `large` | `fn(self) -> Self` | The small / large size. |
| `icon` | `fn(self, icon: impl Into<IconSource>) -> Self` | The icon before the text. |
| `icon_only` | `fn(self) -> Self` | Shows only the icon, in a square; the text still names the toggle to screen readers. Debug builds require a `.tooltip(…)`. |

```rust
if ui.toggle(&mut bold, "Bold").changed() {
    // Apply the style to the selection.
}
ui.toggle(&mut starred, "Starred").icon(IconName::Star).outline();
```

## Toggle group

Declared with `Ui::toggle_group` (one pressed, or none) or
`Ui::multi_toggle_group` (any number pressed). Pressing one toggle sets
`value` to its value and releases the others; pressing it again sets `None`.
For a few options shown side by side, such as text alignment.

```rust
pub fn toggle_group<'u, V: PartialEq>(
    &'u mut self,
    value: &'u mut Option<V>,
) -> ToggleGroup<'u, 'a, V>;

pub fn multi_toggle_group<'u, V: PartialEq>(
    &'u mut self,
    values: &'u mut Vec<V>,
) -> ToggleGroup<'u, 'a, V>;
```

In the multi form, `values` holds the pressed values in the order they were
pressed.

The group is one Tab stop: the pressed toggle, or the first. Arrows move
focus (wrapping), Home and End go to the ends; Space and Enter press.

`ToggleGroup` builder methods:

| Method | Signature | Effect |
| --- | --- | --- |
| `outline` | `fn(self) -> Self` | A border around the group. |
| `small` / `large` | `fn(self) -> Self` | The small / large size. |
| `aria_label` | `fn(mut self, text: impl Display) -> Self` | Names the group for screen readers. |
| `aria_description` | `fn(mut self, text: impl Display) -> Self` | Extra description for assistive technology. |
| `children` | `fn(mut self, f: impl FnOnce(&mut ToggleGroupUi<'_, 'a, '_, V>)) -> bool` | Declares the toggles; returns whether one was pressed or released this frame. |

`ToggleGroupUi::item` declares one toggle:

```rust
pub fn item(&mut self, value: V, text: impl Display)
    -> Element<'_, 'a, ToggleItem<'_, 'v, V>>;
```

`Element<'_, '_, ToggleItem<'_, '_, V>>` adds `.icon(impl Into<IconSource>)`
and `.icon_only()`.

```rust
let changed = ui.toggle_group(&mut align).aria_label("Alignment").children(|group| {
    group.item(0, "Left");
    group.item(1, "Center");
    group.item(2, "Right");
});
if changed {
    // Align the paragraph.
}

ui.multi_toggle_group(&mut styles).children(|group| {
    group.item("bold", "Bold");
    group.item("italic", "Italic");
});
```

## Slider

Declared with `Ui::slider`; a two-thumb variant with `Ui::range_slider`;
a read-only `Ui::progress` shares the file. All work with any `Num` type
(any integer, `f32` or `f64`); integer results are rounded.

```rust
pub fn slider<'u, N: Num>(
    &'u mut self,
    value: &'u mut N,
    range: RangeInclusive<N>,
) -> Element<'u, 'a, Slider<'u, N>>;

pub fn range_slider<'u, N: Num>(
    &'u mut self,
    low: &'u mut N,
    high: &'u mut N,
    range: RangeInclusive<N>,
) -> Element<'u, 'a, RangeSlider<'u, N>>;

pub fn progress(&mut self, fraction: impl Into<Option<f64>>) -> Element<'_, 'a, Progress>;
```

While a slider is focused, arrows change the value by the step, and Home and
End go to the ends. Without a step, integers move by 1 and other values by
1% of the range. The width fills by default. Only user changes are written;
a reversed range such as `10..=0` means `0..=10`.

Builder methods on `Element<'_, '_, Slider<'_, N>>` and
`Element<'_, '_, RangeSlider<'_, N>>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `step` | `fn(self, step: N) -> Self` | Snaps to multiples of `step` from the range's start; both endpoints are reachable. Non-positive is ignored. |
| `w` | `fn(self, width: impl Into<Sizing>) -> Self` | The width; a plain length is fixed. |
| `w_fill` | `fn(self) -> Self` | Takes the remaining width (the default). |
| `min_h` | `fn(self, height: impl Length) -> Self` | Minimum layout and pointer-target height; the track and thumb stay centered. Below the thumb diameter (16) or non-finite, the default is used. |

`Progress` takes `.w(impl Into<Sizing>)` and `.w_fill()` only. `None` as the
fraction draws work whose length is unknown; a press on a progress bar goes
to what it is in.

```rust
if ui.slider(&mut volume, 0.0..=1.0).changed() {
    // Apply the volume.
}
ui.slider(&mut size, 10.0..=24.0).step(1.0);

let (mut min_price, mut max_price) = (100.0_f64, 400.0_f64);
if ui.range_slider(&mut min_price, &mut max_price, 0.0..=1000.0).changed() {
    // Filter the list again.
}

ui.progress(done as f64 / total as f64);
ui.progress(size.map(|size| received / size)); // unknown length: None
```

## Select

Declared with `Ui::select`. A button showing the option whose value equals
`value`; pressing it lists the options under it. Pressing the button and
letting go on an option chooses it; a click leaves the list open. While
focused, up and down change the choice, and typing picks the first option
whose text starts with the typed letters (typeahead).

```rust
pub fn select<'u, V: PartialEq + Clone, T: Display>(
    &'u mut self,
    value: &'u mut V,
    options: &'u [(V, T)],
) -> Element<'u, 'a, Select<'u, V, T>>;
```

Options are value and text pairs. The default width fits the longest option.

Builder methods on `Element<'_, '_, Select<'v, V, T>>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `disabled_options` | `fn(mut self, values: &[V]) -> Self` | Disables the options of these values: dimmed, not choosable, skipped by the arrows. The app may still choose one. |
| `placeholder` | `fn(self, text: &'v str) -> Self` | Text shown in muted color when no option matches `value`. |
| `w` | `fn(self, width: impl Into<Sizing>) -> Self` | The width; a plain length is fixed. |
| `w_fill` | `fn(self) -> Self` | Takes the remaining width. |
| `small` / `large` | `fn(self) -> Self` | The theme's small / large control height. |

```rust
let options = [
    (Appearance::System, "System"),
    (Appearance::Light, "Light"),
    (Appearance::Dark, "Dark"),
];
if ui.select(&mut appearance, &options).changed() {
    ui.set_appearance(appearance);
}
ui.select(&mut format, &formats).disabled_options(&["webp"]).w(200);
```

## Combobox

Declared with `Ui::combobox` (one choice) or `Ui::multi_combobox` (several).
A select you can type in: the field shows the chosen option, and what is
typed filters the options, ignoring case. Up and Down move through the
matches, Enter chooses one, Escape closes the list and restores the chosen
option. Prefer `Ui::select` for a handful of options.

```rust
pub fn combobox<'u, V: PartialEq + Clone, T: Display>(
    &'u mut self,
    value: &'u mut V,
    options: &'u [(V, T)],
) -> Element<'u, 'a, Combobox<'u, V, T>>;

pub fn multi_combobox<'u, V: PartialEq + Clone, T: Display>(
    &'u mut self,
    values: &'u mut Vec<V>,
    options: &'u [(V, T)],
) -> Element<'u, 'a, Combobox<'u, V, T>>;
```

In the multi form, chosen options appear as chips in the field, each with a
button that removes it; choosing an option again removes it, the list stays
open, and Backspace in the empty field removes the last one. The field is
240 wide unless a width is set, and grows taller as the options wrap.

Builder methods on `Element<'_, '_, Combobox<'v, V, T>>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `creatable` | `fn(self, created: &'v mut Option<String>) -> Self` | Lets the user create an option from the typed text: while it matches no option, the list ends with a create row; Enter on it or a click writes the trimmed text to `created`. It stays there until the app takes it. The combobox changes neither its options nor its values. |
| `disabled_options` | `fn(mut self, values: &[V]) -> Self` | Disables the options of these values. A multi combobox keeps one the app has chosen: it cannot be removed. |
| `placeholder` | `fn(mut self, text: impl Display) -> Self` | Text shown while nothing is chosen and nothing is typed. |
| `w` | `fn(self, width: impl Into<Sizing>) -> Self` | The width. By default a single combobox is as wide as its longest option. |
| `w_fill` | `fn(self) -> Self` | Takes the remaining width. |
| `small` / `large` | `fn(self) -> Self` | The small / large size. |

```rust
let zones = [("utc", "UTC"), ("cet", "Central European Time"), ("jst", "Japan Standard Time")];
if ui.combobox(&mut zone, &zones).changed() {
    // Apply the time zone.
}

let mut created: Option<String> = None;
ui.multi_combobox(&mut tags, &known).placeholder("Add tags").creatable(&mut created);
if let Some(name) = created.take() {
    known.push((name.clone(), name.clone()));
    tags.push(name);
}
```

## Segmented control

Declared with `Ui::segmented`. Segments of which exactly one is chosen, as a
set of radio buttons is, side by side on a track along which a card slides to
the chosen segment. For a setting among a few options in a form; `tabs`
switch pages, and `toggle_group` lets the choice be released.

```rust
pub fn segmented<'u, V: PartialEq>(&'u mut self, value: &'u mut V) -> Segmented<'u, 'a, V>;
```

The control is one Tab stop: the chosen segment, or the first. Arrows choose
the previous or next segment, wrapping and skipping disabled ones, and Home
and End the ends.

`Segmented` builder methods:

| Method | Signature | Effect |
| --- | --- | --- |
| `small` / `large` | `fn(self) -> Self` | The small / large size. |
| `w_fill` | `fn(self) -> Self` | Takes the available width and shares it equally among the segments. |
| `aria_label` | `fn(mut self, text: impl Display) -> Self` | Names the control for screen readers. |
| `aria_description` | `fn(mut self, text: impl Display) -> Self` | Extra description for assistive technology. |
| `children` | `fn(mut self, f: impl FnOnce(&mut SegmentedUi<'_, 'a, '_, V>)) -> bool` | Declares the segments; returns whether the choice changed this frame. |

`SegmentedUi::item` declares one segment:

```rust
pub fn item(&mut self, value: V, text: impl Display)
    -> Element<'_, 'a, SegmentedItem<'_, 'v, V>>;
```

Builder methods on `Element<'_, '_, SegmentedItem<'_, '_, V>>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `icon` | `fn(self, icon: impl Into<IconSource>) -> Self` | The icon before the text. |
| `icon_only` | `fn(self) -> Self` | Shows only the icon, in a square; the text still names the segment. Debug builds require a `.tooltip(…)`. |
| `badge` | `fn(self, text: impl Display) -> Self` | Text after the segment's own, such as a count of changes. |
| `hidden` | `fn(self, hidden: bool) -> Self` | Hides the segment, which narrows away and widens back. Keep declaring it. Hidden, it cannot be chosen or take focus; choose another value when hiding the chosen one. |

```rust
let changed = ui.segmented(&mut input).aria_label("Input mode").children(|group| {
    group.item(Input::Off, "Off");
    group.item(Input::Native, "Native");
    group.item(Input::English, "English");
});
if changed {
    // Switch the input mode.
}
```

## Number input

Declared with `Ui::number_input`. Changed by typing, the up and down arrows,
or the − and + buttons, which step as pressed and again and again while held
(a finger steps once, as it lifts). It fills the remaining width by default;
the − button is disabled at the start of the range, the + button at its end.

```rust
pub fn number_input<'u, N: Num>(
    &'u mut self,
    value: &'u mut N,
    range: RangeInclusive<N>,
) -> Element<'u, 'a, NumberInput<'u, N>>;
```

`value` is written only on user changes, so an out-of-range value shows as is
until then. A reversed range such as `10..=0` means `0..=10`. The `Num` trait
is implemented for `i8`–`i64`, `isize`, `u8`–`u64`, `usize`, `f32` and `f64`.

Builder methods on `Element<'_, '_, NumberInput<'_, N>>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `step` | `fn(self, step: N) -> Self` | The step of the arrow keys and buttons, by default 1. Non-positive steps are ignored. |
| `decimals` | `fn(self, decimals: usize) -> Self` | Decimal places for floats; by default 0 with a whole step and 2 otherwise. |
| `steppers_start` | `fn(self) -> Self` | Puts the − and + buttons before the field. |
| `steppers_end` | `fn(self) -> Self` | Puts the − and + buttons after the field (the default). |
| `steppers_around` | `fn(self) -> Self` | Puts the − button before the field and the + button after it. |
| `small` / `large` | `fn(self) -> Self` | The small / large size. |
| `w` | `fn(self, width: impl Into<Sizing>) -> Self` | The width. A fixed width or `Sizing::Fit` sizes the value field; other rules size the whole widget, the field taking the space beside the buttons. |
| `w_fill` | `fn(self) -> Self` | Takes the remaining width (the default). |

```rust
ui.number_input(&mut price, 0.0..=1000.0).step(0.5).decimals(2).w(160);
if ui.number_input(&mut copies, 1..=99).changed() {
    // Update the preview.
}
```

## Where to go next

- [Custom widgets](widgets-advanced.md) — building your own widgets on top of
  these, from functions to custom drawing.
- [Application lifecycle](app.md) — where `App::ui` runs each frame and how
  responses reach your state.
- [Input and context](context-input.md) — the keyboard, pointer and shortcut
  plumbing behind these widgets.
- Guide — a tour of building an application, windows first.
