# guirs Codebase Audit Report

**Scope:** `d:\Github\guirs\guirs` (Rust crate `guirs`, Android Java sources in `android/java/`, and workspace-level CI/docs context)  
**Mode:** Read-only audit verified directly against source files  
**Date:** 2026-12-24

---

## 1. Executive Summary

**guirs** is a cross-platform Rust GUI framework targeting Windows, macOS, Linux (X11/Wayland), Android, iOS, and Web. It pairs a custom layout/rendering engine and rich widget library (`src/ui/`) with native platform bridges (`src/platform/`, `android/java/`), built-in `accesskit_winit` accessibility wiring, Unicode BiDi/IME text editing, and extensive doctest/integration test coverage.

### Overall Health
The codebase is **structurally healthy and clean**:
- Zero `unsafe` in core or UI modules (`unsafe_code = "deny"` workspace lint).
- Zero `TODO`/`FIXME`/`HACK`/`XXX`/`todo!`/`unimplemented!` markers in `src/`, `tests/`, `examples/`, `android/`, or `Cargo.toml`.
- Strong text editor (`src/ui/text_input/editor.rs`), variable-height virtualized lists (`src/ui/list/rows.rs`), broad `accesskit` role coverage, and 1,440 passing doctests.
- **Zero compiler or clippy warnings** under workspace lint rules.

However, the audit identified **1 critical**, **11 high**, **43 medium**, and **30 low** verified findings — concentrated in FFI/platform edge cases, cross-platform feature parity, missing CI/packaging hygiene, and specific widget/a11y bugs.

### Top Risks
1. **32-bit Android ABI UB (`critical`):** `AChoreographer_frameCallback` uses `c_long` instead of `i64` (`src/platform/android/frame_clock.rs:19,83`).
2. **Release/CI blind spots (`high`):** No GitHub Actions / CI workflows in `.github/`, and `guirs/LICENSE` + `guirs/NOTICE` are 10-byte stub files containing literal `../LICENSE` / `../NOTICE`.
3. **Runtime panics & silent breakage (`high`):** `pagination.rs:64` integer underflow on `pages == 0`; `inertia.rs:146-148` division by zero producing `NaN`; `windows/appearance.rs:150-156` aborting all registry watches on a single missing key; `view.rs:517` rendering drag-out previews with moved-out default fonts.
4. **Platform parity & accessibility gaps (`high`):** No drag-and-drop on Linux/Android/iOS/Web, no clipboard images on Android/Web or native Wayland clipboard, no file dialogs on iOS/Android/Web, and incomplete `accesskit` text-run/incremental-update/action support.

### Build, Lint & Test Status

| Check | Command | Result | Details |
|---|---|---|---|
| **Check** | `cargo check --workspace --all-targets` | **PASS** | `EXIT:0`, 12.44s, 0 errors, 0 warnings |
| **Clippy** | `cargo clippy --workspace --all-targets` | **PASS** | `EXIT:0`, 26.21s, 0 warnings (`unsafe_code = "deny"`, `missing_docs = "warn"`, `broken_intra_doc_links = "warn"`, `todo = "warn"`, `undocumented_unsafe_blocks = "warn"`, `doc_markdown = "warn"`) |
| **Tests (default toolchain)** | `cargo test --workspace` | **FAIL** | `EXIT:101` — active default toolchain `stable-x86_64-pc-windows-gnu` lacks MinGW `dlltool.exe` |
| **Tests (MSVC toolchain)** | `cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast` | **1 FAIL** | `guirs --lib`: 171 passed, **1 failed** (`platform::windows::drop::tests::what_is_dragged_over_a_window_is_reported_where_it_is_and_taken_on_a_drop` at `src/platform/windows/drop/tests.rs:88` — `OpenClipboard Failed (HRESULT(0x800401D0))`). Integration: 532/532. Standalone: `chrome` 18/18, `damage` 4/4, `zero_alloc` 5/5, `i18n` 0/0 (feature-gated). Doctests: 1,440/1,440 (5 ignored). Other workspace crates: all passed (`guirs-icons` 184/184, `guirs-test` 56/56 + 13/13 doc, `guirs-render` 160/160 doc). |

---

## 2. Severity Summary Table

| Area | Critical | High | Medium | Low | Total |
|---|---|---|---|---|---|
| **Platform** (`src/platform/**`, `android/java/**`) | 1 | 5 | 16 | 7 | **29** |
| **Core** (`src/*.rs`, `src/app/`, `src/context/`, etc.) | 0 | 3 | 12 | 9 | **24** |
| **UI** (`src/ui/**`) | 0 | 1 | 10 | 9 | **20** |
| **Quality** (build, test, CI, docs, metadata) | 0 | 2 | 5 | 5 | **12** |
| **Total** | **1** | **11** | **43** | **30** | **85** |

*Counts reflect post-verification adjustments: 1 finding downgraded (`windows/drag.rs:217-221`, high → medium) and 1 duplicated finding merged (`src/framework/` counted once under Core).*

---

## 3. What's Wrong

### 3.1 Critical (1)

- **`[platform/soundness/ffi]` `src/platform/android/frame_clock.rs:19,83`** — `AChoreographer_frameCallback` signature uses `c_long` instead of `i64` (`int64_t`). On 32-bit Android targets (`armv7-linux-androideabi`, `i686-linux-android`), `c_long` is 32-bit, causing an ABI mismatch and UB on every frame callback.
  - **Evidence:** `type FrameCallback = unsafe extern "C" fn(frame_time_nanos: c_long, data: *mut c_void);` (and `frame(_: c_long, data: *mut c_void)` at `:83`). NDK `<android/choreographer.h>` specifies `int64_t frameTimeNanos`.

