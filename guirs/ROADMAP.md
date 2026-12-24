# guirs Further Development Roadmap

**Baseline:** 42 active verified fixes & features logged in [AUDIT_FIXES.md](./AUDIT_FIXES.md) (`cargo clippy -p guirs --all-targets`: 0 warnings, `guirs --lib`: 186/186 passing, `integration`: 532/532 passing).  
**Source audit:** [AUDIT.md](./AUDIT.md)  
**Date:** 2026-12-24

---

## Phase 1 — Repo Hygiene & Release Readiness (Quick Wins)

1. **Resolve `LICENSE` & `NOTICE` stubs** — replace 10-byte `../LICENSE` / `../NOTICE` placeholder files in `guirs/` with real license/notice text before any crates.io publish.
2. **Add CI (`.github/workflows/`)** — check, clippy (`-D warnings`), `cargo test --workspace`, `--all-features` (`i18n`, `jpeg`, `webp`, `word-break`), and cross-compile checks (`armv7-linux-androideabi`, macOS, Linux, `wasm32`).
3. **Clean up untracked/dead artifacts**:
   - Decide whether to wire up or delete `src/framework/` (7 untracked files).
   - Remove stale `guirs/test-output.txt` and duplicate stub `guirs/docs/`.
   - Remove deprecated no-op feature `png = []` from `Cargo.toml:40`.
   - Clean up/commit the dirty working tree in atomic commits (revert any fix via `.bak` backups listed in `AUDIT_FIXES.md`).

---

## Phase 2 — Accessibility & Core Completeness

1. **`src/access.rs` upgrades**:
   - Incremental `TreeUpdate` diffs instead of full-tree rebuilds every frame.
   - `TextRun`, character bounds, and `text_selection` for text inputs (word/line navigation in screen readers).
   - Missing actions: `Expand`/`Collapse`, `SetTextSelection`, `ScrollIntoView`, `ShowContextMenu`.
2. **`src/ui/table.rs`**:
   - Stable `row_key` identity (matching `List::row_key`).
   - Per-row disabled state.
   - Complete ARIA roles (`ColumnHeader`, `Cell`, `position_in_set`/`size_of_set`).
3. **`src/ui/tree.rs`**:
   - Return `Response` from `Tree::children` (or add a companion method) so callers can attach container-level `context_menu`.
4. **`src/ui/radio.rs`**:
   - Scope radio group identity by container `id` instead of stack-local address + `type_name`.
5. **`src/window.rs`**:
   - Add dynamic setters matching `Options`: `set_window_min_size`, `set_window_max_size`, `set_window_resizable`, `set_window_decorations`, `set_window_icon`.

---

## Phase 3 — Styling & Tailwind Utility Parity (Renderer / Layout)

1. **Text decoration (`guirs-render` + `src/paint.rs` + `src/ui/text.rs`)**:
   - `underline`, `line_through`, `overline`, `no_underline`, `decoration_color`, `decoration_thickness`, `underline_offset`.
2. **Text transform & whitespace**:
   - `uppercase`, `lowercase`, `capitalize`, `normal_case`.
   - `whitespace_nowrap`, `whitespace_pre`, `break_words`, `break_all`.
3. **Layout & stacking (`src/layout.rs` + `src/paint.rs`)**:
   - `z` (`z-index`), `sticky`, `hidden`, `invisible`, `flex_row_reverse`, `flex_col_reverse`, `divide_x`/`divide_y`, logical RTL spacing (`ps`/`pe`, `ms`/`me`, `start`/`end`).
   - Explicit CSS Grid track sizing (`fr`/`px`/`auto`), `row_span`, `place_*`.
4. **Effects & transforms (`guirs-render`)**:
   - `rotate`, `scale`, `translate_x`/`translate_y`, `blur`, `backdrop_blur`, `shadow_inner`.
   - Image `object_cover`, `object_contain`, `object_fill`.
5. **Interactivity utilities on `Style`/`Container`**:
   - `cursor_*`, `pointer_events_none`/`auto`, `select_none`/`select_text`/`select_all`.

---

## Phase 4 — Platform Backends & Parity

1. **Windows**:
   - Migrate `src/platform/windows/file_dialog.rs` from legacy `SHBrowseForFolderW`/`GetOpenFileNameW` to `IFileOpenDialog`/`IFileSaveDialog` (removes `MAX_PATH` and 32 Ki-unit limits).
   - Balance `CoInitializeEx`/`CoUninitialize` (`touchpad.rs`) and `OleInitialize`/`OleUninitialize` (`drop.rs`).
2. **Linux / Wayland**:
   - Native Wayland clipboard (`zwlr_data_control` / `wl_data_device`) instead of XWayland-only.
   - Bounded wait for `zxdg_exported_v2::handle` in `wayland.rs:47-61`.
   - Retryable X11 clipboard connection + single shared `RustConnection` (`linux.rs`).
   - NUL-delimited stdout & `--attach` for `zenity`/`kdialog` fallback.
   - Drag-and-drop out / drop target on X11 & Wayland.
3. **Apple (macOS / iOS)**:
   - Make iOS `text_field.rs` `BRIDGE` multi-window safe and detach on destroy.
   - Per-class original IMP map in `inserted.rs`.
   - Check `class_addMethod` return value in `delegate.rs`.
   - Compile & test all macOS/iOS fixes on real Apple CI runners.
4. **Android**:
   - Flush trailing text after composing span in `GuirsInputConnection.java:195-210`; unregister `backCallback` in `GuirsActivity.onDestroy()`.
   - Log JNI exceptions in `with_activity()` instead of silent `.ok()`.
   - Clipboard image read/write, file dialogs, and drag-and-drop.
5. **Web / Cross-platform**:
   - Async clipboard image/text support, web file picker (`<input type="file">`), drag-and-drop.
   - System tray icons, native app/context menus, OS notifications, high-contrast & reduced-motion preference detection.

---

## Phase 5 — Testing, Localization & Docs

1. **Run feature-gated tests in CI**: `tests/i18n.rs`, `jpeg`, `webp`, `word-break` (`--all-features`).
2. **Expand localization (`src/locale.rs`)**: add RTL locales (Arabic/Hebrew) and major European locales; validate BCP-47 tags in `Translations::check()`.
3. **Refresh `knowledge/`**: update `00-overview.md` via `adoc scan`, populate `knowledge/memory/*.md` with verified conventions and decisions, and add missing same-named integration tests for UI modules.
4. **Typed error enum**: replace stringly-typed `Error(pub(crate) String)` with structured variants (`Font`, `Window`, `EventLoop`, `Io`).

---

## Notes on Reversibility

- All 42 fixes/features applied so far have exact pre-edit `.bak` backups documented in [AUDIT_FIXES.md](./AUDIT_FIXES.md).
- To continue safely in future sessions: keep backing up touched files (or commit atomically per phase on a clean branch) and run `cargo clippy -p guirs --all-targets` + `cargo +stable-x86_64-pc-windows-msvc test -p guirs --lib --test integration` after each phase.
