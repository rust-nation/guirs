# wgpu GPU presenter for guirs-render — ready-to-apply code

These files implement an **optional `gpu` feature** for `guirs-render` that presents GUIRS's
CPU-drawn frames through a wgpu surface instead of `softbuffer`, keeping the CPU renderer
intact. It is selected at runtime and **falls back to the software presenter** when no GPU
adapter is available, so existing builds are unaffected.

> **Why these files are here and not applied:** the presenter belongs in `guirs-render`
> (`D:\Github\guirs\guirs-render`), which is outside this session's editable project directory
> (`D:\Github\guirs\guirs`, the `guirs` crate). Widen the directory to the workspace root or
> open the session there, and these can be applied directly.

## Files

| File | Goes to | What it is |
|---|---|---|
| `present_wgpu.rs` | `guirs-render/src/present/wgpu.rs` | The GPU presenter: wgpu instance/device/surface, staging-buffer upload, present. |
| `present_rs.patch.md` | `guirs-render/src/present.rs` | Replacement `present.rs` that selects the wgpu presenter when the feature is on, else `softbuffer`. |
| `cargo_changes.md` | workspace `Cargo.toml` + `guirs-render/Cargo.toml` | The `gpu` feature and `wgpu`/`pollster` dependencies. |

## How it works

- GUIRS draws on the CPU into `0xAARRGGBB` pixels (`guirs-render` `Canvas`). Nothing about the
  renderer changes.
- The wgpu presenter paints those pixels into a `Vec<u32>`, converts to the surface's byte order
  (BGRA needs no swap on little-endian; RGBA swaps R/B), uploads through a staging buffer with
  `copy_buffer_to_texture`, and presents the surface texture.
- Surface textures cannot be mapped, hence the staging buffer. One extra copy per frame versus
  softbuffer; acceptable for an opt-in path.
- `CurrentSurfaceTexture` is handled for every variant (`Occluded`, `Timeout`, `Suboptimal`,
  `Outdated`, `Lost`, `Validation`) as wgpu's hello-window example does.
- Alpha windows reconfigure the surface with `CompositeAlphaMode::PreMultiplied`.

## API notes (verified against the local wgpu 31 clone at `D:\Github\wgpu`)

- `Instance::new(InstanceDescriptor::new_without_display_handle())` — `InstanceDescriptor` has no
  `Default` in v31.
- `adapter.request_device(&DeviceDescriptor::default())` — **single argument** in v31 (no
  `trace_path`).
- Surface format is `Bgra8Unorm` / `Bgra8UnormSrgb` (there is no `B8G8R8A8Unorm` in v31).
- `queue.present(surface_texture)` takes the texture by value.
- `retains` mirrors `soft::Presenter::retains`, whose `app_frame` argument exists only on Windows.

## Not done / known limitations

- **Cannot be compiled here:** this machine has no Windows SDK (`kernel32.lib` missing) and a
  rustc 1.98.1 ICE, so nothing builds. The code is written against the wgpu 31 API read directly
  from the local clone, but is **unverified by the compiler**. Treat the first `cargo check
  --features gpu` as the real test.
- **Damage-based partial present** is not wired: the whole frame is uploaded each time.
  `queue.present_with_damage` exists and is the natural next optimization.
- **Mobile/web** keep their existing presenters; the `gpu` feature targets desktop
  (X11/Windows/Wayland) only.
- **Dependency source:** `cargo_changes.md` uses crates.io `wgpu = "31.0.0"`. Switch to
  `{ path = "../wgpu/wgpu" }` only for local development; a published crate cannot carry a path
  dependency.