### 3.2 High (11 — defects & blockers; parity/missing items also summarized in §4)

#### Platform
- **`[platform/bug]` `src/platform/windows/appearance.rs:150-156`** — Registry watcher aborts silently and stops watching **all** settings (dark mode, text scale, font smoothing) if any single one of the 3 registry keys fails to open or notify (e.g., `Software\Microsoft\Accessibility` missing on older or fresh Windows installs).
  - **Evidence:** `if watched.is_empty() || !watched.iter().all(Watched::notify) { return; }`
- **`[platform/bug]` `src/platform/windows/file_dialog.rs:37,39,173-218,256-285`** — Folder picker uses legacy `SHBrowseForFolderW` with a fixed `MAX_PATH` (260 UTF-16 units) buffer (`:39,259`), truncating/failing paths longer than 260 chars. File picker (`:173-218`) uses legacy `GetOpenFileNameW`/`GetSaveFileNameW` with a fixed 32 Ki-unit buffer (`:37`), so large multi-select fails with `FNERR_BUFFERTOOSMALL` and returns `None`.
  - **Evidence:** `let mut path = vec![0u16; MAX_PATH];` (`:259`), `let mut buffer = vec![0u16; BUFFER];` (`:176`).

#### Core
- **`[core/bug]` `src/app/view.rs:517` + `src/app/runner.rs:119`** — `start_drag_out` renders the drag preview chip using `&self.options.fonts`, which is always `FontSet::default()` because `Runner::new` moved the app's fonts out via `std::mem::take(&mut options.fonts)`. Custom/embedded fonts are lost in drag-out previews.
  - **Evidence:** `runner.rs:119` `let fonts = std::mem::take(&mut options.fonts);` → `view.rs:517` `drag_image(&out.label(), theme, &self.options.fonts, scale, zoom);`.
- **`[core/bug]` `src/inertia.rs:146-148`** — `Inertia::notch` divides by `distance` (`left + delta`) without guarding `distance == 0.0`. When `delta == 0.0`, `glide.distance * delta > 0.0` is false, leaving `left == 0.0`, `distance == 0.0`, and `speed * duration / distance` yielding `NaN` (which `.clamp()` passes through), corrupting `glide.left()`.
  - **Evidence:** `let (distance, duration) = (left + delta, (GLIDE + ran).min(longest)); let start = speed.map_or(START, |speed| (speed * duration / distance).clamp(RESUME, START));`

#### UI
- **`[ui/panic]` `src/ui/pagination.rs:64`** — Integer underflow panic when `pages == 0`. `(*page).min(pages - 1)` executes before the `if pages <= 1 { return ui.end(c, |_| {}); }` guard at `:71`, contradicting the doc promise at `:25` ("Nothing is shown when there is one page or none"). Panics in debug builds; wraps to `usize::MAX` in release.
  - **Evidence:** `src/ui/pagination.rs:64` vs `:71`.

