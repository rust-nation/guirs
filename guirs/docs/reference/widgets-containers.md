# Container and navigation widgets

English

Reference for the containers and navigation widgets of GUIRS: rows, columns,
grids, stacks, cards, scroll areas, overlays, sidebars, breadcrumbs, tabs,
accordions, collapsible sections, menu items and submenus, pagination, steps,
tables, virtual lists, forms and description lists. These are the widgets that
structure a window and move the user through it; the basic input widgets that
fill them are covered by the input widgets.

All signatures below are taken from the source in `guirs/src/ui/container.rs`,
`sidebar.rs`, `breadcrumb.rs`, `tabs.rs`, `accordion.rs`, `collapsible.rs`,
`menu.rs`, `menu_bar.rs`, `pagination.rs`, `steps.rs`, `table.rs`, `list.rs`,
`form.rs` and `description_list.rs`.

## Overview

Every widget here is declared by a method on `Ui` and either set up through a
builder before it is drawn, or placed by a `children` closure that receives a
fresh `&mut Ui`. The closure pattern lets a container hold any other widget:

```rust
ui.column().gap(4).children(|ui| {
    ui.text("First line");
    ui.button("Second");
});
```

`Response` methods used throughout this page (defined in
`guirs/src/ui/widget.rs`) are the same as for the input widgets: `clicked()`,
`changed()`, `hovered()`, `pressed()`, `focused()` and the rest. Generic
`Element` methods such as `.disabled(bool)` and `.tooltip(…)` apply to every
widget below and are not repeated per widget.

## Container

Containers are declared with `Ui::row`, `Ui::column`, `Ui::stack`,
`Ui::flow`, `Ui::grid`, `Ui::grid_cols`, `Ui::container`, `Ui::card`,
`Ui::skeleton`, `Ui::scroll`, `Ui::overlay` or `Ui::overlay_for`, all
returning a `Container` that is placed by `children`:

```rust
pub fn row(&mut self) -> Container<'_, 'a>;
pub fn column(&mut self) -> Container<'_, 'a>;
pub fn stack(&mut self) -> Container<'_, 'a>;
pub fn flow(&mut self) -> Container<'_, 'a>;
pub fn grid(&mut self, column_min: impl Length) -> Container<'_, 'a>;
pub fn grid_cols(&mut self, columns: u32) -> Container<'_, 'a>;
pub fn container(&mut self, style: Style) -> Container<'_, 'a>;
pub fn card(&mut self) -> Container<'_, 'a>;
pub fn skeleton(&mut self) -> Container<'_, 'a>;
pub fn scroll(&mut self) -> Container<'_, 'a>;
pub fn overlay(&mut self, place: Place) -> Container<'_, 'a>;
pub fn overlay_for(&mut self, anchor: &Response, place: Place) -> Container<'_, 'a>;
```

- `row` — children centered vertically. `column` — children aligned left.
- `grid_cols(n)` — a full-width grid of `n` equal columns, filled row by row;
  a child spans several with `.col_span(n)`. `grid(min)` — as many equal
  columns of at least `min` as fit.
- `stack` — children on top of each other, later ones above; the stack is as
  large as its largest child.
- `flow` — a row that wraps when full.
- `container(style)` — a container with a reusable `Style`.
- `card` — a full-width column with the theme's card padding, gap, surface,
  border, radius and shadow.
- `skeleton` — a pulsing block that stands in for content still loading; as
  wide as its container and one line of text high until sized.
- `scroll` — a vertical scroll area, or horizontal after
  `.flex_row()`. Overflow is clipped and gets a draggable scrollbar. Its size
  along the scroll axis does not grow with the content: fill or fix it.
- `overlay(place)` — a floating layer at `place` (`Place::At(x, y)`,
  `Place::Below(rect)`, …). It takes no space, is not clipped, stays inside
  the window, and its widgets get the pointer first. It shows while declared;
  drive it with an animated value to fade it in and out. `overlay_for(&response, place)`
  is the same, tracking `response.rect()`.

Placing methods:

| Method | Signature | Effect |
| --- | --- | --- |
| `children` | `fn<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R` | Places the container with the children of `f`, returning the result of `f`. Dropped without it, the container is placed empty. |
| `children_with_response` | `fn<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> (R, Response)` | Also returns the container's interaction result. A click on a control inside belongs to that control; one on an image, icon, avatar, badge, key, progress bar or spinner belongs to the container. |
| `when` | `fn(self, condition: bool, f: impl FnOnce(Self) -> Self) -> Self` | Applies `f` when `condition` is true. |
| `when_some` | `fn<T>(self, value: Option<T>, f: impl FnOnce(Self, T) -> Self) -> Self` | Applies `f` to the value when there is one. |

