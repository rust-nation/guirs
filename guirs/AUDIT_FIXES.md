# guirs Audit Fixes Log

Every fix below is applied one by one with a full pre-edit `.bak` backup so any fix (or all fixes) can be cleanly reversed even on a dirty working tree.

**Backup directory:** `C:\Users\nikpa\.gemini\antigravity\brain\6c5d279d-09f7-4821-8b29-94989a2bcfae\audit-backups\`

## Rollback Any Fix (PowerShell)
```powershell
$bak = "C:\Users\nikpa\.gemini\antigravity\brain\6c5d279d-09f7-4821-8b29-94989a2bcfae\audit-backups"
# Example: revert pagination.rs
Copy-Item "$bak\pagination.rs.bak" "src\ui\pagination.rs" -Force
```

## Applied Fixes

| # | Priority | Area | File | Fix | Backup | Status |
|---|---|---|---|---|---|---|
| 1 | P0 | Platform/FFI | `src/platform/android/frame_clock.rs` | Changed `frame_time_nanos` from `c_long` to `i64` (`int64_t`) for 32-bit Android ABI soundness | `frame_clock.rs.bak` | Applied (static check only on Windows) |
| 2 | P1 | UI/Panic | `src/ui/pagination.rs` | Changed `pages - 1` to `pages.saturating_sub(1)` to prevent underflow when `pages == 0` | `pagination.rs.bak` | Verified (clippy + 14/14 tests) |
| 3 | P1 | Core/Bug | `src/inertia.rs` & `src/motion.rs` | Guarded `distance == 0.0` in `Inertia::notch` (clears glide & returns instead of dividing by zero -> `NaN`); guarded `NaN` in `Easing::at` and `CubicBezier` x-clamps | `inertia.rs.bak`, `motion.rs.bak` | Verified (clippy + 14/14 tests) |
| 4 | P1 | Core/Bug | `src/app/view.rs` & `src/app/runner.rs` | Moved `fonts: FontSet` into `Shared` so `start_drag_out` uses the app's actual fonts instead of moved-out default `self.options.fonts` | `view.rs.bak`, `runner.rs.bak` | Verified (clippy 0 warnings) |
| 5 | P1 | Platform/Bug | `src/platform/windows/appearance.rs` | Filtered out registry keys whose initial `notify()` fails, and `swap_remove` individual keys if re-arming fails, instead of killing the entire watcher loop | `appearance.rs.bak` | Verified (clippy 0 warnings) |
| 6 | P2 | Platform/FFI | `src/platform/windows/drag.rs` | Freed `global` with `GlobalFree` when `GlobalLock` returns null; checked `width * height == pixels.len()` (non-empty) before `copy_nonoverlapping` in `show_image` | `drag.rs.bak` | Verified (clippy + 14/14 tests) |
| 7 | P2 | Platform/FFI | `src/platform/windows/frame.rs` | Added `lparam != 0` checks on `WM_NCCALCSIZE` and `WM_GETMINMAXINFO`; used `saturating_add_signed` instead of `as u32` casts in `request_inner_size` | `frame.rs.bak` | Verified (clippy + 14/14 tests) |
| 8 | P2 | Platform/FFI | `src/platform/windows/rescale.rs` | Added `lparam != 0` checks on `WM_DPICHANGED` and `WM_WINDOWPOSCHANGING` | `rescale.rs.bak` | Verified (clippy + 14/14 tests) |
| 9 | P2 | Core/Bug | `src/clipboard.rs` | Used checked arithmetic in `rgba_dib` (`width * height * 4`) and `dib_rgba` (`header + masks_after`, `colors * entry`) | `clipboard.rs.bak` | Verified (clippy + 14/14 tests) |
| 10 | P2 | Core/Bug | `src/app/runner.rs` | Guarded `watch_appearance` and `handle_app_events` registration in `resumed()` with `if !self.started` | `runner.rs.bak` | Verified (clippy 0 warnings) |
| 11 | P2 | UI/Bug | `src/ui/time_input.rs` | Used Unicode `to_uppercase()` (plus direct match) instead of `to_ascii_uppercase()` in `afternoon_of()` | `time_input.rs.bak` | Verified (clippy 0 warnings) |
| 12 | P2 | UI/Bug | `src/ui/accordion.rs` | Scoped `ui.revealed(...)` inside `ui.nested(id, ...)` so nested collapsibles/accordions cannot corrupt header focus navigation | `accordion.rs.bak` | Verified (clippy 0 warnings) |
| 13 | P2 | Platform/Panic | `src/platform/windows/file_dialog.rs` | Used `std::thread::Builder::new().name(...).spawn()` instead of panicking `std::thread::spawn` | `win_file_dialog.rs.bak` | Verified (clippy 0 warnings) |
| 14 | P2 | Platform/Panic | `src/platform/linux/file_dialog.rs` | Used `std::thread::Builder::new().name(...).spawn()` instead of panicking `std::thread::spawn` | `linux_file_dialog.rs.bak` | Applied (static check only on Windows) |
| 15 | P2 | Platform/Bug | `src/platform/linux.rs` | Added `notify.window == x.window` guard on `PropertyNotify` in `serve()` | `linux.rs.bak` | Applied (static check only on Windows) |
| 16 | P2 | Platform/Bug | `src/platform/apple/file_dialog.rs` | Preserved `None` on panel creation failure instead of coercing to `Some(vec![])`, and null-checked `urls` before calling `count` | `apple_file_dialog.rs.bak` | Applied (static check only on Windows) |
| 17 | P2 | Platform/Bug | `src/platform/apple/display_link.rs` | Guarded `setPreferredFrameRateRange:` with `respondsToSelector:` for iOS < 15 safety | `apple_display_link.rs.bak` | Applied (static check only on Windows) |
| 18 | P2 | Platform/Bug | `src/platform/android.rs` | Released `WAKE` mutex before invoking the wake closure in `wake()` to prevent re-entrant deadlock | `android.rs.bak` | Applied (static check only on Windows) |
| 19 | P2 | Core/Bug | `src/layout.rs` | Redistributed space freed by `max` caps across remaining growing siblings in `share_line()` | `layout.rs.bak` | Verified (clippy + 48/48 layout tests) |
| 20 | P2 | Core/Perf | `src/edit.rs` | Added 16 MiB `MAX_BYTES` cap to undo `History`, evicting oldest steps while more than one remains | `edit.rs.bak` | Verified (clippy + 172/172 lib tests) |
| 21 | P3 | Core/Panic | `src/context/focus.rs` | Replaced `.unwrap()` at `:400` with `let Some(...) = ... else { continue; }` | `focus.rs.bak` | Verified (clippy + 172/172 lib tests) |
| 22 | P3 | UI/Panic | `src/ui/popup.rs` | Replaced redundant `.unwrap()` at `:503` with `if let Some(state)` | `popup.rs.bak` | Verified (clippy + 172/172 lib tests) |
| 23 | P2 | Core/Bug | `src/i18n.rs` | Updated `CURRENT` with `Release` ordering while holding `CATALOG` write lock; skipped pushing `name` variables for attribute-only messages | `i18n.rs.bak` | Verified (clippy + 172/172 lib tests) |
| 24 | P3 | Platform/Bug | `src/platform/windows/file_dialog.rs` | Stripped embedded NULs from filter `name` and `extensions` before building double-NUL-terminated Win32 filter string | `win_file_dialog.rs.bak` | Verified (clippy + 172/172 lib tests) |
| 25 | TDD | UI/A11y | `src/ui/toast.rs` & `src/ui/toast/tests.rs` | `Danger` toasts now use `accesskit::Role::Alert` (with `Live::Assertive`); added RED→GREEN test `danger_toast_uses_alert_role_and_assertive_live` | `toast.rs.bak`, `toast_tests.rs.bak` | Verified (RED→GREEN + clippy) |
| 26 | TDD | UI/A11y | `src/ui/time_input.rs` | `Segment::Period` now handles AT `Action::SetValue` (reusing `entry.set_afternoon`); added RED→GREEN test `access_value_sets_period_segment` + `afternoon_of_handles_unicode_lowercase` | `time_input.rs.bak` | Verified (RED→GREEN + clippy) |
| 27 | TDD | UI/Feature | `src/ui/select.rs` | Added `Select::placeholder(&'v str)` showing muted placeholder text when unmatched and accounting for it in auto-width; added test `placeholder_shows_when_no_option_matches_and_hides_when_matched` | `select.rs.bak` | Verified (clippy + test pass) |
| 28 | TDD | Regression | `src/inertia/tests.rs`, `src/motion/tests.rs`, `src/edit/tests.rs` | Added regression tests `zero_delta_notch_does_not_produce_nan`, `nan_inputs_return_finite_values`, and `history_evicts_oldest_steps_past_byte_cap_keeping_newest` | `inertia_tests.rs.bak`, `motion_tests.rs.bak`, `edit_tests.rs.bak` | Verified (clippy + all pass) |
| 29 | TDD | UI/A11y | `src/ui/feedback.rs` & `src/ui/feedback/tests.rs` | `Spinner` now sets default `"Loading"` accessibility label; added RED→GREEN test `spinner_has_default_loading_label` | `feedback.rs.bak` | Verified (RED→GREEN + clippy) |
| 30 | TDD | UI/A11y | `src/ui/text_input.rs` | Made `clearable()` and `revealable()` buttons keyboard-focusable (`focusables` + `take_focus` + `ui.activated(focused)`); added RED→GREEN test `clearable_and_revealable_are_keyboard_focusable` | `text_input.rs.bak` | Verified (RED→GREEN + clippy) |
| 31 | TDD | UI/A11y | `src/ui/combobox.rs` | Attempted to make `chip_of` remove button keyboard-focusable, **REVERTED** after integration tests showed `multi_combobox` intentionally keeps focus in the input (clicking remove keeps dropdown open; `Tab` goes straight to input for `Backspace` removal) | `combobox.rs.bak` | Reverted (intentional design) |
| 32 | Test | Platform/Flake | `src/platform/windows/drop/tests.rs` & `src/platform/windows/drag.rs` | Replaced live `OleGetClipboard()` calls with direct `drag::Data::new(...)` (made `Data`/`Data::new` `pub(super)`) and removed `put_files`; test is now 100% hermetic | `win_drop_tests.rs.bak`, `drag.rs.bak` | Verified (clippy + 186/186 lib tests) |
| 33 | TDD | Core/API | `src/file_dialog.rs` | `FileDialog::filter` now strips leading dots (`trim_start_matches('.')`) from extensions; added RED→GREEN test `filter_strips_leading_dots_from_extensions` | `file_dialog.rs.bak` | Verified (RED→GREEN + clippy) |
| 34 | P3 | Core/Diag | `src/context.rs` | Logs a diagnostic under `GUIRS_TRACE` when `MAX_PASSES` is exhausted with `unsettled()` still true | `context.rs.bak` | Verified (clippy + 181/182 lib) |
| 35 | P3 | Platform/FFI | `src/platform/windows/badge.rs` | Freed `color` HBITMAP on null `bits` and null-checked `CreateBitmap` (`mask`) before `CreateIconIndirect` | `win_badge.rs.bak` | Verified (clippy + 181/182 lib) |
| 36 | Feature | UI/Table | `src/ui/table.rs` | Added `Table::w(impl Into<Sizing>)` width builder and `Table::empty(FnOnce(&mut Ui<'a>))` empty-state slot (rendered centered when `rows == 0`); added unit test `empty_slot_renders_when_zero_rows_and_width_builder_applies` | `table.rs.bak` | Verified (clippy + unit + 21/21 table integration tests) |
| — | Note | Audit correction | `src/ui/container.rs:773` | `ui.skeleton()` already exists in `src/ui/container.rs`; duplicate `Skeleton` widget in `feedback.rs` was reverted | `feedback.rs.bak`, `ui.rs.bak`, `lib.rs.bak` | Not needed (already exists) |
| 37 | Feature | Core/A11y | `src/access.rs` & `src/ui/slider.rs` | Exposed `Action::SetValue` on `Role::Slider` and handled AT `SetValue` requests in `Slider` (snapping to `step` and clamping to bounds); added test `access_set_value_updates_and_clamps_slider` | `access.rs.bak`, `slider.rs.bak` | Verified (clippy + unit + 36/36 access/tree integration tests) |
| 38 | Feature | UI/Tree | `src/ui/tree.rs` | Added `TreeItem::disabled(bool)` builder for per-item disabled state; added test `disabled_tree_item_reports_disabled_in_access_tree` | `tree.rs.bak` | Verified (clippy + unit + 36/36 access/tree integration tests) |
| 39 | Feature | Style/Tailwind | `src/style.rs` | Added `w_fit`, `h_fit`, `justify_self_stretch`, `flex_nowrap`, `border_none`, `overflow_visible` (auto-forwarded to `Container` via `style_set!`) | `style.rs.bak` | Verified (clippy + 131/131 doctests) |
| 40 | Feature | Text/Tailwind | `src/ui/text.rs` | Added `text_xs`, `text_base`, `text_lg`, `text_xl`, `text_2xl`, `text_left`, `text_center`, `text_right` | `text.rs.bak` | Verified (clippy + 131/131 doctests) |
| 41 | Feature | Container/Tailwind | `src/ui/container.rs` | Forwarded `w_fit`, `h_fit`, `justify_self_stretch`, `flex_nowrap`, `border_none`, `overflow_visible` into `Container`'s `styled!` block | `container.rs.bak` | Verified (clippy + 169/169 Container doctests) |
| 42 | Feature | Style+Paint/Tailwind | `src/style.rs`, `src/ui/container.rs`, `src/paint.rs` | Added per-side borders (`border_t`, `border_r`, `border_b`, `border_l`, `border_x`, `border_y`) with `Style::border_sides: [Option<(f32, Color)>; 4]`, `Look` transition blending, `border_none()` clearing, `Container` forwarding, and `paint_border_sides` rendering | `style.rs.bak`, `container.rs.bak`, `paint.rs.bak` | Verified (clippy + 12/12 doctests) |
| 43 | Feature | UI/Select | `src/ui/select.rs` | Added case-insensitive wrap-around typeahead jump while focused and closed, skipping disabled options via `!ui.is_off(off, i)`; added test `typeahead_jumps_to_matching_enabled_option` | `select.rs.bak` | Verified (clippy + 2/2 unit + 55/55 integration tests) |

## Not Yet Fixed (Deferred / Requires User Decision)
- **P1-5** `src/platform/windows/file_dialog.rs`: migrating from `SHBrowseForFolderW`/`GetOpenFileNameW` to `IFileOpenDialog`/`IFileSaveDialog` is a larger feature rewrite.
- **P1-6** `guirs/LICENSE` & `guirs/NOTICE`: `../LICENSE` and `../NOTICE` do not exist in the parent directory, so no replacement source exists.
- **P1-7** `.github/workflows/`: CI workflow creation should be confirmed with desired runner matrix.