#### Quality / CI / Packaging
- **`[quality/ci]` `D:\Github\guirs\.github\`** — No GitHub Actions or other CI workflow files exist anywhere in `.github/` (only `copilot-instructions.md`). No automated cross-platform build, clippy, test, or feature-matrix gate protects PRs.
- **`[quality/metadata]` `guirs/LICENSE:1`, `guirs/NOTICE:1`** — Committed as regular files (git mode `100644`), not symlinks (`120000`), containing literal text `../LICENSE` and `../NOTICE`. Publishing `guirs` to crates.io ships broken 10-byte stub license/notice files (and Windows checkouts with `core.symlinks=false` cannot resolve them).

*(The remaining 4 High items — 3 platform parity gaps and 1 core accessibility gap — are detailed in §4.)*

### 3.3 Medium

#### Platform (14 defects + 2 parity/missing items in §4)
- **`[platform/soundness/ffi]` `src/platform/windows/drag.rs:192-221`** *(downgraded from high)* — `show_image` copies `image.pixels.len()` `u32`s into the `CreateDIBSection` buffer without checking `image.pixels.len() == (image.width * image.height) as usize`. Currently latent because `DragImage` is `pub(crate)` and constructed only in `src/drag_out.rs`, but lacks a defensive bounds check.
- **`[platform/bug/ffi]` `src/platform/windows/drag.rs:93-97`** — `IDataObject::GetData` leaks the `GlobalAlloc` handle (`global`) if `GlobalLock(global)` returns null (missing `GlobalFree(global)`).
- **`[platform/bug]` `src/platform/apple/file_dialog.rs:82-84,87-96,146-147`** — Panel creation failure (`NSOpenPanel::openPanel`/`NSSavePanel::savePanel` returning nil) returns `None` from `present()`, which `run()` converts to `Some(vec![])` (cancelled) instead of `None` (failed to show). `:146-147` also calls `msg_send![urls, count]` without null-checking `urls` (not re-read verbatim during spot-check).
- **`[platform/bug]` `src/platform/apple/display_link.rs:84-89`** — On iOS, `setPreferredFrameRateRange:` (iOS 15+) is called unconditionally without a `respondsToSelector:` guard. Will throw `NSInvalidArgumentException` on iOS < 15.
- **`[platform/bug]` `src/platform/apple/text_field.rs:32,115-118`** — iOS `BRIDGE` is a single `thread_local!` slot bound permanently to the first window that focuses a text input (`if BRIDGE.with_borrow(Option::is_some) { return Some(()); }`). Never detaches on window destroy (retains `Arc<Window>` forever) and will not attach to a second window.
- **`[platform/bug]` `src/platform/apple/inserted.rs:44-54`** — `capture_inserted_text` swizzles `insertText:replacementRange:` on `view.class()` and stores `ORIGINAL` in a single `static OnceLock<InsertText>`. Multiple `NSView` subclasses in the same process would skip swizzling or invoke the wrong class's original IMP.
- **`[platform/bug]` `src/platform/linux/wayland.rs:47-61`** — `export()` calls `queue.blocking_dispatch(&mut handle)` in an unbounded loop on the main UI thread waiting for compositor `zxdg_exported_v2::handle`. A non-responsive compositor hangs the UI thread indefinitely.
- **`[platform/bug]` `src/platform/linux.rs:240,484-522`** — X11 clipboard connection is cached in `OnceLock<Option<&'static X11>>` (failure is never retried), permanently disabling clipboard on transient startup failure. On pure Wayland without XWayland, `text()`/`image()` return `None` and `set_text()`/`set_image()` silently no-op.
- **`[platform/bug]` `src/platform/linux.rs:174-176,300-303`** — `serve()` accepts `PropertyNotify` for `x.atoms.property` without checking `notify.window == x.window`. Also `part_size(x)` uses `saturating_sub(64)` and returns `0` if `maximum_request_bytes() <= 64`, which would stall `send_part()` in an infinite loop (though real X11 servers enforce larger minimums).
- **`[platform/bug]` `src/platform/linux/file_dialog.rs:39` & `src/platform/windows/file_dialog.rs:51`** — `std::thread::spawn` panics on OS thread-creation failure (unlike `portal.rs:49`, `xsettings.rs:30`, and `appearance.rs:95`, which use `Builder::new().spawn()` and handle `Err`).
- **`[platform/bug]` `android/java/dev/guirs/GuirsInputConnection.java:195-210` & `GuirsActivity.java:45-47,106-113`** — `sync()` commits text *before* the composing span (`start > 0`) and clears the buffer when no composing span exists, but never commits/flushes trailing text *after* the composing span (`end < text.length()`). `GuirsActivity` never unregisters `backCallback` in `onDestroy()`.
- **`[platform/bug]` `src/platform/windows/touchpad.rs:226` & `src/platform/windows/drop.rs:38`** — `CoInitializeEx` (`touchpad.rs:226`) ignores its result and never calls `CoUninitialize()`; `OleInitialize` (`drop.rs:38`) never calls `OleUninitialize()`.
- **`[platform/soundness/ffi]` `src/platform/windows/frame.rs:132,151,168` & `src/platform/windows/rescale.rs:55,63`** — Subclass procs dereference `lparam` as `*mut NCCALCSIZE_PARAMS`, `*mut MINMAXINFO`, `*const RECT`, `*mut WINDOWPOS` without null checks. `frame.rs:132` casts `w as u32` / `h as u32`, wrapping if borders are ever negative.
- **`[platform/bug]` `src/platform/android.rs:124-128,356-370`** — `wake()` holds the `WAKE` mutex while invoking the user-supplied closure; re-entering `set_wake()` from inside `wake()` will deadlock. `with_activity()` silently swallows all JNI exceptions via `result.ok()` with no logging.

#### Core (9 defects/debt + 3 missing items in §4)
- **`[core/bug]` `src/app/runner.rs:702-716`** — `resumed()` registers `platform::watch_appearance` and `platform::handle_app_events` unconditionally before `if !std::mem::replace(&mut self.started, true)` (`:729`). Repeated suspend/resume cycles (e.g., Android) re-register watchers repeatedly.
- **`[core/bug]` `src/app/view.rs:692`** — `self.animating = output.repaint || !output.drawn || lifted || gesturing;`. If `ctx.draw` persistently returns `drawn = false` (busy/unavailable surface), `animating` stays true and requests frames every `frame_interval` indefinitely.
- **`[core/bug]` `src/motion.rs:100,108,125-157`** — `Easing::at` and `CubicBezier` use `.clamp(0.0, 1.0)`, which passes `NaN` through unchanged; in `bezier_param`, `NaN` propagates through bisection and returns `NaN`.
- **`[core/bug]` `src/clipboard.rs:85,160`** — Unchecked integer arithmetic in Windows DIB helpers: `rgba_dib` computes `width * height * 4` in `u32` (overflows for large bitmaps), and `dib_rgba` computes `header + masks_after` and `palette_at + colors * entry` without `checked_add`/`checked_mul` (can wrap/panic on 32-bit targets).
- **`[core/bug]` `src/paint.rs:511-530`** — `spans()` caps selection highlight spans at fixed `const SPANS: usize = 16;`, silently dropping trailing selection highlights on lines with >16 BiDi/direction transitions.
- **`[core/bug]` `src/layout.rs:792-806`** — `share_line()` (used by wrapping rows) clamps growing items to `max_w` without redistributing freed space to sibling `Grow` items (unlike `share()` at `:617-667`), leaving an unallocated trailing gap.
- **`[core/bug]` `src/i18n.rs:108-159,173,190-192,223`** — Three issues: (a) `Translations::check()` never validates BCP-47 tags (`install()`/`choose()` silently fall back via `.parse().unwrap_or_default()`); (b) `install()` updates `CATALOG` (`:190`) before `CURRENT` (`:191`), leaving a race window where readers see the new catalog with the old index; (c) `Messages::read` (`:223`) pushes `(name, variables)` even for attribute-only messages where `message.value` is `None`.
- **`[core/perf]` `src/edit.rs:129,183-195`** — Undo `History` caps step count (`STEPS = 100`) with no byte-size limit, and `Join::Typing` appends indefinitely to `step.inserted` within 1s intervals. Repeated large pastes can retain unbounded memory.
- **`[core/api]` `src/framework/mod.rs:1-14`** *(deduplicated with Quality)* — Entire `src/framework/` directory (7 files: `app.rs`, `control.rs`, `error.rs`, `mod.rs`, `options.rs`, `ui.rs`, `waker.rs`) is untracked and dead/unwired: never declared in `src/lib.rs:120-143`, yet doc comments claim `guirs::framework::App` and `guirs::framework::ui::Button` exist.

