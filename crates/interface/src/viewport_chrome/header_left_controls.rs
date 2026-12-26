use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::ChoiceOption;

use crate::hit_path::pressed_operation::{OperationChoice, PressedOperation};
use crate::operations::row_operation::PanelTemplate;
use crate::panels::header_bars::BarOperation;
use crate::panels::row_look::RowLook;
use crate::viewport_chrome::chrome_command::{ChromeCommand, ChromeMenu};
use crate::viewport_chrome::chrome_header_rows::{ChromePress, chrome_pressed, icon_toggle_pressed};
use crate::viewport_chrome::chrome_mode::{ChromeMode, ChromeObjectKind, MeshSelectKind};
use crate::viewport_chrome::chrome_press::MODE_MENU_ID;
use crate::viewport_chrome::header_transform_controls::flip_command;
use crate::viewport_chrome::melyth_header_menus::NODE_TOOLS_MENU;
use crate::viewport_chrome::setting_path::SettingChange;
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use crate::viewport_chrome::viewport_panels_snapshot::{PARTICLE_SELECT_MODE_PATH, object_path};

const NODE_TOOLS_ICON: &str = "FILE_HIDDEN";
const NODE_TOOLS_TOOLTIP: &str = "Node groups marked as tools and not assigned to a catalog";
const MODE_SET_OPERATOR: &str = "object.mode_set";
const MODE_TOOLTIP: &str = "Object Interaction Mode: sets the object interaction mode";
const FACE_MASK: PaintMask =
    PaintMask { field: "use_paint_mask", icon: "FACESEL", tooltip: "Paint Mask: Face selection masking for painting" };
const VERTEX_MASK: PaintMask = PaintMask {
    field: "use_paint_mask_vertex",
    icon: "VERTEXSEL",
    tooltip: "Vertex Selection: Vertex selection masking for painting",
};
const TEXTURE_PAINT_MASKS: [PaintMask; 1] = [FACE_MASK];
const VERTEX_PAINT_MASKS: [PaintMask; 2] = [FACE_MASK, VERTEX_MASK];

const PARTICLE_SELECT_MODE_FIELD: &str = "ParticleEdit.select_mode";
const PARTICLE_SELECT_MODES: [(&str, &str, &str); 3] = [
    ("PATH", "PARTICLE_PATH", "Path: Path edit mode"),
    ("POINT", "PARTICLE_POINT", "Point: Point select mode"),
    ("TIP", "PARTICLE_TIP", "Tip: Tip select mode"),
];

#[derive(Clone, Copy)]
struct PaintMask {
    field: &'static str,
    icon: &'static str,
    tooltip: &'static str,
}

fn paint_masks_of(mode: ChromeMode) -> &'static [PaintMask] {
    match mode {
        ChromeMode::TexturePaint => &TEXTURE_PAINT_MASKS,
        ChromeMode::VertexPaint | ChromeMode::WeightPaint => &VERTEX_PAINT_MASKS,
        ChromeMode::Object
        | ChromeMode::Edit
        | ChromeMode::Sculpt
        | ChromeMode::Pose
        | ChromeMode::SculptCurves
        | ChromeMode::ParticleEdit
        | ChromeMode::SculptGreasePencil
        | ChromeMode::PaintGreasePencil
        | ChromeMode::WeightGreasePencil
        | ChromeMode::VertexGreasePencil => &[],
    }
}

fn mode_choices(snapshot: &ViewportChromeSnapshot) -> Vec<OperationChoice> {
    snapshot
        .available_modes
        .iter()
        .map(|mode| OperationChoice {
            option: ChoiceOption {
                identifier: mode.identifier().to_owned(),
                label: mode.title().to_owned(),
                icon: Some(mode.icon().to_owned()),
                tooltip: None,
                arrives: None,
            },
            operation: ChromeCommand::SetMode { mode: *mode }.into(),
        })
        .collect()
}

fn mode_dropdown(snapshot: &ViewportChromeSnapshot) -> BarOperation {
    let operation = PressedOperation::OpenChoices {
        menu: ChromeMenu::Named(MODE_MENU_ID.to_owned()),
        choices: mode_choices(snapshot),
    };

    chrome_pressed(ChromePress {
        operation,
        label: Some(snapshot.mode.title()),
        icon: Some(snapshot.mode.icon()),
        tooltip: MODE_TOOLTIP,
        look: RowLook::PLAIN.with_arrow().menu(),
    })
}

