# Cargo.toml changes

## 1. Workspace `Cargo.toml` (`D:\Github\guirs\Cargo.toml`)

Add to `[workspace.dependencies]` (near the other rendering deps, e.g. after `softbuffer`):

```toml
# GPU presentation, behind the `gpu` feature of `guirs-render`.
wgpu = "31.0.0"
# Blocks on the async adapter/device creation wgpu requires, as wgpu's own examples do.
pollster = "1.0"
```

> If you'd rather track the local clone at `D:\Github\wgpu` during development, use
> `wgpu = { path = "../wgpu/wgpu" }` instead — but a published crate cannot carry a path
> dependency, so switch to the version before publishing.

## 2. `guirs-render/Cargo.toml` (`D:\Github\guirs\guirs-render\Cargo.toml`)

Add a `[features]` section (the crate currently has none):

```toml
[features]
default = []
# Present frames through a wgpu surface instead of softbuffer. Optional: without it, or when
# no GPU adapter is available, the software presenter is used.
gpu = ["dep:wgpu", "dep:pollster"]
```

Add the optional dependencies (they are only built when `gpu` is on):

```toml
[dependencies]
# ... existing dependencies ...

# GPU presentation, only when the `gpu` feature is on.
wgpu = { workspace = true, optional = true }
pollster = { workspace = true, optional = true }
```

> `bytemuck` is **not** needed: `present_wgpu.rs` converts pixels with a plain loop, no
> `unsafe` and no extra crate, so it satisfies the workspace's `unsafe_code = "deny"` lint.

## 3. `guirs-render/src/lib.rs`

No change is strictly required. Optionally, document the feature in the crate doc comment,
e.g. add a line near the top:

```rust
//! The `gpu` feature presents frames through a wgpu surface instead of `softbuffer`, for
//! vsync control and native alpha compositing; it falls back to the software presenter when
//! no GPU adapter is available.
```