The `Container` forwards to `Style`, so the layout, box, text and decoration
methods of a style chain straight onto it: `w`, `h`, `size`, `w_fill`,
`w_fit`, `h_fill`, `h_fit`, `fill`, `min_w`, `max_w`, `min_h`, `max_h`,
`p`, `px`, `py`, `pt`, `pr`, `pb`, `pl`, `padding`, `gap`, `gap_x`, `gap_y`,
`justify_start` … `justify_evenly`, `items_baseline`, `items_start`,
`items_center`, `items_end`, `items_stretch`, `self_*`, `justify_self_*`,
`center`, `flex_row`, `flex_col`, `flex_wrap`, `flex_nowrap`,
`layout_priority`, `col_span`, `offset`, `m`, `mx`, `my`, `mt`, `mr`, `mb`,
`ml`, `margin`, `absolute`, `top`, `right`, `bottom`, `left`, `inset`,
`inset_x`, `inset_y`, `aspect_ratio`, `bg`, `bg_gradient`, `rounded` and its
per-corner forms, `border` and its per-side forms, `border_dashed`,
`border_dotted`, `border_solid`, `border_none`, `overflow_hidden`,
`overflow_visible`, `shadow`, `box_shadow`, `ring` and `opacity`. Later
methods adjust the style; `style(style)` replaces it.

Theme shortcuts: `rounded_sm` / `rounded_md` / `rounded_lg` /
`rounded_full` (and `_t` / `_r` / `_b` / `_l` / per-corner forms of the first
three and full), `bordered`, `bg_muted`, `bg_surface`, `shadow_sm`,
`shadow_md`, `shadow_lg`.

Text inherited by everything inside: `text_color(Color)`, `muted()`,
`text_sm()`, `text_size(impl Length)`, `tabular_nums(bool)`,
`font_weight(FontWeight)` and the `font_thin` … `font_black` shortcuts,
`italic()`, `not_italic()`, `font(FontKind)`, `mono()`,
`line_height(impl Length)`.

Container-specific behavior:

| Method | Signature | Effect |
| --- | --- | --- |
| `disabled` | `fn(self, disabled: bool) -> Self` | Disables every widget inside when true: dimmed, no pointer or keyboard, skipped by Tab. |
| `hover` | `fn(self, f: impl FnOnce(Style) -> Style) -> Self` | The look while the pointer is over the container or a widget inside; may change background, border, radius, shadow, ring or opacity. Call it after the other style methods. |
| `active` | `fn(self, f: impl FnOnce(Style) -> Style) -> Self` | The look while the primary button is held on it, on top of `hover`. |
| `focus_within` | `fn(self, f: impl FnOnce(Style) -> Style) -> Self` | The look while a control inside has the keyboard focus. |
| `drag_window` | `fn(self) -> Self` | Makes the container work as a title bar: dragging its empty space moves the window, a double click does what it does on the title bar, a right click shows the window menu. Widgets inside keep their clicks. |
| `stick_to_end` | `fn(self) -> Self` | Keeps a scroll area at its end while there: content added at the end stays in view, as in a chat or a log, until the user scrolls away. |
| `both_axes` | `fn(self) -> Self` | Makes a scroll area scroll down and across at once. `Ui::scroll_offset_x` reads how far it is scrolled across. |
| `scrollbar` | `fn(self, show: Scrollbar) -> Self` | Sets when the scrollbar of a scroll area shows. |
| `scrollbar_gutter` | `fn(self) -> Self` | Keeps a strip of a scroll area for its scrollbar, so the bar covers no content. |
| `snap_start` / `snap_center` / `snap_end` | `fn(self) -> Self` | Brings a scroll area to rest with a child's start, center or end at its own once the user stops scrolling. |

```rust
ui.row().w_fill().px(16).py(8).gap(8).children(|ui| {
    ui.heading("Files");
    ui.spacer();
    ui.button("New").primary();
});

ui.grid(160).gap(16).children(|ui| {
    for name in ["Network", "Display", "Sound"] {
        ui.card().children(|ui| {
            ui.heading(name);
        });
    }
});

ui.scroll().w_fill().h(160).stick_to_end().children(|ui| {
    for line in &lines {
        ui.text(line);
    }
});
```

## Sidebar

A navigation sidebar is a column of items beside the page; the library
declares its pieces and the app lays the column out.

Declared with `Ui::sidebar_item`; `Ui::sidebar_label` writes a small muted
heading and returns nothing:

```rust
pub fn sidebar_item<'u, V: PartialEq>(
    &'u mut self,
    current: &'u mut V,
    value: V,
    text: impl Display,
) -> Element<'u, 'a, SidebarItem<'u, V>>;

pub fn sidebar_label(&mut self, text: impl Display);
```

A click, or Space or Enter while focused, sets `current` to `value`,
highlighting the item. Assistive technology reads the items as links, the
highlighted one as the current page.

