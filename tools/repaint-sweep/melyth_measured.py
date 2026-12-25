import json
import os
import subprocess
import time

CONTROL = os.environ.get("MELYTH_CONTROL_DIR", "/private/tmp/mkctl")
CLIENT = os.environ.get("MELYTH_MCP", "./target/debug/melyth-mcp")
SETTLE_SECONDS = float(os.environ.get("SETTLE_SECONDS", "0.45"))


def called(tool, arguments):
    ran = subprocess.run(
        [CLIENT, "call", tool, json.dumps(arguments)],
        capture_output=True,
        text=True,
        check=False,
        env={**os.environ, "MELYTH_CONTROL_DIR": CONTROL},
    )
    try:
        return json.loads(ran.stdout)
    except json.JSONDecodeError:
        return {"refused": (ran.stdout or ran.stderr).strip()}


def shown_controls():
    gathered = []
    at = 0

    while True:
        page = called("ui", {"from": at})
        gathered.extend(page.get("controls", []))
        nxt = page.get("next")

        if nxt is None or nxt <= at:
            return gathered

        at = nxt


def shown_workspace():
    return called("ui", {}).get("this", {}).get("workspace", "")


def popup_open():
    return called("ui", {}).get("this", {}).get("popup_open", False)


def played(steps):
    return called("ui.inject_input", {"steps": steps})


def moved(x, y):
    return played([{"kind": "move", "x": x, "y": y}])


def pressed_at(x, y):
    return played(
        [
            {"kind": "move", "x": x, "y": y},
            {"kind": "down", "x": x, "y": y},
            {"kind": "up", "x": x, "y": y},
        ]
    )


def scrolled_at(x, y, notches, steps):
    return played([{"kind": "wheel", "x": x, "y": y, "dy": notches} for _ in range(steps)])


def centre_of(control):
    rect = control["rect"]

    return rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0


def read_measurement(reset):
    reply = called("system.interaction_timings", {"reset": reset})
    painting = reply.get("painting", {})
    paint = reply.get("paint") or {}
    layers = reply.get("layers", {})
    kinds = reply.get("kinds", {})
    latency = max((one.get("latency", {}) or {}).get("p95", 0.0) for one in kinds.values()) if kinds else 0.0

    return {
        "turns": reply.get("turns", 0),
        "viewport_renders": reply.get("viewport_renders", 0),
        "viewport_redraws_asked": reply.get("viewport_redraws_asked", 0),
        "viewport_redraw_tags": reply.get("viewport_redraw_tags", 0),
        "paints": paint.get("count", 0),
        "paint_p50_ms": paint.get("p50", 0.0),
        "paint_p95_ms": paint.get("p95", 0.0),
        "paint_worst_ms": paint.get("worst", 0.0),
        "composes": painting.get("composes", 0),
        "reuses": painting.get("reused_composes", 0),
        "areas_shown": painting.get("areas_shown", 0),
        "areas_relaid": painting.get("areas_relaid", 0),
        "items_composed": painting.get("items_composed", 0),
        "needed_share": painting.get("needed_share", 0.0),
        "overpaint": painting.get("overpaint", 0.0),
        "layers_moved": layers.get("moved", 0),
        "layers_hidden": layers.get("hidden", 0),
        "layers_shown_again": layers.get("shown_again", 0),
        "latency_p95_ms": latency,
    }


def quiet():
    played([{"kind": "key", "key": "escape"}])
    moved(2.0, 760.0)
    time.sleep(SETTLE_SECONDS)
    read_measurement(True)


def restored(workspace):
    played([{"kind": "key", "key": "escape"}])
    moved(2.0, 760.0)

    if workspace and shown_workspace() != workspace:
        called("press", {"control": f"top_bar.-1.workspace.{workspace}"})

    time.sleep(SETTLE_SECONDS)
    read_measurement(True)


def measured(name, act, workspace=None, settle=None):
    restored(workspace) if workspace else quiet()

    before = {one.get("id", "") for one in shown_controls()}
    started = time.monotonic()
    answer = act()
    time.sleep(settle if settle is not None else SETTLE_SECONDS)
    one = read_measurement(True)
    after = {one.get("id", "") for one in shown_controls()}
    one["name"] = name
    one["wall_ms"] = (time.monotonic() - started) * 1000.0
    one["appeared"] = len(after - before)
    one["disappeared"] = len(before - after)
    one["changed_the_window"] = bool(after - before or before - after)
    one["refused"] = (answer or {}).get("refused", "")

    return one
