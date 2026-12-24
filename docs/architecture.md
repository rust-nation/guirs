# Architecture

How the framework is put together inside, and where a change goes. This page is for people
changing GUIRS itself, not for people using it.

## The idea a refactor is held to

A module is **deep** when a small interface hides a lot of behaviour, and **shallow** when a
caller has to know almost as much as the implementation does. Depth is what makes a change
local: one concept, one place to edit, one place that can say whether a widget is right.

The question asked of every candidate below is the deletion test: *does deleting this and
concentrating its work elsewhere make the codebase smaller to understand, or only move it?*

## The widgets: `ui/chrome.rs`

A control is not only its pixels. Before it draws, it needs an identity, a `Response`, a claim
on the keyboard, a node in the tree, a place in the pointer and Tab orders, and a description
for assistive technology. Those are seven steps with an order.

They used to be seven loose `Ui` methods that each of 36 widgets called for itself. The
eleventh line — the Tab stop — was missing in 23 of them, and nothing said so: a widget without
one draws, hovers, clicks and announces itself, and is simply skipped by the keyboard.

`Ui::chrome` does all seven and returns a `Chrome`:

```ignore
fn show(self, ui: &mut Ui<'_>) -> Response {
    let mut c = ui.chrome(Kind::Check, Role::CheckBox, style);   // the seven steps
    if c.response.clicked || c.activated { /* the widget's own state */ }
    let checked = ui.anim(&mut c, 1.0);                          // a slot of its own
    ui.leaf(inner, (0.0, 0.0), Content::Check { checked, .. });
    ui.end(c, |a| a.toggled = Some(true))                        // description, close
}
```

Rules the seam keeps:

- **One place for the order.** A widget never calls `respond`, `open`, `interactive`,
  `describe` or `tree.close` itself. If it needs something different, that is a `Spec` variant
  here, not a special case at the call site.
- **Slots are handed out, not chosen.** `ui.anim` and `ui.fade` take the next free slot, so two
  animations of one widget cannot collide and nobody writes `id, 3` by hand.
- **The description is composed in one call.** `ui.end` sets what the enclosing scope decides
  (disabled) and the widget says the rest.
- **What the widget keeps** is its own state and its own pixels. That is the whole point: the
  pixels differ per widget, everything around them does not.

`tests/chrome.rs` is the contract: every control is found by role and name, sits in the Tab
order, takes a click and Space, reports its state, and does nothing while disabled. A widget
added to that file gains a keyboard and a screen reader for free, and a widget that breaks the
contract fails the build.

### Status

Ported: `button`, `checkbox`, `switch`, `toggle` (with the `Face` that grouped toggles share),
`breadcrumb`, `sidebar`, `menu` (the row every menu, select list and popover shares), `steps`,
`pagination`, `tabs` (each tab), `accordion` and `collapsible` (their headers), `radio` and
`menu_bar` (each menu title).

Remaining, by shape:

| Shape | Widgets | What the port needs |
|---|---|---|
| One node, one state | `rich_text` (a link), `time_input` | cheapest left |
| Items under a roving focus | `toggle_group` (works through `Face` already), `reorderable`, `segmented` | a group keeps one Tab stop for all its items, so the item calls [`Ui::register_item`] with the stop its group named. `segmented` also hides an item mid-animation and describes it only once shown, which a port has to keep |
| Only shows something | `avatar`, `image`, `icon`, `badge`, `toast` | `Register::Decoration`, already there |
| Composite: parts own the presses | `slider`, `range_slider`, `table`, `tree`, `combobox`, `select`, `calendar`, `color_picker`, `text_input`, `resizable`, `list`, `reorderable` | `take_from_parts`; port these last, one at a time, or not at all — their interfaces genuinely differ |

Two traps, both found by the tests rather than by the compiler:

- **The close.** The seam closes the node in `Ui::end`, so a port must *delete* the `tree.close()`
  that used to be there. Left in, it closes the parent one node early: the text input under a
  steps list collapsed to 20 px wide, and `zero_alloc::steady_frames_do_not_allocate` caught it
  through a layout assertion. A wrapper the widget opens *around* its own node keeps its close.
- **The id.** A widget that keyed state by an id from its own `next_id` must take the seam's id
  instead. `collapsible` read its open/closed toggle under the old id and wrote it under the
  new one, so the first click opened the section and the next frame closed it again.
  `a_collapsible_header_toggles_its_body` caught it. Delete the `next_id` when porting.

## The element kinds

