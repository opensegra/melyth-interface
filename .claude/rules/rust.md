---
paths:
  - "crates/**"
  - "apps/melyth/**"
  - "tools/**"
---
# Rust rules

Full text of the rules indexed in `CLAUDE.md`. Gates are run with `../melyth-engine/tools/bin/gate <step>`.

## Architecture

- **R-1 No cycles** between crates or modules. Fix one by moving the shared concept down, never with a
  callback, trait object or re-export. *Gate: `architecture`.*
- **R-2 Dependencies follow `architecture.toml`.** Change the allowlist only when the design changes, with a
  decision entry. *Gate: `architecture`.*
- **R-3 One owner per boundary.**
  - Only `render` touches `wgpu`.
  - Only the host files of `apps/melyth` (`host_window.rs`, `detached_layer.rs`, the surface creation in
    `component_shot.rs`) and `crates/foundation`'s sine-and-cosine binding (D-2004) have `extern "C"`, raw
    pointers or `unsafe` (D-11422).
  - Only `control` and `mcp` open sockets.
  - Only `io` reads or writes file formats or makes network requests (D-4454).
  - Kernel and model crates have no UI, GPU or filesystem dependency.
- **R-4 Thin boundaries.** An RPC method or MCP tool decodes, calls one action and encodes. No domain
  branching, geometry or file handling.
- **R-5 One action, defined once.** Every user-reachable operation is one typed `Action` in `melyth-actions`
  (D-1490). The RPC table and MCP tool list are generated from the registry. An operation only the UI or
  only the endpoint can reach is a defect. *Gate: the `action-schema` drift check.*
- **R-6 One concept per module, one import path per symbol.** `lib.rs` declares modules and the public API
  only. No `pub use` of another crate's item.
- **R-7 No placeholder code.** A crate, module, action, setting or flag exists only with working code and a
  caller. Delete code with its last caller. Every menu item, tab, button and editor works end to end or is
  shown disabled with the ID it arrives in, and its feature page's Limits names that ID. A feature that
  needs an uninstalled driver (FFmpeg, Open Image Denoise, Python) is disabled with an Install prompt (D-1509).

## Shared code

- **R-8** Code shared by two crates goes to the lowest package every consumer already depends on. Never
  copy a function. Packages never depend on crates.
- **R-9** Derive, never restate: generated lists and schemas, never retyped.

## R-10 Naming

- Files are named for the concept they own. Banned: `utils`, `helpers`, `common`, `misc`, `shared`,
  `types`, `base`, `*Manager`, `*Helper`.
- Types name their subject. Bare `State`, `Info`, `Data`, `Result`, `Item`, `Entry`, `Options` are refused.
- Functions are verb + object. Banned: `handle`, `process`, `manage`, `do_*`, `helper`, and bare `run`,
  `fit`, `fill`, `draw`.
- Bindings: no `data`, `result`, `value`, `item`, `tmp`, `val`, `res`, `ctx`, `cb`, `obj`. No single letters
  except `x y z u v t` in maths: `width`, not `w`; `error`, not `e`.
- Units and spaces in names: `height_metres`, `focal_length_mm`, `pixel_point`, `world_point`.
- *Gate: `naming`; its baseline is empty.*

## Root causes

- **R-11 Search before adding:** `../melyth-engine/tools/bin/where`, then `../melyth-engine/handbook/features/`, then `rg` by names and
  synonyms. Extend what exists, at its owner.
- **R-12 Fix the root cause.** Write a test that reproduces the failure, then fix where every path passes.
  Refused: call-site special cases, clamps or defaults hiding bad values, retries or sleeps, a second place
  deciding the same thing, tolerances tuned until green, `#[allow]`. Delete workarounds and the tests that
  pinned them.
- **R-13 Typed errors, validated once.** One `thiserror` enum per crate, never `Result<_, String>`. Validate
  where input enters and trust it behind that line. Replies carry the error's stable `kind`; code branches on
  it, never on the sentence (D-12). No `unwrap` or `expect` outside tests; in tests use
  `unwrap_or_else(|error| panic!(...))`. *Gate: clippy `unwrap_used`, `expect_used` denied.*

## Form

- **R-14 No prose comments** in source (`.rs .wgsl .sh`), including `///`, `//!`. Every why is a decision
  entry; the handbook names files, code never cites a decision. *Gate: `comments`.*
- **R-20** Blank lines separate guard, work and result. Run `../melyth-engine/tools/bin/gate phases -- --fix <files>`.
- **R-21** At most 1,000 lines per source file in any language. Split by concept, never `part2`. Number
  tables are Rust `static` arrays, never data files parsed at run time (D-12238). *Gate: `sizes`.*

## Mechanics

- A new action is one `Action` variant; then regenerate `action-schema`, `operator-tools`, `symbols`.
- `cargo fmt`. Any clippy warning fails the batch.
