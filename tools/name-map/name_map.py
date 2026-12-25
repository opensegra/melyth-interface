import collections
import pathlib
import re
import subprocess
import sys

TABLE = pathlib.Path("handbook/names/name-map.tsv")
SKIPPED = ("handbook/names/", "tools/name-map/")
HEADER = "reference name\tMelyth name\tkind\tuses\tfiles\ttreatment\n"

NAMED = re.compile(r"[A-Za-z0-9_]*blender[A-Za-z0-9_]*", re.IGNORECASE)
CLASS = re.compile(r"\b[A-Z][A-Z0-9]*_(?:PT|MT|HT|OT|UL|FH|AST|GT|GGT)_\w+")
INTERNAL = re.compile(
    r"\b(?:bpy(?:_\w+)?|bmesh|bl_\w+|BKE_\w+|DNA_\w+|RNA_\w+|ED_\w+|makesrna|makesdna|rna_\w+|mathutils|Cycles|EEVEE|Eevee)\b"
)
FILE_ENDING = re.compile(r"\.blend1?\b")

CLASS_WORDS = {
    "PT": "Panel", "MT": "Menu", "HT": "Header", "OT": "Operator", "UL": "List",
    "FH": "FileHandler", "AST": "Shelf", "GT": "Gizmo", "GGT": "GizmoGroup",
}
PREFIXES = (
    ("bpy_", "melyth_script_"), ("bl_", "melyth_"), ("BKE_", "melyth_core_"), ("DNA_", "melyth_data_"),
    ("RNA_", "melyth_property_call_"), ("rna_", "melyth_property_"), ("ED_", "melyth_editor_"),
)
WHOLE = {
    "bpy": "melyth_script", "bmesh": "melyth_mesh", "makesrna": "melyth_properties", "makesdna": "melyth_data",
    "mathutils": "melyth_math", "Cycles": "Path Tracer", "EEVEE": "REALTIME", "Eevee": "Realtime",
}
SAVED = {
    "BLENDER_EEVEE": "MELYTH_REALTIME", "BLENDER_WORKBENCH": "MELYTH_WORKBENCH", "BLENDER_RENDER": "MELYTH_RENDER",
    "BLENDER_ORIGINAL": "MELYTH_ORIGINAL",
}


def melyth_class(name):
    space, kind, rest = re.match(r"([A-Z0-9]+)_(PT|MT|HT|OT|UL|FH|AST|GT|GGT)_(\w+)", name).groups()

    return f"Melyth{CLASS_WORDS[kind]}_{space}_{without_blender(rest)}"


def without_blender(name):
    return name.replace("BLENDER", "MELYTH").replace("Blender", "Melyth").replace("blender", "melyth")


def melyth_internal(name):
    if name in WHOLE:
        return WHOLE[name]

    for old, new in PREFIXES:
        if name.startswith(old):
            return new + without_blender(name[len(old):])

    return without_blender(name)


def entry_of(name):
    if name.startswith(".blend"):
        return name, "file format", "keep: the real name of a file people open"
    if CLASS.fullmatch(name):
        return melyth_class(name), "interface class", "rename with the engine"
    if name.upper().startswith("BLENDERMCP") or name == "blender_mcp":
        return name, "third-party product", "keep: another project's name"
    if name in SAVED:
        return SAVED[name], "saved value", "show the new name, still read the old one"
    if NAMED.fullmatch(name):
        return without_blender(name), "product name", "rename"

    return melyth_internal(name), "internal name", "rename"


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

        spans = {}

        for pattern in (CLASS, INTERNAL, FILE_ENDING, NAMED):
            for match in pattern.finditer(text):
                spans.setdefault(match.start(), match.group())

        found = collections.Counter(spans.values())
        uses.update(found)
        files.update(found.keys())

    return uses, files


def written_table():
    uses, files = counted_names()
    rows, owners = [], {}

    for name in uses:
        chosen, kind, treatment = entry_of(name)

        if chosen in owners:
            chosen = f"{chosen}_{len(rows)}" if kind == "file format" else f"{chosen}_from_{kind.split()[0]}_{name.lower()}"
        owners[chosen] = name
        rows.append((kind, -uses[name], name, chosen, files[name], treatment))

    lines = [f"{name}\t{chosen}\t{kind}\t{-use}\t{held}\t{how}\n" for kind, use, name, chosen, held, how in sorted(rows)]

    return HEADER + "".join(lines)


def main():
    table = written_table()

    if "--check" in sys.argv:
        sys.exit(0 if TABLE.exists() and TABLE.read_text(encoding="utf-8") == table else "the name map is out of date")

    TABLE.write_text(table, encoding="utf-8")


if __name__ == "__main__":
    main()
