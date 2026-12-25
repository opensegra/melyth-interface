use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};
use melyth_interface_draw::point_rect::PointRect;

use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::node_editor::node_editor_colours::menu_field_back;
use crate::node_editor::node_editor_snapshot::{DrawnNode, ListedBlock, ReferenceChoices};
use crate::node_editor::node_painter::NodePainter;
use crate::node_editor::node_row_snapshot::{
    DrawnRow, GizmoMark, ReferenceKind, RowSetting, ShownNodeRowKind, VectorKind,
};
use crate::node_editor::node_value_path::{NodeValuePath, SocketSideWord};
use crate::node_editor::node_view::NodeView;
use crate::operations::node_editor_operator::{NodeEditorOperator, OwnedSocketEnd};
use crate::panels::panel_row::PanelRow;
use crate::panels::row_look::RowLook;

pub const ROW_MARGIN: f32 = 8.0;
pub const FONT_POINTS: f32 = 11.0;
pub const DETAILS_ZOOM_FLOOR: f32 = 0.2;
const CORNER_RADIUS: f32 = 4.0;
const GIZMO_ICON_SIDE: f32 = 16.0;
pub const LABEL_ROW: &str = include_str!("../../data/interface/forms/canvas_node_label.tsv");
pub const PANEL_HEADER_ROW: &str = include_str!("../../data/interface/forms/canvas_node_panel_header.tsv");
pub const PROPERTY_ROW: &str = include_str!("../../data/interface/forms/canvas_node_property.tsv");
pub const VECTOR_ROW: &str = include_str!("../../data/interface/forms/canvas_node_vector.tsv");
pub const COLOUR_ROW: &str = include_str!("../../data/interface/forms/canvas_node_colour.tsv");
pub const GIZMO_ROW: &str = include_str!("../../data/interface/forms/canvas_node_gizmo.tsv");
const OPERATION_KEY: &str = "operation";
const LOOK_KEY: &str = "look";
const SHOWN_TEXT: &str = "1";
const RIGHT_WORD: &str = "right";
const LARGEST_MAGNITUDE: f64 = 1.0e9;
const COMPONENT_LIMIT: usize = 4;

pub fn row_value_path(node: i32, row: &DrawnRow) -> Option<String> {
    let kind = row.setting.kind_word().to_owned();
    let path = match &row.kind {
        ShownNodeRowKind::Socket { socket, is_input } => NodeValuePath::Socket {
            node,
            side: if *is_input { SocketSideWord::Input } else { SocketSideWord::Output },
            kind,
            socket: socket.clone(),
        },
        ShownNodeRowKind::Property { name } => NodeValuePath::Property { node, kind, name: name.clone() },
        ShownNodeRowKind::Panel { .. } | ShownNodeRowKind::Label | ShownNodeRowKind::Widget => return None,
    };

    Some(path.to_path())
}

fn row_bounds(row: &DrawnRow) -> (f64, f64) {
    let minimum = row.minimum.unwrap_or(-LARGEST_MAGNITUDE);
    let maximum = row.maximum.unwrap_or(LARGEST_MAGNITUDE);

    (minimum, maximum)
}

pub fn number_control(row: &DrawnRow, is_integer: bool) -> PropertyControl {
    let (minimum, maximum) = row_bounds(row);
    let precision = if is_integer { 0 } else { 3 };
    let proportional = matches!(row.subtype.as_deref(), Some("FACTOR" | "PERCENTAGE"))
        && row.minimum.is_some()
        && row.maximum.is_some();

    if proportional {
        return PropertyControl::Slider {
            minimum,
            maximum,
            precision,
            unit: unit_token_of(row.subtype.as_deref()).map(str::to_owned),
        };
    }

    PropertyControl::Number {
        minimum,
        maximum,
        step: if is_integer { 1.0 } else { 0.1 },
        precision,
        unit: unit_token_of(row.subtype.as_deref()).map(str::to_owned),
        soft_range: None,
    }
}

fn unit_token_of(subtype: Option<&str>) -> Option<&'static str> {
    match subtype? {
        "ANGLE" | "EULER" => Some("ROTATION"),
        "PERCENTAGE" => Some("PERCENTAGE"),
        "DISTANCE" | "TRANSLATION" | "XYZ_LENGTH" => Some("LENGTH"),
        _ => None,
    }
}