#### UI (3 bugs + 5 a11y + 2 missing items in §4)
- **`[ui/bug]` `src/ui/accordion.rs:122-124,192,251`** — `header_id(group, index)` assumes sequential `Kind::Collapse` IDs under `group`. `AccordionItem::children` calls `ui.revealed(...)` without `ui.nested(id, ...)`, so any nested `collapsible()` or `accordion()` inside an item body increments `group`'s counter and breaks Up/Down/Home/End focus navigation.
- **`[ui/bug]` `src/ui/time_input.rs:226-233`** — `afternoon_of()` uses `c.to_ascii_uppercase()`. In non-ASCII locales (accented Latin, Cyrillic, Greek, etc.), typing lowercase characters fails to match `locale.am`/`locale.pm`.
- **`[ui/bug]` `src/ui/radio.rs:111-112,245-276`** — Radio group identity uses `std::ptr::from_ref::<V>(self.current).addr()` + `type_name::<V>()`, and `RadioGroup::children` does not scope items by its container `id`. Separate groups reusing a stack-local address of type `V` collide into one group.
- **`[ui/a11y]` `src/ui/text_input.rs:674-686`** — `clearable()` button is pushed to `ui.ctx.widgets` as `Role::Button`, but not registered in `ui.ctx.focusables` and does not call `take_focus` (unreachable via keyboard).
- **`[ui/a11y]` `src/ui/text_input.rs:687-715`** — `revealable()` password toggle button is pushed as `Role::Button` with `access.toggled`, but lacks `focusables`/`take_focus` (unreachable via keyboard).
- **`[ui/a11y]` `src/ui/combobox.rs:572-605`** — `multi_combobox` chip remove button (`chip_of`) is pushed as `Role::Button`, but lacks `focusables`/`take_focus` (unlike `badge_close` in `src/ui/feedback.rs:221`).
- **`[ui/a11y]` `src/ui/table.rs:614-623,784-788,921`** — Incomplete table semantics: non-sortable headers lack `Role::ColumnHeader`, `TableRow` cells lack `Role::Cell`, `Role::Row` lacks `position_in_set`/`size_of_set`, and `Role::Table` lacks `size_of_set`.
- **`[ui/a11y]` `src/ui/time_input.rs:277-290`** — AT `SetValue` (`access_value`) parses `u8` for `Hour`/`Minute` only; `Segment::Period` is silently ignored (`_ => continue`).