Builder methods on `Element<'_, '_, SidebarItem<'_, V>>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `icon` | `fn(self, icon: impl Into<IconSource>) -> Self` | An icon before the text. |
| `badge` | `fn(mut self, text: impl Display) -> Self` | Text at the end of the row, such as an unread count. |

```rust
ui.row().fill().children(|ui| {
    ui.column().w(200).h_fill().p(8).gap(2).children(|ui| {
        ui.sidebar_label("Mail");
        ui.sidebar_item(&mut page, Page::Inbox, "Inbox").icon(IconName::Mail).badge(3);
        ui.sidebar_item(&mut page, Page::Archive, "Archive").icon(IconName::Folder);
        ui.spacer();
        ui.sidebar_item(&mut page, Page::Settings, "Settings").icon(IconName::Settings);
    });
    match page {
        Page::Inbox => ui.text("Inbox"),
        Page::Archive => ui.text("Archive"),
        Page::Settings => ui.text("Settings"),
    };
});
```

## Breadcrumb

Declared with `Ui::breadcrumb`. The path to the page shown, as a row of parts
divided by chevrons: each `item` is a link back up the path and the `current`
one, last, is the page itself. Screen readers read it as a navigation
landmark named "Breadcrumb", and the current part as the current page. A path
too long for its place wraps onto another line.

```rust
pub fn breadcrumb(&mut self) -> Breadcrumb<'_, 'a>;
```

`Breadcrumb::children`:

```rust
pub fn children<R>(self, f: impl FnOnce(&mut BreadcrumbUi<'_, 'a>) -> R) -> R;
```

`BreadcrumbUi` methods:

| Method | Signature | Effect |
| --- | --- | --- |
| `item` | `fn(&mut self, text: impl Display) -> Element<'_, 'a, BreadcrumbItem>` | A part that leads back up the path: a link, muted until hovered, that reports `clicked` for a click, or Space or Enter while focused. |
| `current` | `fn(&mut self, text: impl Display) -> Element<'_, 'a, BreadcrumbItem>` | The page the path leads to: plain text, not a link. It comes last. |

`Element<'_, '_, BreadcrumbItem>` adds `.icon(impl Into<IconSource>)` for an
icon before the text, such as a house for the first part.

```rust
ui.breadcrumb().children(|path| {
    if path.item("Home").clicked() {
        // Go to the home page.
    }
    path.current("Inbox");
});
```

## Tabs

Declared with `Ui::tabs`. The tab matching `value` is selected; clicking
another sets `value`. While focused, Left and Right switch tabs, and Home and
End go to the first and the last. Declare the page content after it. A tab
bar too narrow for its tabs scrolls them and follows the selection.

```rust
pub fn tabs<'u, V: PartialEq + Clone, T: Display>(
    &'u mut self,
    value: &'u mut V,
    tabs: &'u [(V, T)],
) -> Element<'u, 'a, Tabs<'u, V, T>>;
```

Tabs are value and text pairs, like select options.

Builder methods on `Element<'_, '_, Tabs<'v, V, T>>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `line` | `fn(self) -> Self` | The line variant, suited to page headers: no background, a line under the selected tab. The default is a raised card. |
| `closable` | `fn(self, closed: &'v mut Option<V>) -> Self` | Gives each tab a close button. A click there, a middle click on the tab, or Delete while the bar has the keyboard (Backspace too on Apple platforms) writes the tab's value to `closed`; it stays until the app removes it. Once the selected tab is gone, the one in its place is selected in the next pass: look the value up without assuming it is there. |
| `disabled_tabs` | `fn(mut self, values: &[V]) -> Self` | Disables the tabs of these values: dimmed, cannot be pressed, passed over by the arrow keys. The app may still show one of them. |

```rust
let mut open = vec![(1, "notes.txt"), (2, "todo.txt")];
let mut closed = None;
ui.tabs(&mut file, &open).closable(&mut closed);
if let Some(closed) = closed {
    open.retain(|&(id, _)| id != closed);
}
```

## Accordion

Declared with `Ui::accordion`. A list of sections, each a title that shows or
hides its content when clicked, or with Space or Enter while focused. Opening
one closes the one that was open; clicking the open one closes it. All start
closed, and the framework keeps which is open. Up and Down move between the
titles, Home and End go to the first and the last. For one section on its
own, use `Ui::collapsible`.

```rust
pub fn accordion(&mut self) -> Accordion<'_, 'a>;
```

`Accordion` builder methods:

