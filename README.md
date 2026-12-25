# Melyth interface

Melyth is a 3D suite written in Rust on its own architecture. It is not tied to one operating system. This repository holds its app and interface: the windows, editors, panels, menus and tools you see and use. Melyth is in active development, and there is no download yet.

Website: [melyth.opensegra.com](https://melyth.opensegra.com)

## Can I build it?

Not yet, unless you have access to the engine. The interface needs the Melyth engine in a folder named `melyth-engine` beside this one, and the engine is not public. You can read the code, report problems and propose changes. A maintainer builds and tests each change.

With the engine in place:

```sh
cargo clippy -j 2 --all-targets -p <crate>
cargo test -j 2 -p <crate> --test <program> <filter>
```

## What is here

| Folder | What it holds |
| --- | --- |
| `apps/melyth` | The app, which starts the engine and opens the windows. Its window code is written for macOS so far; the crates below have no macOS code |
| `crates/interface` | The interface tree, components, panels and editors |
| `crates/interface-orchestrator` | Turns a press or a key into an operation with its values |
| `crates/interface-draw` | Drawing and text |
| `crates/screen` | Workspaces and window layout |
| `crates/hosting` | Connects the interface to the engine |
| `crates/control` | Control from outside the app |
| `tools` | Measuring and picture tools |
| `handbook` | The decisions behind the code |

## Architecture

- **The engine is the server.** The interface never changes a project itself. It sends typed actions to the engine and reads snapshots back.
- **One tree per window.** Every window, area, panel and control is a node that stays in place between frames. When something changes, only the nodes that read it are updated.
- **Panels are tables.** Panels and menus are loaded from tables and drawn by a small set of shared components.
- **Only what changed is redrawn.** Each window keeps its drawing on the graphics card and repaints the damaged part.
- **Editors are separate parts.** Each editor prepares its picture on its own worker and can restart alone.
- **Speed is tested.** The limits are 1 ms for an interaction, 2 ms to draw a window and 130 MB of memory at the peak.

## Business model

Part of Melyth is open source: this interface. The engine, and any server that comes later, are private. Melyth is free to use today, and later versions, official builds or services may cost money. See [BUSINESS-MODEL.md](BUSINESS-MODEL.md).

## Take part

- [CONTRIBUTING.md](CONTRIBUTING.md): the rules for a change
- [SUPPORT.md](SUPPORT.md): where to ask
- [SECURITY.md](SECURITY.md): how to report a security problem
- [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md): how we treat each other

## Licence

The code is under the [MIT licence](LICENSE). That licence does not cover:

- the Melyth name and logo, which [TRADEMARK.md](TRADEMARK.md) covers
- the recorded measurements in `apps/melyth/reference` and `apps/melyth/docs/map`, which are kept for testing
