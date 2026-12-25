import itertools
import json
import os
import plistlib
import socket
import statistics
import subprocess
import time

CONTROL = os.environ.get("MELYTH_CONTROL_DIR", "/private/tmp/mkctl")
REPEATS = int(os.environ.get("REPEATS", "50"))
RUNS = int(os.environ.get("RUNS", "3"))
BUSY_PERCENT = float(os.environ.get("BUSY_PERCENT", "30"))
APP = os.environ.get("MELYTH_APP", "apps/melyth/build/Melyth.app")
OURS = ("Melyth", "python", "sample", "Claude", "claude")
COMPARABLE_CONFIGURATION = "fast"


SAMPLE_SECONDS = 1.0


def processor_seconds_used():
    listed = subprocess.run(
        ["ps", "-Ao", "pid,cputime,comm"], capture_output=True, text=True, check=False
    ).stdout.splitlines()[1:]
    used = {}

    for line in listed:
        parts = line.split(None, 2)
        if len(parts) != 3:
            continue
        pid, clock, name = parts
        if any(ours in name for ours in OURS):
            continue
        used[pid] = clock_seconds(clock)

    return used


def clock_seconds(clock):
    pieces = clock.replace("-", ":").split(":")
    seconds = 0.0

    for piece in pieces:
        try:
            seconds = seconds * 60.0 + float(piece)
        except ValueError:
            return 0.0

    return seconds


def other_processes_percent():
    before = processor_seconds_used()
    started = time.monotonic()

    time.sleep(SAMPLE_SECONDS)

    after = processor_seconds_used()
    elapsed = time.monotonic() - started
    spent = sum(max(0.0, seconds - before.get(pid, seconds)) for pid, seconds in after.items())

    return 100.0 * spent / elapsed


def build_configuration():
    if os.path.isfile(APP):
        return "rust-host"
    listed = os.path.join(APP, "Contents/Info.plist")
    try:
        with open(listed, "rb") as opened:
            return plistlib.load(opened).get("MelythBuildConfiguration", "unknown")
    except (OSError, plistlib.InvalidFileException):
        return "unknown"


class Melyth:
    def __init__(self, directory=CONTROL):
        self.token = open(os.path.join(directory, "token")).read().strip()
        self.sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.sock.connect(os.path.join(directory, "control.sock"))
        self.file = self.sock.makefile("rwb")
        self.ids = itertools.count(1)
        self.call("hello", {"token": self.token, "client": "interaction-harness"})

    def call(self, method, params=None):
        message = {"jsonrpc": "2.0", "id": next(self.ids), "method": method}
        if params is not None:
            message["params"] = params
        self.file.write((json.dumps(message) + "\n").encode())
        self.file.flush()
        return json.loads(self.file.readline().decode())


def frames(melyth, text):
    return [(c["id"], c["frame"]) for c in melyth.call("ui", {"filter": text})["result"]["controls"]]


def clicks(places, top, pause):
    steps = []
    for frame in places:
        x = int(frame[0] + frame[2] / 2)
        y = int(top - (frame[1] + frame[3] / 2))
        steps += [{"kind": "down", "x": x, "y": y}, {"kind": "up", "x": x, "y": y}, {"kind": "wait", "ms": pause}]
    return steps


def keys(names, pause):
    steps = []
    for name, modifiers in names:
        steps += [{"kind": "key", "key": name, "modifiers": modifiers}, {"kind": "wait", "ms": pause}]
    return steps


def measured(melyth, kind, steps, repeats):
    melyth.call("interaction_timings", {"reset": True})

    sent = []

    while len(sent) < repeats * len(steps):
        sent += steps

    melyth.call("inject_input", {"steps": sent})
    time.sleep(1.5)

    return melyth.call("interaction_timings", {"reset": True})["result"].get(kind)


def main():
    configuration = build_configuration()
    busy_before = other_processes_percent()
    melyth = Melyth()
    content = melyth.call("ui", {"filter": "nothing-at-all"})["result"]["this"]["content_on_screen"]
    top = content[1] + content[3]
    tabs = [f for _id, f in frames(melyth, "properties.-4.tab.")][:6]
    spaces = [f for _id, f in frames(melyth, "workspace.activate")][:4]
    cube_point = (661, 386)

    work = {
        "properties_tab": clicks(tabs, top, 60),
        "workspace": clicks(spaces, top, 120),
        "key": keys([("a", ["option"]), ("a", [])], 60),
        "select": [
            {"kind": "down", "x": cube_point[0], "y": cube_point[1]},
            {"kind": "up", "x": cube_point[0], "y": cube_point[1]},
            {"kind": "wait", "ms": 60},
            {"kind": "down", "x": 300, "y": 600},
            {"kind": "up", "x": 300, "y": 600},
            {"kind": "wait", "ms": 60},
        ],
    }

    sampled_percent = [busy_before]

    for kind, steps in work.items():
        runs = []
        for _ in range(RUNS):
            found = measured(melyth, kind, steps, REPEATS)

            sampled_percent.append(other_processes_percent())
            if found:
                runs.append(
                    (found["response_ms"]["p50"], found["work_ms"]["p50"], found["latency_ms"]["p50"], found["count"])
                )
        if not runs:
            print(f"{kind:16} no samples   build {configuration}")
            continue
        response = statistics.median(r[0] for r in runs)
        worked = statistics.median(r[1] for r in runs)
        latency = statistics.median(r[2] for r in runs)
        each = "  ".join(f"{r[0]:.1f}" for r in runs)
        print(
            f"{kind:16} drawn {response:6.1f} ms   work {worked:6.1f} ms   settled {latency:6.1f} ms   "
            f"per run [{each}]   build {configuration}"
        )

    sampled_percent.append(other_processes_percent())

    busiest = max(sampled_percent)
    usual = statistics.median(sampled_percent)

    print(
        f"build {configuration}   other processes {usual:.0f}% of one core while the runs went, "
        f"{busiest:.0f}% at the busiest of {len(sampled_percent)} samples"
    )

    if configuration == "unknown":
        print("the app's build configuration could not be read: do not publish these figures")
    elif configuration != COMPARABLE_CONFIGURATION:
        print(
            f"this is the {configuration} build: only the {COMPARABLE_CONFIGURATION} profile is what the app ships "
            "and what the recorded figures were taken on, so do not publish these"
        )

    if usual > BUSY_PERCENT:
        print(
            f"the machine held {usual:.0f}% of a core for other work, above {BUSY_PERCENT:.0f}%: "
            "measure again when it is quiet, do not publish these figures"
        )


main()