| Method | Signature | Effect |
| --- | --- | --- |
| `multiple` | `fn(mut self) -> Self` | Lets several sections be open at once: each opens and closes on its own. |
| `value` | `fn(mut self, value: &'u mut Option<usize>) -> Self` | Keeps which section is open in `value`, as its position from 0, or `None` for none: the app can read it and set it. Without this the framework keeps it. No effect when several may be open. |
| `default_open` | `fn(mut self, index: usize) -> Self` | The section that is open the first time the accordion appears, as its position from 0. |
| `children` | `fn<R>(self, f: impl FnOnce(&mut AccordionUi<'_, 'a>) -> R) -> R` | Places the accordion; `f` declares its sections with `AccordionUi::item`. Returns the result of `f`. |

`AccordionUi::item` declares one section:

```rust
pub fn item<'s>(&'s mut self, title: impl Display) -> AccordionItem<'s, 'a>;
```

`AccordionItem::children` places the section; `f` declares its content while
open. Returns the result of `f`, or `None` while closed. The height follows
the theme's motion when the section opens or closes, and `f` still runs until
the closing transition has finished.

```rust
ui.accordion().value(&mut open).children(|a| {
    a.item("Account").children(|ui| {
        ui.text("Signed in");
    });
    a.item("Billing").children(|ui| {
        ui.text("No invoices yet");
    });
});
if ui.button("Close all").clicked() {
    open = None;
}
```

## Collapsible

Declared with `Ui::collapsible`. A single section whose title expands and
collapses its content when clicked, or with Space or Enter while focused. It
starts collapsed, and the framework keeps whether it is expanded.

```rust
pub fn collapsible(&mut self, title: impl Display) -> Collapsible<'_, 'a>;
```

`Collapsible` builder methods:

| Method | Signature | Effect |
| --- | --- | --- |
| `open` | `fn(mut self, open: &'u mut bool) -> Self` | Keeps whether the section is expanded in `open` instead: the user's clicks change it, and so can the app, as to show a field with an error. |
| `default_open` | `fn(mut self, open: bool) -> Self` | Whether the section starts expanded the first time it appears. |
| `children` | `fn<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> Option<R>` | Places the section; `f` declares its content while expanded. Returns the result of `f`, or `None` while collapsed. The height follows the theme's motion, and `f` still runs until the closing transition has finished. |

```rust
if ui.button("Show the port").clicked() {
    advanced = true;
}
ui.collapsible("Advanced").open(&mut advanced).children(|ui| {
    ui.text("Port 8080");
});
```

## Menu items and submenus

The rows of a menu are declared with `Ui::menu_item`, `Ui::submenu`,
`Ui::menu_separator` and `Ui::menu_label`, inside any menu host: a
`context_menu`, `dropdown_menu`, `popover`, a menu bar menu (below), or
another submenu. The hosts themselves are documented with their own widgets.

```rust
pub fn menu_item(&mut self, text: impl Display) -> Element<'_, 'a, MenuItem>;
pub fn submenu(&mut self, text: impl Display) -> Submenu<'_, 'a>;
pub fn menu_separator(&mut self);
pub fn menu_label(&mut self, text: impl Display);
```

The up and down arrows move between items and Enter chooses one. Choosing an
item closes the menu.

