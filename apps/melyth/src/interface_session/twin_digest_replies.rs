use serde::Serialize;
use serde_json::Value;

#[derive(Serialize)]
pub(super) struct ObjectTransform {
    pub(super) location: Value,
    pub(super) rotation: Value,
    pub(super) scale: Value,
}

#[derive(Serialize)]
pub(super) struct EditMeshCounts<Count: Serialize> {
    pub(super) verts: Count,
    pub(super) edges: Count,
    pub(super) faces: Count,
}

#[derive(Serialize)]
pub(super) struct ReferenceViewReading {
    pub(super) perspective: &'static str,
    pub(super) distance: f64,
    pub(super) matrix: Vec<Vec<f64>>,
    pub(super) shading: String,
}

#[derive(Serialize)]
pub(super) struct AreaPoints {
    #[serde(rename = "type")]
    pub(super) space: String,
    pub(super) ui_type: String,
    pub(super) id: i64,
    pub(super) outer: [f32; 4],
    pub(super) frame: [f32; 4],
    pub(super) content: [f32; 4],
}

#[derive(Serialize)]
pub(super) struct MenuRowReading<'row> {
    pub(super) label: &'row str,
    pub(super) shortcut: Option<&'row str>,
    pub(super) enabled: bool,
    pub(super) checked: Option<bool>,
}

#[derive(Serialize)]
pub(super) struct OpenMenu<'menu> {
    pub(super) kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) title: Option<Option<&'menu str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) rows: Option<Vec<MenuRowReading<'menu>>>,
}

#[derive(Serialize)]
pub(super) struct TooltipReading {
    pub(super) lines: Vec<String>,
    pub(super) rect: [i64; 4],
}

#[derive(Serialize)]
pub(super) struct StatusTextReading<'bar> {
    pub(super) hints: Vec<&'bar str>,
    pub(super) description: Option<&'bar str>,
    pub(super) warning: Option<&'bar str>,
    pub(super) statistics: Option<&'bar str>,
    pub(super) info: String,
}

#[derive(Serialize)]
pub(super) struct KeyRouteReading<'route> {
    pub(super) keymap: &'route str,
    pub(super) operation: &'route str,
    pub(super) outcome: &'static str,
}

#[derive(Serialize)]
pub(super) struct RegionReading {
    #[serde(rename = "type")]
    pub(super) kind: &'static str,
    pub(super) alignment: &'static str,
    pub(super) rect: [i32; 4],
    pub(super) hidden: bool,
    pub(super) overlap: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) tabs: Option<Vec<&'static str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) active_tab: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) columns: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) labelled: Option<bool>,
}

#[derive(Serialize)]
pub(super) struct AreaRegions {
    #[serde(rename = "type")]
    pub(super) space: String,
    pub(super) ui_type: String,
    pub(super) rect: [i64; 4],
    pub(super) regions: Vec<RegionReading>,
}

#[derive(Serialize)]
pub(super) struct TwinDigest {
    pub(super) workspace: Option<String>,
    pub(super) windows: [Vec<Value>; 1],
    pub(super) areas: Vec<Value>,
    pub(super) regions: [Vec<AreaRegions>; 1],
    pub(super) mode: &'static str,
    pub(super) active: Option<String>,
    pub(super) selected: Vec<String>,
    pub(super) objects: Vec<String>,
    pub(super) transform: Option<ObjectTransform>,
    pub(super) edit_mesh: Option<Value>,
    pub(super) view: Option<ReferenceViewReading>,
    pub(super) properties_tab: Option<String>,
    pub(super) tool: Option<String>,
    pub(super) last_operator: Option<String>,
    pub(super) key_route: Option<Value>,
    pub(super) unrouted: Vec<String>,
    pub(super) operators_run: usize,
    pub(super) frame: Value,
    pub(super) dirty: bool,
    pub(super) open_menu: Vec<Value>,
    pub(super) tooltip: Option<TooltipReading>,
    pub(super) status_text: Option<Value>,
    pub(super) header_text: Option<String>,
    pub(super) undo_name: Option<String>,
    pub(super) cursor: String,
    pub(super) area_points: Vec<AreaPoints>,
    pub(super) glyph_boxes: Vec<[i64; 4]>,
    pub(super) view_animating: bool,
    pub(super) caret_blinks: bool,
    pub(super) caret_hidden: bool,
    pub(super) needs_paint: bool,
}

#[derive(Serialize)]
pub(super) struct ShownEditorArea {
    pub(super) area: i64,
}

pub(super) fn reading_value(typed: &impl Serialize) -> Value {
    serde_json::to_value(typed).unwrap_or(Value::Null)
}
