# Interface latency

`melyth_interactions.py` measures how long Melyth takes to answer a click or a key: from the input
until the regions that changed have drawn. It drives a background copy of the app through its control
socket and reads the app's own timings, so it measures the app, not the script.

```bash
rm -rf /tmp/mkctl && mkdir -p /tmp/mkctl && chmod 700 /tmp/mkctl
open -j -g -F -n --env MELYTH_CONTROL_DIRECTORY=/tmp/mkctl apps/melyth/build/Melyth.app --args -allowAIControl YES
sleep 15
MELYTH_CONTROL_DIR=/tmp/mkctl REPEATS=12 RUNS=5 python3 tools/interface-latency/melyth_interactions.py
```

It prints, per interaction, the median of the run medians of three figures: `drawn` (to the end of the
pass that drew), `work` (main-thread time the interaction took) and `settled` (to the last busy pass
before the app went quiet). The site's interface rows are the `drawn` figures.

Every figure line ends with the app's build configuration, read from `MelythBuildConfiguration` in the
bundle's `Info.plist`. `apps/melyth/run.sh` does not write one yet, so every run is marked not to publish. The last line repeats it with
the share of one core other processes held: sampled before the runs, after every run of every
interaction and once at the end, reported as the busiest of those samples. A configuration it cannot
read, a configuration other than `fast` — the profile the app ships and the one every recorded figure
was taken on — or a machine busier than `BUSY_PERCENT` (30 by default) prints a line saying not to
publish the figures. `MELYTH_APP` names the bundle when it is not `apps/melyth/build/Melyth.app`.

The standard suite's own figures come from `handbook/notes/study/interface-drawing/appkit-route.md`,
measured with `--enable-event-simulate` and its `POST_PIXEL` draw handlers.

`melyth_orbit_overlay.py` plays one middle-button orbit into the same copy and reads the frame counts
the reply carries: how many frames the 3D view presented, how many times the overlay drew, how many
presented frames went by with no overlay draw behind them and the longest a frame waited for one. The
overlay chrome draws into its own layer, so these say whether the navigation gizmo turns with the view
or behind it.

```bash
MELYTH_CONTROL_DIR=/tmp/mkctl STEPS=40 python3 tools/interface-latency/melyth_orbit_overlay.py
```