Builder methods on `Element<'_, '_, MenuItem>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `icon` | `fn(self, icon: impl Into<IconSource>) -> Self` | The icon before the text. |
| `shortcut` | `fn(self, shortcut: Shortcut) -> Self` | Shows the keyboard shortcut of the same command at the end of the item. It does not handle the key; `action` shows the bound key and handles it as well. |
| `action` | `fn<A: Action>(self, action: A) -> Self` | Triggers `action` when chosen, so `Ui::action` handles the item and the action's keys in one place. The item shows the action's first key and is disabled while the action is. |
| `description` | `fn(self, text: impl Display) -> Self` | A second, quieter line under the text, saying what the item does. |
| `checked` | `fn(self, checked: bool) -> Self` | Makes the item one that is switched on and off, with a check at its end while `checked`. Choosing it leaves the menu open, so that several can be changed in a row: switch your value when it is clicked. |
| `danger` | `fn(self) -> Self` | A destructive command: the text and icon take the danger color. |

`Submenu` builder methods: `.icon(impl Into<IconSource>)`,
`.description(impl Display)`, `.disabled(bool)`. Hovering, clicking, or
pressing Right, Enter or Space while focused opens it beside the row. Left or
Escape closes only the deepest open submenu and returns focus to its row;
choosing an item inside it closes the whole menu chain. `Submenu::children`
places it:

```rust
pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> Option<R>;
```

It returns the result of `f`, or `None` while closed; closing with its menu,
it fades out — `f` still runs for those frames to draw it, but nothing in it
takes input.

```rust
let file = ui.button("report.txt").ghost().response();
ui.context_menu(&file).children(|ui| {
    if ui.menu_item("Open").clicked() {
        // Open the file.
    }
    ui.submenu("Export").children(|ui| {
        ui.menu_item("PDF");
        ui.menu_item("PNG");
    });
    ui.menu_separator();
    ui.menu_item("Delete").icon(IconName::Trash).danger();
});
```

## Menu bar

Declared with `Ui::menu_bar`, holding menus declared with `Ui::menu`.
Usually the first row of the window.

```rust
pub fn menu_bar(&mut self) -> MenuBar<'_, 'a>;
pub fn menu(&mut self, title: impl Display) -> Menu<'_, 'a>;
```

Clicking a title opens its menu. While one is open, hovering another title
switches to it, and Left and Right move between menus, passing over disabled
ones. Choosing an item, Escape or an outside press closes it. A focused title
opens with Space, Enter or Down, and Up and Down move between items. Items
with an `action` show its key, which works even while the menu is closed.

- `MenuBar::children` places the bar with the menus declared by `f`, and
  returns the result of `f`.
- `Menu::children` places the title; `f` declares the items while open.
  Returns the result of `f`, or `None` while closed. Closing the bar, it fades
  out: `f` still runs for those frames to draw it, but nothing in it takes
  input. `Ui::menu` panics in debug builds when declared outside
  `MenuBar::children`.

```rust
ui.menu_bar().children(|ui| {
    let chosen = ui.menu("Sort").children(|ui| {
        if ui.menu_item("By Name").clicked() {
            return Some("name");
        }
        ui.menu_item("By Date").clicked().then_some("date")
    });
    if let Some(Some(order)) = chosen {
        // Sort by `order`.
    }
});
```

## Pagination

Declared with `Ui::pagination`. Page controls for `pages` pages, setting
`page`, from 0: the buttons show 1, 2, 3 and so on, while the value stays an
index an app can multiply by its page size. The previous and next buttons
stand beside the numbers, with the pages either side of the current one and
an ellipsis where pages are left out. Nothing is shown when there is one page
or none. Picking another page reports `changed`. The app keeps `page` below
`pages`: a page past the end shows as the last.

```rust
pub fn pagination<'u>(
    &'u mut self,
    page: &'u mut usize,
    pages: usize,
) -> Element<'u, 'a, Pagination<'u>>;
```

Builder methods on `Element<'_, '_, Pagination<'_>>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `siblings` | `fn(self, siblings: usize) -> Self` | How many pages to show on each side of the current one, 1 by default and at most 5. The first and last pages always show, and an ellipsis never stands for fewer than two pages. |
| `simple` | `fn(self) -> Self` | Shows just the current page and the count, with the previous and next buttons, in place of the page numbers: `‹ 3 / 5 ›`. For a narrow toolbar or footer. |

```rust
if ui.pagination(&mut page, 12).changed() {
    // Show the rows of page `page`.
}
ui.pagination(&mut page, 5).simple();
```

## Steps

Declared with `Ui::steps`. The stages of a task done one after another, such
as the pages of a wizard or the states of an order, in a row joined by lines.
`current` is the index of the step being done, from 0: those before it show a
check mark, and those after it are muted. Past the last step, every step is
done. Steps in a row take the width they need and are cut off where the row
is too narrow for them: use `vertical` there.

```rust
pub fn steps(&mut self, current: usize) -> Steps<'_, 'a>;
```

`Steps::vertical` lays the steps out in a column, each with its description
beside it, as for a history or a narrow sidebar. `Steps::children` declares
the steps with `f`, returning what it returns.

`StepsUi::item` declares one step:

```rust
pub fn item(&mut self, text: impl Display) -> Element<'_, 'a, StepItem>;
```

Builder methods on `Element<'_, '_, StepItem>`:

| Method | Signature | Effect |
| --- | --- | --- |
| `description` | `fn(mut self, text: impl Display) -> Self` | Muted text under the step's name, such as what it asks for or when it was done. |
| `icon` | `fn(self, icon: impl Into<IconSource>) -> Self` | An icon in place of the step's number, or of its check mark once done. |
| `failed` | `fn(self, failed: bool) -> Self` | Marks the step as failed, in the danger color with a cross, as when a payment is declined on the current step. |

```rust
ui.steps(page).children(|steps| {
    steps.item("Account");
    steps.item("Profile").description("Name and photo");
    steps.item("Review");
});
if ui.button("Next").disabled(page == 3).clicked() {
    page += 1;
}
```

## Table

Declared with `Ui::table`. A table with a fixed header and a virtualized
body, declared cell by cell: only the visible rows are built. It fills the
width it is given; columns wider than that scroll across, the header with the
rows, and Left and Right scroll them while the table has the keyboard.

```rust
pub fn table<'u>(&'u mut self, columns: &'u [TableColumn<'u>], rows: usize) -> Table<'u, 'a>;
```

### Columns

`TableColumn::new(title)` creates a column headed `title`. Columns without a
set width share the remaining width.

