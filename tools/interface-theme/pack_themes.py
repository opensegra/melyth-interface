import os
import re
import sys

WIDGETS = (
    ("regular", "wcol_regular"),
    ("tool", "wcol_tool"),
    ("toggle", "wcol_toggle"),
    ("number", "wcol_num"),
    ("slider", "wcol_numslider"),
    ("text_field", "wcol_text"),
    ("menu", "wcol_menu"),
    ("menu_back", "wcol_menu_back"),
    ("menu_item", "wcol_menu_item"),
    ("pulldown", "wcol_pulldown"),
    ("tooltip", "wcol_tooltip"),
    ("list_item", "wcol_list_item"),
    ("boxed", "wcol_box"),
    ("progress", "wcol_progress"),
    ("radio", "wcol_radio"),
    ("option", "wcol_option"),
    ("tab", "wcol_tab"),
    ("scroll", "wcol_scroll"),
    ("pie_menu", "wcol_pie_menu"),
    ("curve", "wcol_curve"),
    ("toolbar_item", "wcol_toolbar_item"),
)
WIDGET_FIELDS = ("outline", "outline_sel", "inner", "inner_sel", "item", "text", "text_sel")

TUI_COLOURS = (
    ("widget_emboss", "widget_emboss", "widget_emboss"),
    ("editor_border", "editor_border", "editor_border"),
    ("editor_outline", "editor_outline", "editor_outline"),
    ("editor_outline_active", "editor_outline_active", "editor_outline_active"),
    ("widget_text_cursor", "widget_text_cursor", "widget_text_cursor"),
    ("panel_header", "panel_header", "panel_header"),
    ("panel_back", "panel_back", "panel_back"),
    ("panel_sub_back", "panel_sub_back", "panel_sub_back"),
    ("panel_outline", "panel_outline", "panel_outline"),
    ("panel_title", "panel_title", "panel_title"),
    ("panel_text", "panel_text", "panel_text"),
    ("panel_active", "panel_active", "panel_active"),
    ("link", "link", "link"),
    ("transparent_checker_primary", "transparent_checker_primary", "transparent_checker_primary"),
    ("transparent_checker_secondary", "transparent_checker_secondary", "transparent_checker_secondary"),
    ("axis_x", "xaxis", "axis_x"),
    ("axis_y", "yaxis", "axis_y"),
    ("axis_z", "zaxis", "axis_z"),
    ("axis_w", "waxis", "axis_w"),
    ("gizmo_hi", "gizmo_hi", "gizmo_hi"),
    ("gizmo_primary", "gizmo_primary", "gizmo_primary"),
    ("gizmo_secondary", "gizmo_secondary", "gizmo_secondary"),
    ("gizmo_view_align", "gizmo_view_align", "gizmo_view_align"),
    ("gizmo_a", "gizmo_a", "gizmo_a"),
    ("gizmo_b", "gizmo_b", "gizmo_b"),
    ("icon_scene", "icon_scene", "icon_scene"),
    ("icon_collection", "icon_collection", "icon_collection"),
    ("icon_object", "icon_object", "icon_object"),
    ("icon_object_data", "icon_object_data", "icon_object_data"),
    ("icon_modifier", "icon_modifier", "icon_modifier"),
    ("icon_shading", "icon_shading", "icon_shading"),
    ("icon_folder", "icon_folder", "icon_folder"),
    ("icon_autokey", "icon_autokey", "icon_autokey"),
)
TUI_NUMBERS = (
    ("menu_shadow_fac", "0.2"),
    ("menu_shadow_width", "6"),
    ("icon_alpha", "1.0"),
    ("icon_saturation", "0.5"),
    ("transparent_checker_size", "8"),
    ("icon_border_intensity", "0.0"),
    ("panel_roundness", "0.4"),
)

