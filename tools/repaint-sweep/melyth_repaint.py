import json
import os
import subprocess
import sys
import time

CONTROL = os.environ.get("MELYTH_CONTROL_DIR", "/private/tmp/mkctl")
CLIENT = os.environ.get("MELYTH_MCP", "./target/debug/melyth-mcp")
SETTLE_SECONDS = float(os.environ.get("SETTLE_SECONDS", "0.45"))
ALLOWED_PAINTS = int(os.environ.get("ALLOWED_PAINTS", "1"))
ONLY = os.environ.get("ONLY", "")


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
    return called("ui", {}).get("controls", [])


def clicked(rect):
    x = rect[0] + rect[2] / 2.0
    y = rect[1] + rect[3] / 2.0

    return called(
        "ui.inject_input",
        {
            "steps": [
                {"kind": "move", "x": x, "y": y},
                {"kind": "down", "x": x, "y": y},
                {"kind": "up", "x": x, "y": y},
            ]
        },
    )


def shown_workspace():
    return called("ui", {}).get("this", {}).get("workspace", "")


def restored(workspace):
    called("ui.inject_input", {"steps": [{"kind": "key", "key": "escape"}]})
    called("ui.inject_input", {"steps": [{"kind": "move", "x": 2.0, "y": 760.0}]})

    if workspace and shown_workspace() != workspace:
        called("press", {"control": f"top_bar.-1.workspace.{workspace}"})

    time.sleep(SETTLE_SECONDS)
    called("system.interaction_timings", {"reset": True})


def control_named(identifier):
    return next((one for one in shown_controls() if one.get("id") == identifier), None)


def painting_of(reply):
    painting = reply.get("painting", {})
    paint = reply.get("paint") or {}

    return {
        "paints": paint.get("count", 0),
        "composes": painting.get("composes", 0),
        "reuses": painting.get("reused_composes", 0),
        "areas_relaid": painting.get("areas_relaid", 0),
        "items": painting.get("items_composed", 0),
        "needed_share": painting.get("needed_share", 0.0),
        "overpaint": painting.get("overpaint", 0.0),
    }


def idle_paints(seconds):
    called("system.interaction_timings", {"reset": True})
    time.sleep(seconds)

    return painting_of(called("system.interaction_timings", {}))["paints"]


def swept():
    workspace = shown_workspace()
    named = [one.get("id", "") for one in shown_controls()]
    swept = []
    missing = []

    for identifier in named:
        if ONLY and ONLY not in identifier:
            continue

        restored(workspace)

        control = control_named(identifier)

        if control is None or not control.get("enabled", False):
            missing.append(identifier)
            continue

        clicked(control["rect"])
        time.sleep(SETTLE_SECONDS)

        measured = painting_of(called("system.interaction_timings", {"reset": True}))
        measured["id"] = identifier
        measured["role"] = control.get("role", "")
        swept.append(measured)

    return swept, missing


def main():
    idle = idle_paints(3.0)
    measured, missing = swept()
    over = [one for one in measured if one["paints"] > ALLOWED_PAINTS]
    silent = [one for one in measured if one["paints"] == 0 and one["composes"] == 0]

    print(f"idle paints over 3 seconds: {idle}")
    print(f"controls pressed: {len(measured)}")
    print(f"controls that were gone or disabled when their turn came: {len(missing)}")
    print(f"over {ALLOWED_PAINTS} repaint: {len(over)}")
    print(f"neither repainted nor recomposed: {len(silent)}")
    print()
    print(f"{'paints':>6} {'composes':>8} {'relaid':>6} {'items':>6} {'needed':>7} {'over':>6}  control")

    for one in sorted(measured, key=lambda one: -one["paints"]):
        print(
            f"{one['paints']:>6} {one['composes']:>8} {one['areas_relaid']:>6} {one['items']:>6}"
            f" {one['needed_share'] * 100:>6.1f}% {one['overpaint']:>5.2f}x  {one['id']}"
        )

    if os.environ.get("REPAINT_JSON"):
        with open(os.environ["REPAINT_JSON"], "w", encoding="utf-8") as written:
            json.dump({"idle_paints": idle, "controls": measured}, written, indent=1)

    return 1 if over or idle else 0


if __name__ == "__main__":
    sys.exit(main())
