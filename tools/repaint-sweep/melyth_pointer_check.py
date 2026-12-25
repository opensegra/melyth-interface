import json
import sys
import time

sys.path.insert(0, "tools/repaint-sweep")
from melyth_measured import called, played, popup_open, shown_controls


def read_path(path):
    reply = called("read", {"path": path})

    return reply.get("value") if isinstance(reply, dict) else None


def state():
    return (
        read_path("revision"),
        read_path("undo_position"),
        json.dumps(read_path("last_operation")),
    )


def escaped():
    for _ in range(3):
        if not popup_open():
            return
        played([{"kind": "key", "key": "escape"}])
        time.sleep(0.25)


def popup_rows():
    return [control["id"] for control in shown_controls() if control.get("in_popup")]


def pressed(control_id):
    return called("press", {"control": control_id})


def checked_menu(menu_control):
    escaped()
    pressed(menu_control)
    time.sleep(0.5)

    rows = popup_rows()

    escaped()

    checked = []

    for row in rows:
        escaped()
        pressed(menu_control)
        time.sleep(0.4)

        before = state()

        pressed(row)
        time.sleep(0.6)

        opened = popup_open()
        after = state()

        escaped()
        checked.append(
            {
                "menu": menu_control,
                "row": row,
                "changed": before != after,
                "opened_another_menu": opened,
                "last_operation": after[2][:120],
            }
        )

    return checked


def main():
    menus = sys.argv[1:] or [
        "viewport.1.header.menu.VIEW3D_MT_object",
        "viewport.1.header.menu.VIEW3D_MT_add",
        "viewport.1.header.menu.VIEW3D_MT_select_object",
        "viewport.1.header.menu.VIEW3D_MT_view",
    ]
    every = []

    for menu in menus:
        every.extend(checked_menu(menu))

    silent = [one for one in every if not one["changed"] and not one["opened_another_menu"]]

    print(f"rows driven by the pointer: {len(every)}")
    print(f"rows that opened a submenu: {len([one for one in every if one['opened_another_menu']])}")
    print(f"rows that changed the project: {len([one for one in every if one['changed']])}")
    print(f"rows that did NOTHING: {len(silent)}")

    for one in silent:
        print(f"  DEAD {one['row']}")

    with open("/tmp/melyth-pointer-check.json", "w") as written:
        json.dump(every, written, indent=1)


main()