STATE_COLOURS = (
    ("error", "error"),
    ("warning", "warning"),
    ("info", "info"),
    ("success", "success"),
    ("animated", "inner_anim"),
    ("animated_selected", "inner_anim_sel"),
    ("driven", "inner_driven"),
    ("driven_selected", "inner_driven_sel"),
    ("keyframe", "inner_key"),
    ("keyframe_selected", "inner_key_sel"),
    ("overridden", "inner_overridden"),
    ("overridden_selected", "inner_overridden_sel"),
    ("changed", "inner_changed"),
    ("changed_selected", "inner_changed_sel"),
)

REGIONS = (
    ("asset_shelf", ("back", "header_back")),
    ("channels", ("back", "text", "text_selected")),
)

SPACES = (
    ("top_bar", "space_topbar", "topbar"),
    ("status_bar", "space_statusbar", "statusbar"),
    ("outliner", "space_outliner", "outliner"),
    ("properties", "space_properties", "properties"),
    ("view_3d", "space_view3d", "view_3d"),
    ("file_browser", "space_file", "file_browser"),
    ("info", "space_info", "info"),
    ("dope_sheet", "space_action", "dopesheet_editor"),
    ("nla", "space_nla", "nla_editor"),
    ("graph", "space_graph", "graph_editor"),
    ("sequencer", "space_sequencer", "sequence_editor"),
    ("image", "space_image", "image_editor"),
    ("text", "space_text", "text_editor"),
    ("node", "space_node", "node_editor"),
    ("preferences", "space_preferences", "preferences"),
    ("console", "space_console", "console"),
    ("clip", "space_clip", "clip_editor"),
    ("spreadsheet", "space_spreadsheet", "spreadsheet"),
)
SPACE_FIELDS = ("back", "title", "text", "text_hi", "header", "header_text", "header_text_hi")


RNA_RELATIVE = os.path.join("source", "blender", "makesrna", "intern", "rna_userdef.cc")
REFERENCE_VARIABLE = "MELYTH_REFERENCE_CHECKOUT"
DEFAULT_REFERENCE_CHECKOUT = os.path.join("..", "blender")
RNA_FUNCTIONS = {
    "view3d": "space_view3d",
    "graph": "space_graph",
    "file": "space_file",
    "outliner": "space_outliner",
    "userpref": "space_preferences",
    "console": "space_console",
    "info": "space_info",
    "text": "space_text",
    "node": "space_node",
    "buts": "space_properties",
    "image": "space_image",
    "seq": "space_sequencer",
    "action": "space_action",
    "nla": "space_nla",
    "clip": "space_clip",
    "topbar": "space_topbar",
    "statusbar": "space_statusbar",
    "spreadsheet": "space_spreadsheet",
}


def rna_to_dna_names(source):
    """What the reference's light preset calls each colour, by the block that holds it."""
    named = {}
    for function, body in re.findall(
        r"static void rna_def_userdef_theme_(?:space|spaces)_(\w+)\([^)]*\)\s*\{(.*?)\n\}", source, re.S
    ):
        block = RNA_FUNCTIONS.get(function, function)
        for rna, between in re.findall(
            r'prop = RNA_def_property\(srna, "(\w+)", PROP_FLOAT, PROP_COLOR\w*\);(.{0,200}?)RNA_def_property_ui_text',
            body,
            re.S,
        ):
            sdna = re.search(r'RNA_def_property_float_sdna\(prop, nullptr, "(\w+)"\)', between)
            named.setdefault(block, {})[rna] = sdna.group(1) if sdna else rna
    return named


def dna_named(named, block, rna):
    shared = named.get("common", {}) | named.get("main", {}) | named.get("vertex", {}) | named.get("edge", {})
    shared = shared | named.get("face", {}) | named.get("gpencil", {}) | named.get("gradient", {})

    return named.get(block, {}).get(rna) or shared.get(rna) or rna


def opaque(colour):
    return colour[:6] + "ff"


