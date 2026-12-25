import pathlib
import re
import subprocess
import sys

TABLE = pathlib.Path("handbook/names/name-map.tsv")
SKIPPED = ("handbook/names/", "tools/name-map/")
WORD = re.compile(r"[A-Za-z0-9_]+")
REFERENCE_WORD = re.compile(r"blender|(?:^|_)bly?_|(?:^|_)BLY?_|(?:^|[a-z0-9])Bly?(?=[A-Z][a-z])|BLENDER|Blender")


def stored_rows():
    lines = TABLE.read_text(encoding="utf-8").splitlines()[1:]

    return [line.split("\t") for line in lines]


def written_names():
    listed = subprocess.run(["git", "ls-files", "-z"], capture_output=True, check=True).stdout.decode()
    names = {}

    for path in filter(None, listed.split("\0")):
        if path.startswith(SKIPPED) or path == "Cargo.lock":
            continue
        try:
            text = pathlib.Path(path).read_text(encoding="utf-8")
        except (UnicodeDecodeError, FileNotFoundError, IsADirectoryError):
            continue

        for name in set(WORD.findall(f"{path}\n{text}")):
            if REFERENCE_WORD.search(name):
                names.setdefault(name, path)

    return names


def check_names():
    kept = {row[0] for row in stored_rows() if row[2] != "changed"}
    unlisted = {name: path for name, path in written_names().items() if name not in kept}

    for name, path in sorted(unlisted.items()):
        print(f"{path}: {name} is a reference name; use the Melyth name in {TABLE}")

    return not unlisted


def show_names(wanted):
    for row in stored_rows():
        if wanted.lower() in f"{row[0]} {row[1]}".lower():
            print(" -> ".join(row[:2]), f"({row[2]})")


def main():
    if sys.argv[1:] == ["--check"]:
        sys.exit(0 if check_names() else 1)

    show_names(sys.argv[1] if len(sys.argv) > 1 else "")


if __name__ == "__main__":
    main()