#### Quality / Build / Test / Docs (5)
- **`[quality/test]` `src/platform/windows/drop/tests.rs:88`** — Unit test accesses the live global Windows clipboard via `OleGetClipboard` without retry, serialization, or mock, failing with `OpenClipboard Failed (HRESULT(0x800401D0))` during `cargo test --workspace`.
- **`[quality/build]` `guirs/test-output.txt:13`** — Stale, untracked build-failure log left in the `guirs/` crate root recording `dlltool.exe: program not found`. Also local `rustup` default toolchain is `stable-x86_64-pc-windows-gnu` (broken without MinGW) while `stable-x86_64-pc-windows-msvc` works.
- **`[quality/coverage]` `tests/i18n.rs`** — Ran **0 tests** under default `cargo test --workspace` because `default = []` excludes `i18n`, `jpeg`, `webp`, and `word-break`. Optional-feature tests require explicit `--features i18n,jpeg,webp,word-break` (or `--all-features`) runs.
- **`[quality/docs]` `guirs/docs/` vs `D:\Github\guirs\docs\` & `guirs/knowledge/00-overview.md:21`** — Duplicate/stub VitePress directory `guirs/docs/index.md` ("Documentation generated with archeology-doc") sits alongside the real docs at workspace root `D:\Github\guirs\docs\`. `guirs/knowledge/00-overview.md:21` is stale (reports `TODO/FIXME markers: 3`; actual count is **0**), and `guirs/knowledge/findings/` is empty.
- **`[quality/metadata]` `guirs/Cargo.toml:12` & working tree** — `readme = "../README.md"` depends on the parent workspace root (fine in workspace packaging, broken if `guirs/` is viewed standalone). Working tree also has 100+ uncommitted modified files across `guirs/src/` plus untracked `guirs/src/framework/`, `guirs/examples/profile.rs`, `guirs/docs/`, `guirs/graphify-out/`, `guirs/.agents/`, and `guirs/test-output.txt`.

### 3.4 Low

#### Platform (6 defects + 1 parity in §4)
- **`[platform/bug]` `src/platform/apple/delegate.rs:70,107`** — `reopen_types.expect("no interior nul")` (panic pattern); `ffi::class_addMethod` return value ignored, so duplicate methods silently fail to register.
- **`[platform/bug]` `src/platform/windows/badge.rs:140-145,220-231`** — `with_taskbar` ignores all COM HRESULT failures silently; `CreateBitmap` return value (`mask`) is not null-checked before `CreateIconIndirect`.
- **`[platform/bug]` `src/platform/windows/file_dialog.rs:163-171`** — `filter()` does not strip embedded NULs from `f.name`/`f.extensions`, which can corrupt the double-NUL-terminated Win32 filter string.
- **`[platform/bug]` `src/platform/linux/file_dialog.rs:185,301-306`** — `zenity`/`kdialog` fallback splits stdout on `\n` (breaks filenames containing newlines) and does not pass parent window (`--attach`).
- **`[platform/bug]` `src/platform/linux/portal.rs:48-57` & `src/platform/linux/xsettings.rs:27-38`** — Background watcher threads have no reconnect or shutdown; on D-Bus/X11 disconnect, `portal.rs` calls `unavailable()` with `replace: false`, leaving stale values forever.
- **`[platform/bug]` `src/platform/linux.rs:69,78,106,154`** — Creates a brand-new `RustConnection::connect(None)` on every call to `hint_position()`, `transient_for()`, `work_areas()`, and `composited()` instead of reusing a connection.

#### Core (7 defects/API issues + 2 missing items in §4)
- **`[core/bug]` `src/app/runner.rs:565-569`** — `open_window` failures are only printed via `eprintln!` and discarded with no error callback or return value to the app.
- **`[core/panic]` `src/context/focus.rs:400`** — Only non-test `.unwrap()` in core: `self.scroll.get_mut(&id).unwrap()` in `reveal_rect` (currently guarded by `reveal_plan`, but fragile on refactor).
- **`[core/api]` `src/context.rs:1025-1057`** — When `MAX_PASSES = 4` is exhausted with `unsettled()` still true, `run_passes` sets `self.repaint = true` silently with no diagnostic even under `GUIRS_TRACE`.
- **`[core/api]` `src/action.rs:150-161`** — `Keymap::bind` panics via `debug_assert!` on invalid/duplicate keys in debug builds while silently skipping/overwriting in release.
- **`[core/api]` `src/file_dialog.rs:125`** — `FileDialog::filter` documents "extensions without the dot" but accepts leading dots without stripping or validating.
- **`[core/api]` `src/date.rs:31-38`** — `Date::today()` silently falls back to `1970-01-01` if `platform::local_date()` returns an out-of-range date.
- **`[core/api]` `src/offscreen.rs:21,37` & `src/app.rs:782`** — `Error(pub(crate) String)` is stringly-typed, discarding typed errors (`FontError`, winit `OsError`/`EventLoopError`).

#### UI (8 defects/a11y/ux + 1 missing catalog item in §4)
- **`[ui/bug]` `src/ui/list/rows.rs:157-164,296-304`** — When keyed rows are inserted/removed above `top`, `Heights::shift(by)` prepends `-1.0` or drains from `0..by`, shifting cached measured heights for unrelated rows above `top`.
- **`[ui/bug]` `src/ui/popup.rs:501-505`** — Redundant `ctx.dialogs.get_mut(&id).unwrap()` after an earlier `get_mut` and early return.
- **`[ui/a11y]` `src/ui/combobox.rs:556-558`** — `Role::ComboBox` (via `text_input.rs:721-722`) exposes `expanded`/`owner`, but not the highlighted option (`active_descendant`) during arrow-key navigation.
- **`[ui/a11y]` `src/ui/feedback.rs:400-409`** — `Spinner` sets `Role::ProgressIndicator` without a default localized label (e.g., `"Loading"`).
- **`[ui/a11y]` `src/ui/toast.rs:572-582`** — `Danger` toasts use `Role::Status` with `Live::Assertive` instead of `Role::Alert`.
- **`[ui/missing]` `src/ui/tree.rs:107-112,448-454`** — `Tree::children` returns `()` (cannot attach container-level `context_menu`), and `TreeItem` has no per-item `.disabled(...)`.
- **`[ui/missing]` `src/ui/tabs.rs:16-22,340-356`** — `Tabs` lacks vertical orientation and ARIA `Tab`→`TabPanel` controls linkage; `closable` button is mouse-only/undescribed (Delete key is documented).
- **`[ui/ux]` `src/ui/text_input/editor.rs:479-488,522-524`** — `max_length` counts Unicode scalar values (`chars().count()`), not grapheme clusters.

#### Quality (5)
- **`[quality/metadata]` `guirs/Cargo.toml:40`** — Deprecated no-op feature `png = []` remains declared with zero `cfg(feature = "png")` usages in `src/`.
- **`[quality/coverage]` `guirs/tests/integration/`** — 32 of `src/ui/*.rs` modules lack a dedicated same-named integration test file (`button`, `checkbox`, `chrome`, `collapsible`, `container`, `drag`, `feedback`, `icon`, `image`, `list`, `menu`, `painter`, `popup`, `popup_button`, `radio`, `reorderable`, `scroll`, `segmented`, `sidebar`, `slider`, `switch`, `table`, `tabs`, `text`, `text_input`, `text_menu`, `time_input`, `toast`, `toggle_group`, `touch_select`, `widget`, `canvas`), though several are covered indirectly. No `benches/` target inside `guirs/` (benchmarks live in sibling `guirs-bench/` and `examples/profile.rs`).
- **`[quality/test]` `src/platform/linux/file_dialog/tests.rs:139` & `src/platform/linux/portal/tests.rs:8`** — 2 Linux D-Bus/portal tests are `#[ignore]` (require live session bus and portal; run via `scripts/portal-test.sh`).
- **`[quality/todo]` repo scan** — 0 real `TODO`/`FIXME`/`HACK`/`XXX`/`todo!`/`unimplemented!` markers (see §5).
- **`[quality/docs]` `guirs/knowledge/memory/*.md`** — Stable memory files (`facts.md`, `conventions.md`, `decisions.md`, `open-questions.md`) are empty templates; root workspace docs (`README.md`, `README.zh-CN.md`, `CHANGELOG.md`, 16 EN + 15 zh-CN guides, 12 examples) are well-maintained.

---

## 4. What's Lacking

### 4.1 Core & Accessibility Gaps
- **`[high]` `src/access.rs:176-215,446-475`** — `accessibility()` always builds a full `TreeUpdate` (no incremental diffs); no `TextRun`/character bounds/`text_selection` exposed for text inputs (limits screen reader word/line navigation); `actions()` lacks `Expand`/`Collapse`, `SetTextSelection`, `ScrollIntoView`, `ShowContextMenu`, and `Action::SetValue` on `Role::Slider`.
- **`[medium]` `src/app/view.rs:1194-1207,1291,1508-1539` & `src/input.rs:5-76,595-685`** — Key release events (`ElementState::Released`) are dropped (no held-key state for non-modifier keys); `Input` exposes `shift` and `command` only (not independent `ctrl`/`alt`); `Key`/`named_key` lacks `F13`–`F24`, `CapsLock`, `NumLock`, `ScrollLock`, `PrintScreen`, `Pause`, `ContextMenu`, and media keys; `MouseButton::Other` ignored.
- **`[medium]` `src/layout.rs:368,725-750,1168-1174`** — No RTL layout mirroring (`RowReverse`/`ColumnReverse`, logical start/end); no CSS Grid explicit track sizing (`fr`/`px`/`auto`), `row_span`, or template areas; no `position: sticky`, CSS transforms (`rotate`/`scale`/`translate`), or `z-index` ordering; baseline alignment disabled on wrapping rows (`:368`).
- **`[medium]` `src/locale.rs:4`** — Only 5 built-in locales (`en`, `zh_cn`, `zh_tw`, `ja`, `ko`). No RTL locales (Arabic/Hebrew) or major European locales built in.
- **`[low]` `src/window.rs:161-260`** — Missing dynamic window setters matching `Options`: `set_window_min_size`, `set_window_max_size`, `set_window_resizable`, `set_window_decorations`, `set_window_icon`.
- **`[low]` `src/app/view.rs:1390-1406`** — AltGr/Ctrl+Alt character input is potentially blocked by `!(modifiers.control_key() || modifiers.super_key())` if the platform layer leaves `control_key()` set.

### 4.2 UI Widget, State & A11y Gaps
- **`[medium]` `src/ui/select.rs:19-25,117-123`** — `Select` lacks `placeholder(...)` (renders `""` when unmatched) and typeahead keyboard jump.
- **`[medium]` `src/ui/table.rs:275-288,378`** — `Table` lacks `row_key` (stable row identity unlike `List::row_key`), empty-state slot, per-row disabled state, and `.w(...)` width builder.
- **`[low]` `src/ui/`** — Notable standard widgets absent: `Skeleton` loading placeholder, `Rating`, standalone `TagInput`/`Chips`, `CommandPalette`, `FileUpload`/dropzone, and inline-editable `DataGrid`.
- Also see UI accessibility gaps listed in §3.3/§3.4 (`clearable`, `revealable`, `chip_of`, `table` roles, `time_input` period `SetValue`, `combobox` `active_descendant`, `Spinner` default label, `Danger` toast `Role::Alert`).

### 4.3 Platform Parity Gaps & Matrix
- **`[high]` `src/platform.rs:148-164,816-820,876-879`** — Drag-and-drop **out** (`drag_out`) and rich in-app **drop target** (`DropTarget`) exist only on Windows and macOS; missing on Linux (X11/Wayland), Android, iOS, and Web.
- **`[high]` `src/platform.rs:107-131` & `src/platform/linux.rs:484-511`** — Clipboard **image** read/write unimplemented on Android and Web; Linux has no native Wayland clipboard (XWayland only); Web `clipboard_text()` (`src/platform/web.rs:46-52`) only reads text copied within the same session.
- **`[high]` `src/platform.rs:174-185`** — Native **file dialogs** return `None` immediately on iOS, Android, and Web.
- **`[medium]`** No platform implements system **tray icons**, **native app/context menus**, **OS notifications**, or **high-contrast / reduced-motion** preference detection.
- **`[medium]` `src/platform.rs:271-276,309-324,395-443,448-455,580-585,708-740`** — Desktop API asymmetry across `watch_screens`, `set_badge`, `handle_app_events` (macOS only), `title_bar_insets` (macOS only), `set_maximize_button`/`keep_sizing_frame` (Windows only), `desktop_text` (Windows/Linux only), `watch_appearance` (Windows/Linux portal only), and `FrameClock` (missing on Linux/Web).
- **`[low]` `src/platform.rs:542-547,566`** — `can_hide()` is false on Wayland, Android, iOS, and Web; `show_window_menu` is Windows only.

| Feature | Windows | macOS | Linux (X11) | Linux (Wayland) | Android | iOS | Web |
|---|---|---|---|---|---|---|---|
| Clipboard text | Yes | Yes | Yes | XWayland only | Yes (`GuirsActivity`/JNI) | Yes | Local copy only (write-only sys) |
| Clipboard image | Yes (PNG/DIBv5) | Yes (PNG/TIFF) | Yes (PNG/INCR) | XWayland only | No | Yes | No |
| File dialogs | Legacy Win32 | `NSOpen`/`SavePanel` | Portal / zenity / kdialog | Portal (xdg-foreign) | No | No | No |
| Drag out & rich drop target | Yes (OLE) | Yes (AppKit) | No | No | No | No | No |
| Frame clock (vsync) | Yes (`DwmFlush`) | Yes (`CADisplayLink`) | No | No | Yes (`AChoreographer`) | Yes (`CADisplayLink`) | No |
| Dark mode read / watch | Yes / Yes | winit / winit | Portal / Yes | Portal / Yes | JNI / No | winit / winit | winit / winit |
| Text scale | Yes (`TextScaleFactor`) | 1.0 | 1.0 | Portal (`text-scaling-factor`) | Yes (`fontScale`) | Yes (`preferredContentSizeCategory`) | 1.0 |
| Desktop text/font settings | Yes (ClearType) | No | XSETTINGS/Xft | Portal (GNOME) | No | No | No |
| Screens & work areas / watch | Yes / Yes | Yes / Yes | Yes / Yes | No / No | No / No | No / No | No / No |
| App badge / attention | Yes / Yes | Yes / Yes | No / Yes | No / Yes | No / No | No / No | No / No |
| IME custom bridge | Caret fix (`imm32`) | `insertText:` swizzle | winit | winit | `GuirsInputView` | `UITextField` | winit |
| Tray / menus / notifications | No | No | No | No | No | No | No |
| High-contrast / reduced-motion | No | No | No | No | No | No | No |

### 4.4 Testing, CI & Docs Gaps
- No `.github/workflows/` CI pipeline for cross-platform checks, clippy, feature-matrix tests (`--all-features`), or packaging verification.
- Optional-feature tests (`tests/i18n.rs`, `jpeg`, `webp`, `word-break`) are skipped by default `cargo test --workspace`.
- 2 Linux D-Bus/portal tests are `#[ignore]` (`src/platform/linux/file_dialog/tests.rs:139`, `src/platform/linux/portal/tests.rs:8`).
- 32 `src/ui/*.rs` modules lack a same-named integration test file in `tests/integration/`.
- `guirs/knowledge/` vault templates (`memory/*.md`, `findings/`) are unpopulated, and `guirs/docs/` is a duplicate stub.

---

## 5. Technical Debt & TODO/FIXME/Stub Inventory

- **`TODO`/`FIXME`/`HACK`/`XXX`/`todo!`/`unimplemented!` scan** (case-sensitive across `*.rs`, `*.toml`, `*.java`, excluding `.vendor/`, `target/`, `.git/`, `graphify-out/`): **0 matches**.
  - Only case-insensitive false positive: example filename `"todo.txt"` at `src/ui/tabs.rs:66`.
  - Note: `knowledge/00-overview.md:21` incorrectly reports `TODO/FIXME markers: 3`.
- **Non-test `.unwrap()`/`.expect()`/`panic!`/`unreachable!` inventory:**
  - `src/ui/`: 5 `.unwrap()`/`.expect()` (`menu.rs:166`, `number.rs:376`, `popup.rs:503`, `widget.rs:301`, `widget.rs:606`), all currently invariant-preserving (`popup.rs:503` is redundant).
  - Core (`src/*.rs` and subdirs): 1 `.unwrap()` (`src/context/focus.rs:400`).
  - Platform: `src/platform/apple/delegate.rs:70` (`reopen_types.expect("no interior nul")`).
  - Zero `panic!`/`unreachable!`/`todo!`/`unimplemented!` in non-test core or UI code.
- **Dead / stubbed / stale artifacts:**
  - `src/framework/` (7 untracked files): unwired dead code not declared in `src/lib.rs:120-143`, with misleading doc references.
  - `guirs/LICENSE` & `guirs/NOTICE`: 10-byte stub files (`../LICENSE`, `../NOTICE`).
  - `guirs/Cargo.toml:40`: deprecated no-op feature `png = []`.
  - `guirs/test-output.txt`: stale untracked build failure log.
  - `guirs/docs/`: duplicate stub VitePress directory alongside workspace root `D:\Github\guirs\docs\`.
  - Dirty working tree: 100+ uncommitted modified files across `guirs/src/`.

---

## 6. Prioritized Remediation Roadmap

### P0 — Critical (Fix Immediately)
1. Change `frame_time_nanos: c_long` to `i64` in `src/platform/android/frame_clock.rs:19,83`.

### P1 — High (Next Sprint / Before Release)
1. Guard `pages <= 1` before `pages - 1` in `src/ui/pagination.rs:64`.
2. Guard `distance == 0.0` in `Inertia::notch` (`src/inertia.rs:146-148`) and guard `NaN` in `src/motion.rs`.
3. Pass `Runner`'s moved `fonts` into `start_drag_out` instead of `&self.options.fonts` (`src/app/view.rs:517`, `src/app/runner.rs:119`).
4. Fix `src/platform/windows/appearance.rs:150-156` so one missing registry key does not kill all watchers.
5. Migrate Windows file/folder dialogs (`src/platform/windows/file_dialog.rs`) from legacy `SHBrowseForFolderW`/`GetOpenFileNameW` to `IFileOpenDialog`/`IFileSaveDialog` (removes `MAX_PATH` and 32 Ki-unit caps).
6. Replace `guirs/LICENSE` and `guirs/NOTICE` 10-byte stubs with real copies (or configure packaging properly for Windows/crates.io).
7. Add GitHub Actions CI workflows (`.github/workflows/`) covering check, clippy, `cargo test --workspace`, `--all-features`, and cross-compile targets (`armv7-linux-androideabi`, macOS, Linux, wasm32).

### P2 — Medium (Hardening, Accessibility & Parity)
1. Fix lifecycle/FFI bugs: `windows/drag.rs` bounds check (`:217-221`) + `GlobalFree` on null `GlobalLock` (`:93-97`); `windows/touchpad.rs`/`drop.rs` COM uninit; `windows/frame.rs`/`rescale.rs` null `lparam` checks; `apple/display_link.rs` `respondsToSelector:`; `apple/text_field.rs` detach/multi-window `BRIDGE`; `apple/inserted.rs` per-class original IMP map; `apple/file_dialog.rs` nil panel/urls handling; `linux/wayland.rs` bounded export wait; `linux.rs` retryable X11 clipboard + `notify.window` check; `android.rs` release `WAKE` lock before invoking closure + log JNI exceptions; `GuirsInputConnection.java` flush trailing text + unregister `backCallback`.
2. Fix core bugs: `runner.rs:702-716` guard watcher registration with `started`; `view.rs:692` cap/break `!output.drawn` repaint loop; `clipboard.rs:85,160` checked arithmetic; `paint.rs:511-530` remove fixed `SPANS = 16` cap; `layout.rs:792-806` redistribute clamped `Grow` space in `share_line`; `i18n.rs` BCP-47 validation + atomic `CATALOG`/`CURRENT` swap + attr-only handling; `edit.rs` undo byte-size limit.
3. Fix UI bugs & a11y: `accordion.rs` `ui.nested(id, ...)`; `time_input.rs` Unicode uppercase + `Period` `SetValue`; `radio.rs` container-scoped group identity; make `text_input` `clearable`/`revealable` and `combobox` `chip_of` keyboard-focusable; complete `table.rs` ARIA roles/set positions; add `Select` placeholder/typeahead and `Table` `row_key`/empty-state/disabled/`.w(...)`.
4. Advance `src/access.rs`: incremental `TreeUpdate` diffs, `TextRun`/char bounds/`text_selection`, `Slider` `Action::SetValue`, and missing actions (`Expand`/`Collapse`, `SetTextSelection`, `ScrollIntoView`, `ShowContextMenu`).
5. Stabilize tests & repo hygiene: mock/retry Windows clipboard test (`windows/drop/tests.rs:88`); remove stale `guirs/test-output.txt` and duplicate `guirs/docs/`; update `knowledge/00-overview.md:21`; decide whether to wire up or delete `src/framework/`.
6. Plan parity work for Linux/Wayland/Android/iOS/Web: native Wayland clipboard, drag-and-drop, mobile/web file dialogs, tray/menus/notifications, high-contrast/reduced-motion detection.

### P3 — Low (Polish & Ergonomics)
1. Clean up minor defects: `delegate.rs` `class_addMethod` return check; `badge.rs` HRESULT/null checks; `windows/file_dialog.rs` NUL stripping; `linux/file_dialog.rs` NUL-delimited stdout & `--attach`; `linux.rs` X11 connection reuse; `list/rows.rs` keyed height shift; `popup.rs:503` redundant unwrap; `focus.rs:400` remove unwrap; `context.rs` `GUIRS_TRACE` warning on `MAX_PASSES` exhaustion; `action.rs` `Keymap::bind` non-panicking return; `file_dialog.rs` strip leading dot; `date.rs` error handling; typed `Error` enum.
2. UI & core polish: `combobox` `active_descendant`; `Spinner` default localized label; `Danger` toast `Role::Alert`; `Tree` container return/per-item disabled; `Tabs` vertical/ARIA linkage; grapheme-aware `max_length`; expanded `Key` enum and held-key release events; RTL layout & built-in locales; dynamic window setters; missing widgets (`Skeleton`, `Rating`, `CommandPalette`, etc.).
3. Repo cleanup: remove deprecated `png = []` feature (`Cargo.toml:40`); add dedicated integration tests for uncovered `src/ui/*` modules; populate `knowledge/memory/*.md`.

---

## 7. Appendix

### 7.1 Rejected, Downgraded & Deduplicated Findings (Verification Pass)
- **Downgraded (`high` → `medium`):** `src/platform/windows/drag.rs:217-221` (`show_image` missing `image.pixels.len() == width * height` check). `DragImage` is `pub(crate)` and constructed only internally in `src/drag_out.rs`, making this a latent defense-in-depth issue rather than directly user-triggerable UB.
- **Deduplicated:** Dead/unwired `src/framework/` directory appeared in both the Core and Quality audits; merged into a single `medium` finding under Core (`src/framework/mod.rs:1-14`, noting it is untracked and omitted from `src/lib.rs:120-143`).
- **Verification caveats:**
  - `src/platform/linux.rs:174-176`: `saturating_sub(64)` returns `0` if `maximum_request_bytes() <= 64`, though real X11 servers enforce larger minimums.
  - `src/platform/apple/file_dialog.rs:146-147`: null check on `urls` was not re-read verbatim during spot-check (`:82-96` was directly confirmed).
- **False positives / dropped:** None.

### 7.2 Scope & Limitations
- All non-Windows backends (macOS, iOS, Linux X11/Wayland, Android, Web) were audited **statically only**; they were not compiled or executed on this Windows host.
- Default `cargo test --workspace` could not run on the machine's default `windows-gnu` toolchain (missing MinGW `dlltool.exe`); test results come from `stable-x86_64-pc-windows-msvc`.
- Because `guirs/` contains 100+ uncommitted modified files, line numbers reflect the working tree state as of 2026-12-24.