def dark_values(source):
    """Every colour of the reference's built-in theme, by the block that holds it."""
    blocks = {}
    stack = []
    for line in source.splitlines():
        header = re.match(r"\s*\.(\w+) = \{", line)
        if header:
            name = header.group(1)
            stack.append("user_interface" if name == "tui" else name)
            continue

        if re.match(r"\s*\},?\s*$", line):
            if stack:
                stack.pop()
            continue

        if not stack:
            continue

        block = stack[-1]
        found = re.search(r"\.(\w+) = RGBA\(0x([0-9a-fA-F]{8})\)", line)
        if found:
            blocks.setdefault(block, {})[found.group(1)] = found.group(2).lower()
        number = re.search(r"\.(\w+) = (-?[0-9][0-9.]*)f?,\s*$", line)
        if number and (block.startswith("wcol_") or block == "user_interface"):
            blocks.setdefault(block, {})[number.group(1)] = number.group(2)
    return blocks


def widget_attributes(body):
    """Every attribute of one `<ThemeWidgetColors>` element, colours without their hash."""
    taken = {}
    for name, value in re.findall(r'(\w+)="([^"]*)"', body):
        if name == "show_shaded":
            taken["shaded"] = "1" if value.strip().upper() == "TRUE" else "0"
            continue

        taken[name] = value.lower().lstrip("#")
    return taken


def light_values(source, rna_names):
    """What the reference's light preset overrides, by the same block names."""
    blocks = {}
    for element, body in re.findall(r"<(\w+)>\s*<ThemeWidget(?:State)?Colors\s+(.*?)>", source, re.S):
        blocks[element] = widget_attributes(body)
    for element in ("asset_shelf", "channels", "scrubbing", "sidebars"):
        found = re.search(r"<" + element + r">(.*?)</" + element + r">", source, re.S)
        if found:
            blocks[element] = {
                name: value.lower() for name, value in re.findall(r'(\w+)="#?([0-9a-fA-F]{6,8})"', found.group(1))
            }
    interface = re.search(r"<ThemeUserInterface\s+(.*?)>", source, re.S)
    if interface:
        blocks["user_interface"] = widget_attributes(interface.group(1))
    for _, dark_name, element in SPACES:
        found = re.search(r"<" + element + r">(.*?)</" + element + r">", source, re.S)
        if not found:
            continue

        space = re.search(r"<ThemeSpace(?:Generic|Gradient)\s+(.*?)>", found.group(1), re.S)
        if not space:
            continue

        fields = dict(re.findall(r'(\w+)="#?([0-9a-fA-F]{6,8})"', found.group(1)))
        gradient = re.search(r"<ThemeGradientColors\s+(.*?)>", found.group(1), re.S)
        if "back" not in fields and gradient:
            drawn = dict(re.findall(r'(\w+)="#?([0-9a-fA-F]{6,8})"', gradient.group(1)))
            if "gradient" in drawn:
                fields["back"] = drawn["gradient"]
        blocks[dark_name] = {dna_named(rna_names, dark_name, rna): value.lower() for rna, value in fields.items()}
    return blocks


def colour(blocks, block, field, fallback=None):
    value = blocks.get(block, {}).get(field)
    if value is None:
        return fallback
    return value if len(value) == 8 else value + "ff"


def pick_number(taken, dark, block, field, fallback):
    value = taken.get(block, {}).get(field) or dark.get(block, {}).get(field)

    return value if value else fallback


def as_float(text):
    """A TOML float, so a whole number still reads as one."""
    return text if "." in text else f"{text}.0"


