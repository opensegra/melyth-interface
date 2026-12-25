import json
import os
import subprocess
import sys

MCP = os.environ.get("MELYTH_MCP", "./target/debug/melyth-mcp")
LIST = "handbook/generated/registered-operators.json"
OUT = sys.argv[1] if len(sys.argv) > 1 else "/tmp/melyth-tool-sweep.jsonl"


def classified(reply):
    if reply.startswith("Unknown tool"):
        return "unregistered"
    if "missing field" in reply or "unknown argument" in reply:
        return "needs_arguments"
    if '"ran"' in reply or '"changed"' in reply or reply.startswith("{"):
        return "ran"
    if "does not answer" in reply:
        return "host_gap"

    return "refused"


def called(name):
    try:
        done = subprocess.run([MCP, "call", name, "{}"], capture_output=True, text=True, timeout=20)
    except subprocess.TimeoutExpired:
        return "timeout", "timed out after 20s"

    reply = (done.stdout or done.stderr).strip()
    short = reply[:200]
    if reply.startswith("{") and '"error"' in reply:
        try:
            short = json.loads(reply)["error"]["message"][:200]
        except Exception:
            pass

    return classified(short), short


def main():
    operators = sorted(json.load(open(LIST)).keys())
    tally = {}

    with open(OUT, "w") as written:
        for at, name in enumerate(operators):
            kind, reply = called(name)
            tally[kind] = tally.get(kind, 0) + 1
            written.write(json.dumps({"operator": name, "outcome": kind, "reply": reply}) + "\n")
            written.flush()

            if at % 200 == 0:
                print(f"{at}/{len(operators)} {tally}", flush=True)

    print("FINAL", json.dumps(tally))


main()
