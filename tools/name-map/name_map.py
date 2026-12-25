import collections
import pathlib
import re
import subprocess
import sys

TABLE = pathlib.Path("handbook/names/name-map.tsv")
SKIPPED = ("handbook/names/", "tools/name-map/")
HEADER = "reference name\tMelyth name\tuses\tfiles\n"
NAMED = re.compile(r"[A-Za-z0-9_]*blender[A-Za-z0-9_]*", re.IGNORECASE)
CASES = (("BLENDER", "MELYTH"), ("Blender", "Melyth"), ("blender", "melyth"))


def melyth_name(name):
    for old, new in CASES:
        name = name.replace(old, new)

    return name


def counted_names():
    listed = subprocess.run(["git", "ls-files", "-z"], capture_output=True, check=True).stdout.decode()
    uses, files = collections.Counter(), collections.Counter()

    for path in filter(None, listed.split("\0")):
        if path.startswith(SKIPPED):
            continue
        try:
            text = pathlib.Path(path).read_text(encoding="utf-8")
        except (UnicodeDecodeError, FileNotFoundError, IsADirectoryError):
            continue

        found = collections.Counter(NAMED.findall(f"{path}\n{text}"))
        uses.update(found)
        files.update(found.keys())

    return uses, files


def written_table():
    uses, files = counted_names()
    ordered = sorted(uses, key=lambda name: (-uses[name], name))

    return HEADER + "".join(f"{name}\t{melyth_name(name)}\t{uses[name]}\t{files[name]}\n" for name in ordered)


def main():
    table = written_table()

    if "--check" in sys.argv:
        sys.exit(0 if TABLE.exists() and TABLE.read_text(encoding="utf-8") == table else "the name map is out of date")

    TABLE.write_text(table, encoding="utf-8")


if __name__ == "__main__":
    main()