def theme_rows(dark, light, name):
    taken = light if name == "light" else dark

    def pick(block, field):
        return colour(taken, block, field) or colour(dark, block, field)

    rows = [f"[{name}]"]
    background = pick("space_properties", "back") or "303030ff"
    text = pick("space_properties", "text") or "e6e6e6ff"
    rows.append(f'region_background = "{opaque(background)}"')
    rows.append(f'text = "{opaque(text)}"')
    rows.append(f'text_dimmed = "{opaque(text)[:6]}80"')
    rows.append(f'report_text = "{opaque(pick("wcol_regular", "text_sel") or "ffffffff")}"')
    rows.append(f'scrub_back = "{pick("scrubbing", "back")}"')
    rows.append(f'scrub_text = "{pick("scrubbing", "text")}"')
    rows.append(f'sidebar_back = "{opaque(pick("sidebars", "back"))}"')
    rows.append(f'sidebar_tab_back = "{opaque(pick("sidebars", "tab_back"))}"')

    rows.append(f"\n[{name}.user_interface]")
    for melyth_name, dark_field, light_field in TUI_COLOURS:
        field = light_field if name == "light" else dark_field
        rows.append(f'{melyth_name} = "{pick("user_interface", field) or pick("user_interface", dark_field)}"')
    for field, fallback in TUI_NUMBERS:
        taken_number = pick_number(taken, dark, "user_interface", field, fallback)
        whole = field in ("menu_shadow_width", "transparent_checker_size")
        rows.append(f"{field} = {taken_number if whole else as_float(taken_number)}")

    rows.append(f"\n[{name}.state]")
    for melyth_name, field in STATE_COLOURS:
        rows.append(f'{melyth_name} = "{pick("wcol_state", field)}"')
    rows.append(f"blend = {as_float(pick_number(taken, dark, 'wcol_state', 'blend', '0.5'))}")

    for block, fields in REGIONS:
        rows.append(f"\n[{name}.regions.{block}]")
        for field in fields:
            rows.append(f'{field} = "{pick(block, field)}"')

    for melyth_name, block in WIDGETS:
        rows.append(f"\n[{name}.{melyth_name}]")
        for field in WIDGET_FIELDS:
            rows.append(f'{field} = "{pick(block, field)}"')
        rows.append(f"roundness = {as_float(pick_number(taken, dark, block, 'roundness', '0.2'))}")
        rows.append(f"shaded = {'true' if pick_number(taken, dark, block, 'shaded', '0') == '1' else 'false'}")
        rows.append(f"shade_top_bytes = {pick_number(taken, dark, block, 'shadetop', '0')}")
        rows.append(f"shade_bottom_bytes = {pick_number(taken, dark, block, 'shadedown', '0')}")
    for melyth_name, dark_name, _ in SPACES:
        rows.append(f"\n[{name}.spaces.{melyth_name}]")
        for field in SPACE_FIELDS:
            drawn = pick(dark_name, field) or pick("space_properties", field)
            rows.append(f'{field} = "{opaque(drawn) if field == "back" else drawn}"')

        rows.append(f"\n[{name}.spaces.{melyth_name}.other]")
        for field in sorted(set(dark.get(dark_name, {})) - set(SPACE_FIELDS)):
            drawn = pick(dark_name, field)
            if drawn:
                rows.append(f'{field} = "{drawn}"')
    return rows


def main(package):
    reference = os.path.join(package, "reference")
    dark = dark_values(open(os.path.join(reference, "userdef_default_theme.c")).read())
    checkout = os.environ.get(REFERENCE_VARIABLE, DEFAULT_REFERENCE_CHECKOUT)
    rna_source = os.path.join(checkout, RNA_RELATIVE)

    if not os.path.exists(rna_source):
        raise SystemExit(f"themes: {rna_source} is missing; set {REFERENCE_VARIABLE} to the reference checkout")

    rna_names = rna_to_dna_names(open(rna_source).read())
    light = light_values(open(os.path.join(reference, "Blender_Light.xml")).read(), rna_names)
    lines = ["# Written by tools/interface-theme/pack_themes.py from the files in reference/. Do not edit.", ""]
    lines += theme_rows(dark, light, "dark") + [""] + theme_rows(dark, light, "light") + [""]
    path = os.path.join(package, "data", "reference_themes.toml")
    open(path, "w").write("\n".join(lines))
    print(f"themes: wrote {path}")


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "packages/interface-theme")