| Method | Signature | Effect |
| --- | --- | --- |
| `w` | `fn(self, width: impl Into<Sizing>) -> TableColumn<'c>` | The width; a plain length is a fixed width. |
| `w_fill` | `fn(self) -> TableColumn<'c>` | Takes the remaining width, at least 40 logical pixels. |
| `align` | `fn(mut self, align: Align) -> TableColumn<'c>` | The horizontal alignment of the content: start (default), center or end. |
| `sortable` | `fn(mut self) -> TableColumn<'c>` | Lets the user sort by this column. With `Table::sort` bound, clicking the header cycles ascending, descending and unsorted. A header arrow shows the direction. |
| `resizable` | `fn(self) -> TableColumn<'c>` | Lets the user resize the column by dragging its header's right edge. A double click there restores the declared width. The edge is also a Tab stop: Left and Right narrow and widen the column, and Enter restores the declared width. |

### Sort

`Sort` holds a table's sort column and direction, bound with `Table::sort`.
The application sorts the rows; the table does not.

```rust
pub struct Sort {
    pub column: usize,
    pub direction: SortDirection,
}

impl Sort {
    pub const fn ascending(column: usize) -> Sort;
    pub const fn descending(column: usize) -> Sort;
    pub fn order(self, ordering: Ordering) -> Ordering; // reverses for descending
}

pub enum SortDirection { Ascending, Descending }
```

### Table builder

`Table` defaults to the container's width, as tall as the rows up to 240
logical pixels, rows of the theme's row height.

| Method | Signature | Effect |
| --- | --- | --- |
| `row_height` | `fn(mut self, row_height: impl Length) -> Self` | The row height in logical pixels. Rows hold text, so the height grows with the window's text size as the theme's heights do. |
| `w` | `fn(mut self, width: impl Into<Sizing>) -> Self` | The width; a plain length is a fixed width. By default the table fills the width it is given. |
| `h` | `fn(mut self, height: impl Into<Sizing>) -> Self` | The height including the header. By default as tall as its rows, up to 240, and scrolls beyond that. |
| `h_fill` | `fn(self) -> Self` | Takes the remaining height. |
| `empty` | `fn(mut self, content: impl FnOnce(&mut Ui<'a>) + 'u) -> Self` | Content shown centered inside the table body when there are no rows. |
| `selected` | `fn(mut self, row: &'u mut Option<usize>) -> Self` | Binds the selected row, which is highlighted. Without it the table keeps the row itself. A click or secondary click on a row, or the arrow keys while focused, change it. It is an index: rows past it clear it; when rows before it are removed or the rows are reordered, update it to follow the record. |
| `selection` | `fn(mut self, rows: &'u mut BTreeSet<usize>) -> Self` | Allows selecting several rows. Click selects a row, Command-click (Control outside macOS) toggles it and Shift-click selects from the last non-Shift one. Focused arrows move, or with Shift extend, the selection; Command + A selects all. `selected` is the last chosen. Rows past the end are taken out of it. |
| `sort` | `fn(mut self, sort: &'u mut Option<Sort>) -> Self` | Binds the sort; `None` means unsorted. Sortable headers become buttons that change it. The table does not reorder rows: declare them sorted when `TableResponse::sort_changed` is true. |
| `column_widths` | `fn(mut self, widths: &'u mut Vec<f32>) -> Self` | Binds the widths of resizable columns, to keep them. One logical-pixel width per column; negative means declared. An empty vector is filled. |
| `scrollbar` | `fn(mut self, show: Scrollbar) -> Self` | Sets when the table's scrollbar shows. |
| `scrollbar_gutter` | `fn(mut self) -> Self` | Keeps a strip of the table for its scrollbar, so the bar covers no row. |
| `snap_start` / `snap_center` / `snap_end` | `fn(mut self) -> Self` | Brings the table to rest with a row's start, center or end at its own once the user stops scrolling. |
| `show` | `fn(self, row: impl FnMut(&mut TableRow<'_, 'a>, usize)) -> TableResponse` | Places the table. `row` declares visible cells in column order. |

### Rows and the result

`TableRow` declares the cells of one row, in column order:

| Method | Signature | Effect |
| --- | --- | --- |
| `text` | `fn(&mut self, text: impl Display) -> Element<'_, 'a, Text>` | The next cell with `text` on one line, shortened when it does not fit. |
| `cell` | `fn<R>(&mut self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R` | The next cell with content from `f`, returning its result. |
| `tooltip` | `fn(&mut self, text: impl Display)` | Shows `text`, formatted only on hover, in a tooltip over this row. |

`TableResponse` reports the table's interaction for one frame:

