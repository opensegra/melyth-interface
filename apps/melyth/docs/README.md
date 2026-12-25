# Melyth's plan and architecture

- **The plan:** [TRACER.md](TRACER.md) (#2300). Every control of the reference's interface is traced through
  every chain and built on Melyth's architecture, one editor group per pass.
- **The architecture:** [architecture/TARGET-ARCHITECTURE.md](architecture/TARGET-ARCHITECTURE.md), with its
  design and benchmarks in [UI-ARCHITECTURE.md](UI-ARCHITECTURE.md).
- **The control map:** [map/controls.tsv](map/controls.tsv), written by `tools/control-map/trace_controls.py`.
- **The reference's recorded behaviour:** `apps/melyth/reference/record/`.

The reference is a specification only. Its source is read from `../blender` (`MELYTH_REFERENCE`); nothing of
it is connected to Melyth or copied into this repository.