`element.rs` holds `Content`, an enum of 17 kinds. A kind is four facts: how it draws, what it
hashes to (a change in the hash *is* the damage), how far its ink reaches past its box, and
whether it antialiases text. Those facts used to live in three files — `paint.rs` drew,
`context/damage.rs` hashed and measured, `element.rs` answered for the overflow — so a kind was
a set of match arms with no link between them, and one that drew but did not hash compiled fine
and froze on screen.

Each kind now answers for itself, in its own file under `element/`:

```ignore
// element/check.rs
pub(crate) fn paint(frame, theme, rect, clip, (checked, mixed, hover)) { .. }
pub(crate) fn hash(h, (checked, mixed, hover)) { hash_tagged(3, &[checked, mixed, hover], h) }
```

`paint.rs` and `damage.rs` keep one dispatch each, so they describe *how to walk the tree*, not
*what each kind is*. The enum stays: it lives in a `Vec`, so a trait object would cost an
allocation per node. Every hash writes `tag, f32 bits…` through `element::hash_tagged`, so the
byte stream is the one damage compared before the move — the tags are the old discriminants and
must not be reused.

Moved: `Rule`, `Check`, `Radio`, `Switch` (with `shape.rs` holding the edge the two choices
share), and the three text kinds — `Text`, `Rich` (`rich_text.rs`) and `Input` — which read
`element::Tables`: the strings, shaped lines, runs, placed pieces and highlights a frame fills as
it builds. `Tables::of(ctx)` is built once per node in `paint.rs` and handed over, so a kind
never reaches into the whole `Context` for a table.

`Drawing` joined them (`element/drawing.rs`): a canvas's commands and the replay that draws
them at the canvas's origin, reading `Tables::cmds` and `Tables::paths`.

Two kinds stay in `paint.rs`, on purpose: `Box`, which draws nothing, and `Custom`, which needs
the app — generic over `App` — so it cannot be dispatched from `element/` without a trait
object. That is a decision for whoever wants it, not a default: it would put one dynamic call
per custom node into the frame.

`paint.rs`: 974 lines to 620. `context/damage.rs`: 721 to 578. `tests/damage.rs` guards what
this refactor could silently break: an unchanged frame is not damaged, a changed word is, typing
in a field repaints, and a canvas redraws only when its commands change.

## After that

1. **`guirs-render::Renderer`** carries five jobs in one struct: presenting, the damage set and
   its history, the wallpaper compositor, the glyph and stroke caches, and the thread count.
   *Started:* the damage state has moved out into `guirs-render/src/damage.rs` — one `Damage`
   owning the declared region, the pixels to move, the last four frames and the stale flag,
   with `plan` beside it and its test moved from `renderer/tests.rs` to `damage/tests.rs`.
   Still in `Renderer`: presenting, the wallpaper compositor, the caches and the thread count.
2. **`app/view.rs`** is the window shell: 38 fields, four independent machines (IME triple, edge
   resize, drag-out, show/hide) plus the framework context. One module per machine, tests beside
   them.
3. **`Context`** is 227 fields, 178 of them `pub(crate)`, reached into from 67 files. The nine
   `context/*` files are partial impls on one struct, so they are folders, not boundaries. Do
   this late and one state group at a time (`pointer`, `focus`, `popups`, `content`): it is
   mechanical but wide, and it is much easier once widgets go through one call.
4. **`platform.rs`** expresses five real targets as 141 `cfg(` branches inside ~50 function
   bodies; nothing states what a target must provide. One `Platform` of function pointers built
   per target would let a test stand behind the seam. Worth it when a target is added, not
   before.

## Order, and why

`chrome` → `element` → `Renderer` → `view` → `Context` → `platform`. Each earlier step shrinks
the surface the next one has to touch, and each is verifiable on its own: `cargo check`,
`cargo test`, and the contract test in `tests/chrome.rs`.

What is deliberately not proposed: splitting `ui/` into categories by kind of widget. Moving
files does not change what a caller must know, so it would be churn without depth.

## Notes for whoever runs the checks

- `cargo test -p guirs` builds the `#[cfg(test)]` modules, and `ui/toast/tests.rs:14` cannot on
  rustc 1.98: it reaches a `macro_export` macro (`actions!`) by absolute path, which is now a
  hard error. The integration tests (`--test chrome`, `--test zero_alloc`, `--test i18n`) build
  the library without that module and are the working safety net.
- `cargo fmt -p guirs` reformats about 140 files that are not part of any change here (trailing
  blank lines at the end of files). Format the files you touch, not the workspace.