| Method | Signature | Effect |
| --- | --- | --- |
| `response` | `fn(&self) -> Response` | The response of the whole table. Covers clicks of every kind on rows or empty space; `changed` means a new selection. Pass it to `Ui::context_menu` for a context menu. |
| `activated` | `fn(&self) -> Option<usize>` | The row double-clicked, or activated with Enter while the table is focused. |
| `changed` | `fn(&self) -> bool` | Whether the user changed the selection this frame. Changes the application makes to the bound value do not count. |
| `hovered` | `fn(&self) -> Option<usize>` | The row under the mouse pointer. A touch does not hover. |
| `sort_changed` | `fn(&self) -> bool` | Whether the user changed the sort this frame. The bound `Sort` already holds the new value; sort the rows again when this is true. |

A click or secondary click selects a row; double click or Enter activates it.
Arrows, Page Up, Page Down, Home and End move the selection; with no row
selected, Down, Page Down and Home go to the first row, and Up, Page Up and
End to the last, as in a list box. Any selection change scrolls into view.

```rust
let columns = [
    TableColumn::new("Name").sortable(),
    TableColumn::new("Size").w(80).align(Align::End),
];
let mut sort = None;
let table = ui.table(&columns, sizes.len()).sort(&mut sort).show(|row, i| {
    row.text(names[i]);
    row.text(format_args!("{} KB", sizes[i])).muted();
});
if table.sort_changed()
    && let Some(sort) = sort
{
    sizes.sort_by(|a, b| sort.order(a.cmp(b)));
}
if let Some(i) = table.activated() {
    // Double-click or Enter opens names[i].
}
```

## List

Declared with `Ui::list`. A virtual list of `count` rows: at any scroll
position only one screen of rows is built, laid out and drawn, so it works
with hundreds of thousands of rows. It fills its container's width by
default.

```rust
pub fn list(&mut self, count: usize) -> List<'_, 'a>;
```

`List` builder methods:

| Method | Signature | Effect |
| --- | --- | --- |
| `row_height` | `fn(mut self, height: impl Length) -> Self` | The row height in logical pixels; the default is the theme's row height. It replaces `estimated_row_height`: the last one set counts. |
| `estimated_row_height` | `fn(mut self, height: impl Length) -> Self` | Lets each row be as tall as its content, with text that wraps, as in a chat or a feed. `height` is what a row is expected to take: rows are measured as they come into view and count as that tall before, so the scrollbar adjusts a little as it goes. The rows in view stay where they are as the heights above them change. |
| `w` / `h` | `fn(mut self, size: impl Into<Sizing>) -> Self` | The width / height; a plain length is fixed. |
| `h_fill` / `fill` | `fn(mut self) -> Self` | Takes the remaining height / width and height. |
| `bordered` / `rounded_md` | `fn(mut self) -> Self` | A 1 pixel border in the theme's border color; the theme's control radius. |
| `style` | `fn(mut self, style: Style) -> Self` | Replaces the list's style. |
| `stick_to_end` | `fn(mut self) -> Self` | Keeps the list at its last row while it is there: rows added at the end stay in view, as in a chat or a log. The list starts at its end. |
| `scrollbar` / `scrollbar_gutter` | `fn(mut self, …) -> Self` | As on a scroll container. |
| `snap_start` / `snap_center` / `snap_end` | `fn(mut self) -> Self` | Brings the list to rest with a row's start, center or end at its own once the user stops scrolling. |
| `scroll_smooth` | `fn(mut self) -> Self` | Makes the list glide to a row that code scrolls it to, instead of jumping. One list glides at a time. |
| `show` | `fn(self, row: impl FnMut(&mut Ui<'a>, usize)) -> Response` | Places the list and returns its interaction result. `row` is called only for the visible rows, each keyed by its index. As with containers, the pointer over a widget in a row counts as over the list. Pass the result to `Ui::context_menu` for a context menu on the list. |
| `row_key` | `fn<K: Hash>(self, key: impl Fn(usize) -> K) -> KeyedList` | Names each row by something that stays with it, such as a message's number, for rows that come and go. When rows are added or removed above the view, the rows in view stay where they are, and what a row holds, such as keyboard focus, stays with that row. `key` is called here, not later, so `KeyedList::show` may change the data it reads. `KeyedList::show` places the list as `List::show` does. |

Scrolling helpers on `Ui`:

| Method | Signature | Effect |
| --- | --- | --- |
| `scroll_to_row` | `fn(&mut self, list: &Response, row: usize)` | Scrolls the list just enough to show row `row`. Takes effect this frame; the rows far from the view are still not declared. A row past the end shows the last row. A row already shown asks for nothing. A list made with `scroll_smooth` glides there instead. |
| `top_row` | `fn(&self, list: &Response) -> (usize, f32)` | The row at the top of the list, and how far that row is scrolled up out of view in logical pixels, as of the last layout; `(0, 0.0)` for an empty list or one not laid out yet. Keep the two, or the row's key and the offset, to open the list at the same place the next time. Unlike a scroll offset, they hold in a list with estimated heights. |
| `set_top_row` | `fn(&mut self, list: &Response, row: usize, offset: impl Length)` | Scrolls so that row `row` is at the top with `offset` pixels of it above, as far as the content allows: to open it where the user left off, or to jump to a row. Takes effect this frame and stops a fling. Asked every frame, it lets the window idle while nothing moves. |