pub fn reference_options(kind: ReferenceKind, references: &ReferenceChoices) -> Vec<ChoiceOption> {
    let listed: &[ListedBlock] = references.of_kind(kind);
    let mut options = Vec::with_capacity(listed.len() + 1);

    options.push(ChoiceOption {
        identifier: String::new(),
        label: "None".to_owned(),
        icon: None,
        tooltip: None,
        arrives: None,
    });
    options.extend(listed.iter().map(|block| ChoiceOption {
        identifier: block.id.to_string(),
        label: block.name.clone(),
        icon: None,
        tooltip: None,
        arrives: None,
    }));

    options
}

pub fn choice_of_row(row: &DrawnRow) -> Vec<ChoiceOption> {
    row.choices
        .iter()
        .map(|choice| ChoiceOption {
            identifier: choice.identifier.clone(),
            label: choice.name.clone(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect()
}

pub struct RowFrame<'frame> {
    pub view: &'frame NodeView,
    pub references: &'frame ReferenceChoices,
    pub visible: PointRect,
}

fn overlaps(first: PointRect, second: PointRect) -> bool {
    first.x < second.max_x() && second.x < first.max_x() && first.y < second.max_y() && second.y < first.max_y()
}

type SuppliedSetting = Option<(PropertyControl, ShownValue)>;

fn table_row(table: &str, snapshot: &AppWindowSnapshot) -> Option<PanelRow> {
    form_of_table(table, snapshot).panels.into_vec().into_iter().next()?.body.into_iter().next()
}

fn gizmo_snapshot(node: &DrawnNode, row: &DrawnRow, mark: GizmoMark) -> Option<AppWindowSnapshot> {
    let ShownNodeRowKind::Socket { socket, is_input } = &row.kind else { return None };
    if mark != GizmoMark::Pin {
        return Some(AppWindowSnapshot::default());
    }

    let operator = NodeEditorOperator::PinGizmo {
        socket: OwnedSocketEnd { node: node.identifier, socket: socket.clone() },
        is_input: *is_input,
        pinned: !row.pinned,
    };
    let snapshot = AppWindowSnapshot::of_texts(&[("pin", SHOWN_TEXT)], vec![(OPERATION_KEY, operator.into())]);

    Some(snapshot.with_look(LOOK_KEY, RowLook::PLAIN.flat().pressed(row.pinned)))
}

fn panel_header_snapshot(node: &DrawnNode, row: &DrawnRow, panel: &str, expanded: bool) -> AppWindowSnapshot {
    let operator = NodeEditorOperator::SetPanelOpen { node: node.identifier, panel: panel.to_owned(), open: !expanded };
    let chevron = if expanded { "DOWNARROW_HLT" } else { "RIGHTARROW" };
    let texts = [
        ("inactive", if row.inactive { SHOWN_TEXT } else { "" }),
        ("label", row.title.as_str()),
        ("icon", chevron),
        ("enabled", if panel.is_empty() { "" } else { SHOWN_TEXT }),
    ];
    let snapshot = AppWindowSnapshot::of_texts(&texts, vec![(OPERATION_KEY, operator.into())]);

    snapshot.with_look(LOOK_KEY, RowLook::PLAIN.flat().text_left())
}

fn setting_table<'row>(row: &'row DrawnRow, frame: &RowFrame<'_>) -> (&'static str, &'row str, SuppliedSetting) {
    let title = row.title.as_str();

    match &row.setting {
        RowSetting::Absent => (LABEL_ROW, title, None),
        RowSetting::Flag(flag) => (PROPERTY_ROW, title, Some((PropertyControl::Toggle, ShownValue::Flag(*flag)))),
        RowSetting::Real(number) => {
            (PROPERTY_ROW, title, Some((number_control(row, false), ShownValue::Real(*number))))
        }
        RowSetting::Whole(number) => {
            (PROPERTY_ROW, title, Some((number_control(row, true), ShownValue::Whole(*number))))
        }
        RowSetting::Reals { numbers, kind } => {
            let (minimum, maximum) = row_bounds(row);
            let is_integer = *kind == VectorKind::Whole;
            let control = PropertyControl::Vector {
                length: numbers.len().min(COMPONENT_LIMIT) as u8,
                minimum,
                maximum,
                precision: if is_integer { 0 } else { 3 },
                unit: unit_token_of(row.subtype.as_deref()).map(str::to_owned),
            };

            (VECTOR_ROW, title, Some((control, ShownValue::Reals(numbers.clone()))))
        }
        RowSetting::Colour(components) => {
            let reals = components.iter().map(|component| f64::from(*component)).collect();

            (COLOUR_ROW, title, Some((PropertyControl::Colour { has_alpha: true }, ShownValue::Reals(reals))))
        }
        RowSetting::Text(text) => (PROPERTY_ROW, title, Some((PropertyControl::Text, ShownValue::Text(text.clone())))),
        RowSetting::Choice(choice) => {
            let control = PropertyControl::Choice { options: choice_of_row(row), expanded: false };

            (PROPERTY_ROW, "", Some((control, ShownValue::Choice(choice.clone()))))
        }
        RowSetting::Reference { kind, id } => {
            let control =
                PropertyControl::Choice { options: reference_options(*kind, frame.references), expanded: false };
            let current = ShownValue::Choice(id.map(|id| id.to_string()).unwrap_or_default());

            (PROPERTY_ROW, "", Some((control, current)))
        }
    }
}

impl NodePainter<'_> {
    pub fn paint_node_row(&mut self, node: &DrawnNode, row: &DrawnRow, frame: &RowFrame<'_>) {
        let view = frame.view;
        let zoom = view.zoom;
        let band = view.region_rect_of_band(
            node.rect.left + ROW_MARGIN,
            row.top,
            node.rect.width - 2.0 * ROW_MARGIN,
            row.height,
        );
        if !overlaps(band, frame.visible) {
            return;
        }

        let line_height = self.metrics().row_height_points() * zoom;
        let first_line = PointRect::new(band.x, band.y, band.width, line_height.min(band.height));
        let gizmo_side = if row.gizmo.is_some() { GIZMO_ICON_SIDE * zoom } else { 0.0 };
        let field_width = if row.gizmo.is_some() { band.width - gizmo_side - 2.0 * zoom } else { band.width };
        let field_band = PointRect::new(band.x, band.y, field_width, band.height);

        if let Some(gizmo) = row.gizmo.and_then(|mark| gizmo_snapshot(node, row, mark)) {
            let side_rect = PointRect::new(band.max_x() - gizmo_side, first_line.y, gizmo_side, first_line.height);

            if let Some(gizmo_row) = table_row(GIZMO_ROW, &gizmo) {
                self.place_row(&gizmo_row, side_rect, zoom);
            }
        }

        let inactive = if row.inactive { SHOWN_TEXT } else { "" };
        let (table, snapshot, fills_band) = match &row.kind {
            ShownNodeRowKind::Panel { panel, expanded } => {
                (PANEL_HEADER_ROW, panel_header_snapshot(node, row, panel, *expanded), false)
            }
            ShownNodeRowKind::Label => {
                let texts = [("inactive", inactive), ("label", row.title.as_str())];

                (LABEL_ROW, AppWindowSnapshot::of_texts(&texts, Vec::new()), false)
            }
            ShownNodeRowKind::Widget => {
                self.push_rounded(band, CORNER_RADIUS * zoom, menu_field_back(), self.theme.menu.outline);
                return;
            }
            ShownNodeRowKind::Socket { .. } | ShownNodeRowKind::Property { .. } => {
                let Some(path) = row_value_path(node.identifier, row) else { return };

                let is_input_side = !matches!(row.kind, ShownNodeRowKind::Socket { is_input: false, .. });
                let (table, label, setting) = setting_table(row, frame);
                let alignment = if is_input_side { "" } else { RIGHT_WORD };
                let texts =
                    [("inactive", inactive), ("label", label), ("path", path.as_str()), ("alignment", alignment)];
                let mut snapshot = AppWindowSnapshot::of_texts(&texts, Vec::new());

                if let Some((control, shown)) = setting {
                    snapshot.controls.insert(path.clone(), control);
                    self.show_value(&path, shown);
                }

                (table, snapshot, true)
            }
        };
        let Some(shown_row) = table_row(table, &snapshot) else { return };

        let rect = if fills_band { field_band } else { first_line };

        self.place_row(&shown_row, rect, zoom);
    }
}
