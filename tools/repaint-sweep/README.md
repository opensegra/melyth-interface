# Repaint sweep

`melyth_repaint.py` presses every enabled control on screen, one at a time, and reports how many
times the whole window was repainted for each. The rule it holds is one press, one repaint: a control
that paints twice or more has made the window draw work nobody asked for, and a control that paints
none at all has changed nothing a person can see.

It reads the app's own paint tally over the control socket (`system.interaction_timings`, D-11462),
so it measures the app rather than the script, and it needs no screenshot.

```bash
C=$TMPDIR/melyth-measure; mkdir -p "${C:?}"
MELYTH_CONTROL_DIRECTORY=$C ./target/debug/melyth-host -allowAIControl YES --seconds 900 &
sleep 14
MELYTH_CONTROL_DIR=$C python3 tools/repaint-sweep/melyth_repaint.py
```

It exits non-zero when any control paints more than `ALLOWED_PAINTS` (1 by default), or when the app
paints at all while idle. `ONLY` narrows the sweep to control ids containing a string,
`SETTLE_SECONDS` is how long it waits after each press, and `REPAINT_JSON` names a file to write the
whole measurement to.

Each row carries, beside the paint count: how many of those paints composed a new draw list rather
than reusing the cached one, how many areas were laid out again, how many draw items were composed,
the share of the window those areas cover, and the ratio of the window painted to the share that
needed it.

The recorded figures are in `handbook/notes/study/repaint-measurement.md`.