```rust
let list = ui.list(100_000).row_height(24).h(240).show(|ui, row| {
    ui.text(format_args!("Row {row}"));
});
if let Some(row) = jump.take() {
    ui.scroll_to_row(&list, row);
}

ui.list(messages.len()).estimated_row_height(48).h(240).stick_to_end()
    .row_key(|row| messages[row].id)
    .show(|ui, row| {
        ui.text(messages[row].body);
    });
```

## Form

Declared with `Ui::field` and, for aligned label columns, `Ui::form`.

```rust
pub fn field(&mut self, label: impl Display) -> Field<'_, 'a>;
pub fn form(&mut self) -> Form<'_, 'a>;
```

A field is a labelled field for the control declared by its `children`. The
label names the control for assistive technology and focuses it on click. It
sits above the control, or beside it in a form. A form's field labels form a
right-aligned column, as wide as the widest, beside the controls.

`Field` builder methods:

| Method | Signature | Effect |
| --- | --- | --- |
| `description` | `fn(mut self, text: impl Display) -> Self` | A note below the control. |
| `error` | `fn(mut self, text: impl Display) -> Self` | An error in the danger color below the control, whose value is reported as invalid. Text inputs, selects, comboboxes and pickers in the field also take the danger color in their border and focus ring, unless `error_frame` turns that off. Pass it only while there is one, as with `when_some`. |
| `error_frame` | `fn(mut self, on: bool) -> Self` | Whether an `error` also frames the control in the danger color; on by default. |
| `required` | `fn(mut self) -> Self` | Adds an asterisk to the label and reports the control as required. The application still checks the value. |
| `when` / `when_some` | as on `Container` | Applies `f` when there is a condition / value. |
| `children` | `fn<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R` | Places the field with the control declared by `f`, and returns the result of `f`. |

`Form::children` places the form with the fields declared by `f`, and returns
the result of `f`.

```rust
let problem = (!email.contains('@')).then_some("Enter an email address.");
ui.field("Email").required().when_some(problem, |f, p| f.error(p)).children(|ui| {
    ui.text_input(&mut email);
});

ui.form().children(|ui| {
    ui.field("Name").children(|ui| {
        ui.text_input(&mut name);
    });
    ui.field("Sound").children(|ui| {
        ui.switch(&mut sound, "Play sounds");
    });
});
```

## Description list

Declared with `Ui::description_list`. Read-only values beside their labels,
such as the details of an order or a file. The muted labels share a column
sized to the widest label where space allows; the list gives values room for
their contents, stacking all labels above their values if the two columns
cannot fit. Long labels and text values wrap. For values the user edits, use
a form; for many records with the same values, a table.

```rust
pub fn description_list(&mut self) -> DescriptionList<'_, 'a>;
```

`DescriptionList::vertical` always puts each label above its value, letting
text wrap to the panel's width. `DescriptionList::children` declares the
items with `f`, returning what it returns.

`DescriptionListUi` methods:

| Method | Signature | Effect |
| --- | --- | --- |
| `item` | `fn(&mut self, label: impl Display) -> DescriptionItem<'_, 'a>` | An item named `label`, whose value is given to `text` or declared by `children`. |
| `key` | `fn<R>(&mut self, key: impl Hash, f: impl FnOnce(&mut DescriptionListUi<'_, 'a>) -> R) -> R` | Identifies the items in `f` by `key`. Use a stable key for each item that can move, appear or disappear, so that focus and other widget state stay with its value. |

`DescriptionItem` places its value:

| Method | Signature | Effect |
| --- | --- | --- |
| `text` | `fn(self, text: impl Display)` | Places the item with `text` as its value. |
| `children` | `fn<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R` | Places the item with the value declared by `f`, such as a badge, a link or a button to copy it, and returns the result of `f`. |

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

## Where to go next

- [Basic input widgets](widgets-basic.md) — the buttons, checkboxes, selects
  and sliders that fill these containers.
- [Elements and builders](element.md) — the `Element` methods every widget
  here accepts, from sizing to accessibility.
- [Layout](layout.md) — how the containers above size and align their
  children.
- [Application lifecycle](app.md) — where `App::ui` runs each frame and how
  responses reach your state.
- [Input and context](context-input.md) — the keyboard, pointer and shortcut
  plumbing behind menus, tabs and tables.