fn mesh_select_modes(snapshot: &ViewportChromeSnapshot) -> Vec<BarOperation> {
    MeshSelectKind::ALL
        .into_iter()
        .map(|kind| {
            icon_toggle_pressed(
                ChromeCommand::select_mesh_mode(kind, false, false).into(),
                kind.icon(),
                kind.tooltip(),
                snapshot.panels.flag(&kind.shown_path()),
            )
        })
        .collect()
}

fn paint_masks(snapshot: &ViewportChromeSnapshot) -> Vec<BarOperation> {
    let Some(active) = snapshot.panels.active_object.as_ref() else { return Vec::new() };

    paint_masks_of(snapshot.mode)
        .iter()
        .map(|mask| {
            let path = object_path(&active.name, &format!("data.{}", mask.field));

            icon_toggle_pressed(
                flip_command(snapshot, &path).into(),
                mask.icon,
                mask.tooltip,
                snapshot.panels.flag(&path),
            )
        })
        .collect()
}

fn header_3d_mode(snapshot: &ViewportChromeSnapshot) -> Option<BarOperation> {
    let edits_mesh = snapshot.mode == ChromeMode::Edit && snapshot.object_kind == Some(ChromeObjectKind::Mesh);
    let operations = if edits_mesh { mesh_select_modes(snapshot) } else { paint_masks(snapshot) };

    if operations.is_empty() {
        return None;
    }

    let shown = match snapshot.mode {
        ChromeMode::TexturePaint => operations,
        _ => vec![BarOperation::Each { operations }],
    };

    Some(BarOperation::Each { operations: shown })
}

fn particle_select_modes(snapshot: &ViewportChromeSnapshot) -> BarOperation {
    let chosen = snapshot.panels.choice(PARTICLE_SELECT_MODE_PATH);
    let operations = PARTICLE_SELECT_MODES
        .into_iter()
        .map(|(mode, icon, tooltip)| {
            let change = SettingChange::new(PARTICLE_SELECT_MODE_PATH, ShownValue::Choice(mode.to_owned()));

            icon_toggle_pressed(
                ChromeCommand::ChangeSetting { change }.into(),
                icon,
                tooltip,
                chosen.is_some_and(|chosen| chosen == mode),
            )
        })
        .collect();

    BarOperation::Each { operations }
}

pub fn left_operations(snapshot: &ViewportChromeSnapshot) -> Vec<(String, BarOperation)> {
    let mut operations = vec![
        (MODE_SET_OPERATOR.to_owned(), mode_dropdown(snapshot)),
        (PARTICLE_SELECT_MODE_FIELD.to_owned(), particle_select_modes(snapshot)),
    ];
    let header_3d_mode_key = PressedOperation::of_template(PanelTemplate::Header3dMode).control_id();

    operations.extend(header_3d_mode(snapshot).map(|modes| (header_3d_mode_key, modes)));
    operations.extend(snapshot.header_menus.iter().filter(|menu| menu.menu_id == NODE_TOOLS_MENU).map(|menu| {
        let listed = chrome_pressed(ChromePress {
            operation: PressedOperation::Menu { menu: menu.menu_id.clone() },
            label: Some(&menu.title),
            icon: None,
            tooltip: "",
            look: RowLook::PLAIN,
        });

        (PressedOperation::of_template(PanelTemplate::NodeOperatorAssetRootItems).control_id(), listed)
    }));
    operations.extend(snapshot.header_menus.iter().map(|menu| {
        let holds_node_tools = menu.menu_id == NODE_TOOLS_MENU;
        let key = PressedOperation::Menu { menu: menu.menu_id.clone() }.control_id();
        let opening = ChromeCommand::OpenMenu {
            menu: ChromeMenu::Recorded(menu.menu_id.clone()),
            options: Vec::new(),
            opener: None,
        };

        let pressed = chrome_pressed(ChromePress {
            operation: opening.into(),
            label: Some(if holds_node_tools { "" } else { &menu.title }),
            icon: holds_node_tools.then_some(NODE_TOOLS_ICON),
            tooltip: if holds_node_tools { NODE_TOOLS_TOOLTIP } else { "" },
            look: RowLook::PLAIN.flat().without_arrow().menu(),
        });

        (key, pressed)
    }));

    operations
}
