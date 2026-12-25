import json
import os
import sys
import time

from melyth_measured import (
    centre_of,
    measured,
    played,
    popup_open,
    pressed_at,
    quiet,
    read_measurement,
    restored,
    scrolled_at,
    shown_controls,
    shown_workspace,
)

IDLE_SECONDS = float(os.environ.get("IDLE_SECONDS", "5"))
SCROLL_STEPS = int(os.environ.get("SCROLL_STEPS", "10"))
WRITTEN = os.environ.get("BASELINE_JSON", "handbook/generated/interface-baseline.json")
ALLOWED_PAINTS = int(os.environ.get("ALLOWED_PAINTS", "1"))


def idle():
    quiet()
    time.sleep(IDLE_SECONDS)
    one = read_measurement(True)
    one["name"] = f"idle {IDLE_SECONDS:g} s"

    return one


def every_control(workspace):
    named = [one.get("id", "") for one in shown_controls()]
    swept = []

    for identifier in named:
        restored(workspace)

        control = next((one for one in shown_controls() if one.get("id") == identifier), None)

        if control is None or not control.get("enabled", False):
            continue

        x, y = centre_of(control)
        one = measured(identifier, lambda x=x, y=y: pressed_at(x, y))
        one["role"] = control.get("role", "")
        swept.append(one)

    return swept


def scrolling(workspace):
    scrolled = []

    for control in shown_controls():
        identifier = control.get("id", "")
        if not any(area in identifier for area in ("properties.", "outliner.")):
            continue
        if control.get("role") != "panel":
            continue

        x, y = centre_of(control)
        down = measured(
            f"scroll down {SCROLL_STEPS} notches over {identifier}",
            lambda x=x, y=y: scrolled_at(x, y, -1.0, SCROLL_STEPS),
            workspace,
            settle=0.8,
        )
        down["notches"] = SCROLL_STEPS
        down["paints_per_notch"] = down["paints"] / SCROLL_STEPS
        down["ms_per_notch"] = down["wall_ms"] / SCROLL_STEPS
        scrolled.append(down)

        if len(scrolled) >= 3:
            break

    return scrolled


def menus(workspace):
    opened = []

    for control in shown_controls():
        identifier = control.get("id", "")
        if control.get("role") != "menu" and ".menu." not in identifier:
            continue
        if not control.get("enabled", False):
            continue

        x, y = centre_of(control)
        one = measured(f"open {identifier}", lambda x=x, y=y: pressed_at(x, y), workspace)
        one["opened"] = popup_open()
        opened.append(one)

        played([{"kind": "key", "key": "escape"}])

        if len(opened) >= 6:
            break

    return opened


def workspaces():
    switched = []

    for control in shown_controls():
        identifier = control.get("id", "")
        if ".workspace." not in identifier:
            continue

        x, y = centre_of(control)
        switched.append(measured(identifier, lambda x=x, y=y: pressed_at(x, y), settle=0.8))

    return switched


def row(one):
    return (
        f"{one['paints']:>6} {one['composes']:>8} {one['areas_relaid']:>6} {one['items_composed']:>6}"
        f" {one['needed_share'] * 100:>6.1f}% {one['overpaint']:>6.2f}x"
        f" {one['layers_moved']:>5} {one['layers_hidden']:>5}"
        f" {one['paint_p95_ms']:>7.2f} {one['latency_p95_ms']:>8.2f}  {one['name']}"
    )


def printed(title, rows):
    print()
    print(f"## {title}")
    print(
        f"{'paints':>6} {'compose':>8} {'relaid':>6} {'items':>6} {'needed':>7} {'over':>7}"
        f" {'lmove':>5} {'lhide':>5} {'paintp95':>7} {'latp95':>8}  what"
    )

    for one in sorted(rows, key=lambda one: -one["paints"]):
        print(row(one))


def main():
    workspace = shown_workspace()
    at_rest = idle()
    switched = workspaces()
    restored(workspace)
    scrolled = scrolling(workspace)
    opened = menus(workspace)
    controls = every_control(workspace)

    printed("at rest", [at_rest])
    printed("workspace switches", switched)
    printed("scrolling", scrolled)
    printed("menus", opened)
    printed("every control", controls)

    over = [one for one in controls + switched if one["paints"] > ALLOWED_PAINTS]
    silent = [one for one in controls if one["paints"] == 0]

    print()
    print(f"idle paints: {at_rest['paints']} (must be 0)")
    print(f"over {ALLOWED_PAINTS} repaint: {len(over)} of {len(controls) + len(switched)}")
    print(f"no repaint at all: {len(silent)}")

    with open(WRITTEN, "w", encoding="utf-8") as written:
        json.dump(
            {
                "at_rest": at_rest,
                "workspaces": switched,
                "scrolling": scrolled,
                "menus": opened,
                "controls": controls,
            },
            written,
            indent=1,
        )

    print(f"written to {WRITTEN}")

    return 1 if over or at_rest["paints"] or silent else 0


if __name__ == "__main__":
    sys.exit(main())
