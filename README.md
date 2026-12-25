# Melyth interface

The app and interface of Melyth, a 3D application for macOS written in Rust. This repository holds the windows, editors, panels, menus and tools you see and use. Melyth is in active development, and there is no download yet.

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
| `apps/melyth` | The macOS app, which starts the engine and opens the windows |
| `crates/interface` | The interface tree, components, panels and editors |
| `crates/interface-orchestrator` | Turns a press or a key into an operation with its values |
| `crates/interface-draw` | Drawing and text |
| `crates/screen` | Workspaces and window layout |
| `crates/hosting` | Connects the interface to the engine |
| `crates/control` | Control from outside the app |
| `tools` | Measuring and picture tools |
| `handbook` | The decisions behind the code, and the map of names |

The interface never changes a project itself. It sends typed actions to the engine and reads snapshots back.

## Names

`handbook/names/name-map.tsv` maps the names used in other 3D software to Melyth's names.

## Business model

The interface is open source. The engine is not. Melyth will earn money from official builds and paid services. [BUSINESS-MODEL.md](BUSINESS-MODEL.md) says what that means for you.

## Take part

- [CONTRIBUTING.md](CONTRIBUTING.md): the rules for a change
- [SUPPORT.md](SUPPORT.md): where to ask
- [SECURITY.md](SECURITY.md): how to report a security problem
- [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md): how we treat each other

## Licence

The code is under the [GNU General Public License, version 3 or later](LICENSE), with one extra permission in [LICENSE-EXCEPTION.md](LICENSE-EXCEPTION.md) for the Melyth engine. The name and logo are covered by [TRADEMARK.md](TRADEMARK.md).
