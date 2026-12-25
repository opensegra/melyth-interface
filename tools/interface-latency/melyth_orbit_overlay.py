import itertools
import json
import os
import socket
import sys

CONTROL = os.environ.get("MELYTH_CONTROL_DIR", "/private/tmp/mkctl")
STEPS = int(os.environ.get("STEPS", "40"))
PAUSE = int(os.environ.get("PAUSE", "16"))


class Melyth:
    def __init__(self, directory=CONTROL):
        self.token = open(os.path.join(directory, "token")).read().strip()
        self.sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.sock.connect(os.path.join(directory, "control.sock"))
        self.file = self.sock.makefile("rwb")
        self.ids = itertools.count(1)
        self.call("hello", {"token": self.token, "client": "orbit-overlay-harness"})

    def call(self, method, params=None):
        message = {"jsonrpc": "2.0", "id": next(self.ids), "method": method}
        if params is not None:
            message["params"] = params
        self.file.write((json.dumps(message) + "\n").encode())
        self.file.flush()
        return json.loads(self.file.readline().decode())


def orbit(start, steps, pause):
    x, y = start
    played = [{"kind": "move", "x": x, "y": y}, {"kind": "down", "x": x, "y": y, "button": "middle"}]
    for step in range(1, steps + 1):
        played.append({"kind": "drag", "x": x + step * 4, "y": y, "button": "middle"})
        played.append({"kind": "wait", "ms": pause})
    played.append({"kind": "up", "x": x + steps * 4, "y": y, "button": "middle"})
    return played


def main():
    melyth = Melyth()
    content = melyth.call("ui", {"filter": "nothing-at-all"})["result"]["this"].get("content_on_screen")
    if content is None:
        print("Melyth's window is not on screen yet. Give the copy a few more seconds and run this again.")
        sys.exit(1)
    top = content[1] + content[3]
    middle = (int(content[0] + content[2] / 2), int(top - (content[1] + content[3] / 2)))
    reply = melyth.call("inject_input", {"steps": orbit(middle, STEPS, PAUSE)})
    result = reply.get("result")
    if result is None:
        print(json.dumps(reply))
        sys.exit(1)
    drawn = result["drawn"]
    frames = drawn["viewport_frames"]
    draws = drawn["overlay_draws"]
    print(
        f"3D view frames {frames}   overlay draws {draws}   overlay changed {drawn['overlay_changes']}"
        f"   frames the overlay missed {drawn['frames_before_overlay']}"
        f"   longest wait {drawn['longest_wait_ms']} ms",
        flush=True,
    )
    print(f"overlay draws per 3D view frame {draws / frames:.2f}" if frames else "the 3D view drew no frame")


main()
