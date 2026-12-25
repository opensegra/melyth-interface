use std::collections::{BTreeSet, HashMap};

use melyth_action_values::document::reference::ReferenceId;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, LabelTone};

use crate::app_windows::app_window_snapshot::{AppWindowSnapshot, ListedEntry};
use crate::app_windows::form_table::form_of_table;
use crate::fields::panel_field::{PanelField, REFERENCE_SIDEBAR_FIELD_OWNER, local_field_key};
use crate::panels::panel_row::{PanelLayout, PanelRow, RegionLayout};
use crate::reference_editor::reference_sidebar_control::SIDEBAR_PREFIX;
use crate::reference_editor::reference_sidebar_field::ReferenceSidebarField;
use crate::reference_editor::reference_snapshot::{JointShown, ReferenceEditorSnapshot, ReferenceShown};
use crate::reference_editor::reference_view_state::{
    ALIGN_MODE, CUT_OUT_MODE, GRID_ROW_CHOICES, NET_MODE, OutlineSelect, RIG_MODE, ReferenceViewState,
};
use melyth_connection_values::joint_side::JointSide;

const SIDEBAR_FORM: &str = include_str!("../../data/interface/forms/reference_sidebar.tsv");
const CLOSED_PREFIX: &str = "closed.";
const TONE_PREFIX: &str = "tone.";
const OPTIONS_PREFIX: &str = "options.";

pub struct ReferenceSidebarContent {
    pub layout: RegionLayout,
    pub values: HashMap<String, ShownValue>,
    pub fields: Vec<ReferenceSidebarField>,
}

fn tone_word(tone: LabelTone) -> &'static str {
    match tone {
        LabelTone::Info => "info",
        LabelTone::Warning => "warning",
        LabelTone::Error => "error",
        LabelTone::Dimmed => "dimmed",
        _ => "normal",
    }
}

fn listed(id: String, label: &str, detail: String) -> ListedEntry {
    ListedEntry { id, label: label.to_owned(), detail, enabled: true, picture: 0 }
}

fn option_entries(options: &[ChoiceOption]) -> Vec<ListedEntry> {
    options.iter().map(|option| listed(option.identifier.clone(), &option.label, String::new())).collect()
}

struct SidebarValues {
    shown: AppWindowSnapshot,
}

impl SidebarValues {
    fn set(&mut self, path: &str, shown: ShownValue) {
        self.shown.values.insert(path.to_owned(), shown);
    }

    fn flag(&mut self, path: &str, on: bool) {
        self.set(path, ShownValue::Flag(on));
    }

    fn control(&mut self, control: &str, shown: ShownValue) {
        self.set(&format!("{SIDEBAR_PREFIX}{control}"), shown);
    }

    fn text(&mut self, key: &str, text: &str) {
        self.shown.texts.insert(key.to_owned(), text.to_owned());
    }

    fn list(&mut self, name: &str, entries: Vec<ListedEntry>) {
        self.shown.lists.insert(name.to_owned(), entries.into());
    }

    fn toned(&mut self, id: &str, tone: LabelTone) {
        self.text(&format!("{TONE_PREFIX}{id}"), tone_word(tone));
    }
}

fn grid_values(values: &mut SidebarValues, state: &ReferenceViewState, reference: Option<&ReferenceShown>) {
    let rows = GRID_ROW_CHOICES.iter().map(|rows| listed(rows.to_string(), &rows.to_string(), String::new())).collect();

    values.list(&format!("{OPTIONS_PREFIX}grid_rows"), rows);
    values.control("show_grid", ShownValue::Flag(state.shows_grid));
    values.control("rows", ShownValue::Choice(state.grid_rows.to_string()));
    values.control("snap_to_grid", ShownValue::Flag(state.snaps_to_grid));
    values.flag("grid.aligned", reference.is_some_and(|reference| reference.guides.is_some()));
}

fn image_values(values: &mut SidebarValues, snapshot: &ReferenceEditorSnapshot) {
    let references = snapshot
        .references
        .iter()
        .map(|reference| ListedEntry {
            picture: reference.picture.0,
            ..listed(
                reference.id.to_string(),
                &reference.name,
                format!("{} \u{d7} {} px", reference.width_pixels, reference.height_pixels),
            )
        })
        .collect();

    values.list("references", references);
    values.list(&format!("{OPTIONS_PREFIX}views"), option_entries(&snapshot.view_choices));

    for reference in &snapshot.references {
        let id = reference.id;

        values.control(&format!("view.{id}"), ShownValue::Choice(reference.view_id.clone()));
        values.control(&format!("height.{id}"), ShownValue::Real(reference.height_metres));
        values.control(&format!("u.{id}"), ShownValue::Real(reference.offset_u));
        values.control(&format!("v.{id}"), ShownValue::Real(reference.offset_v));
        values.control(&format!("flip.{id}"), ShownValue::Flag(reference.flip));
    }
}

fn cut_out_values(
    values: &mut SidebarValues,
    snapshot: &ReferenceEditorSnapshot,
    state: &ReferenceViewState,
    reference: Option<&ReferenceShown>,
) {
    let outline = snapshot.outline.as_ref();
    let closed = outline.is_some_and(|outline| outline.closed);
    let status = outline.map_or("Not started", |outline| if outline.closed { "Closed" } else { "Open" });
    let statuses = snapshot
        .outline_statuses
        .iter()
        .enumerate()
        .map(|(index, status)| {
            let (shown, tone) = match status.closed {
                None => ("\u{2014}", LabelTone::Dimmed),
                Some(true) => ("Closed", LabelTone::Info),
                Some(false) => ("Open", LabelTone::Warning),
            };
            let id = format!("status.{index}");

            values.toned(&id, tone);

            listed(id, &status.label, shown.to_owned())
        })
        .collect();

    match (&snapshot.part, reference) {
        (Some(part), _) if !part.is_mesh => {
            values.text("cut.not_mesh", &format!("{} is not a mesh, so it has nothing to cut out.", part.name));
            values.flag("sheet.opening", true);
        }
        (Some(part), Some(reference)) => {
            values.flag("cut.active", true);
            values.text("cut.title", &format!("{} on {}", part.name, reference.name));
            values.control("hide_background", ShownValue::Flag(reference.background_hidden));
        }
        _ => {}
    }

    values.list("cut.statuses", statuses);
    values.flag("cut.closed", closed);
    values.flag("cut.has_outline", outline.is_some());
    values.text("cut.points", &outline.map_or(0, |outline| outline.points.len()).to_string());
    values.text("cut.status", status);
    values.control("lasso", ShownValue::Flag(state.outline_select == Some(OutlineSelect::Lasso)));
    values.control("box", ShownValue::Flag(state.outline_select == Some(OutlineSelect::Box)));
    values.control("magnetic_lasso", ShownValue::Flag(state.traces_magnetically));
}

fn align_values(values: &mut SidebarValues, snapshot: &ReferenceEditorSnapshot, state: &ReferenceViewState) {
    let views = snapshot
        .alignments
        .iter()
        .enumerate()
        .map(|(index, alignment)| {
            let (shown, tone) = match (alignment.top_or_bottom, alignment.aligned) {
                (true, true) => ("Placed from front and side", LabelTone::Info),
                (true, false) => ("Not placed", LabelTone::Warning),
                (false, true) => ("Aligned", LabelTone::Info),
                (false, false) => ("Not aligned", LabelTone::Warning),
            };
            let id = format!("align.{index}");

            values.toned(&id, tone);

            listed(id, &alignment.label, shown.to_owned())
        })
        .collect();

    values.flag("sheet.opening", true);
    values.list("align.views", views);
    values.control(
        "real_height",
        ShownValue::Real(snapshot.aligned_height_metres.map_or(state.real_height_metres, f64::from)),
    );
}

fn short_joint_title(title: &str) -> String {
    let stripped = title.replace("Left ", "").replace("Right ", "");
    let mut characters = stripped.chars();

    match characters.next() {
        Some(first) => first.to_uppercase().chain(characters).collect(),
        None => String::new(),
    }
}

fn joint_row_trailing(joint: &JointShown) -> (String, LabelTone) {
    let check = joint.check.unwrap_or_default();

    match check.height_disagreement_cm {
        Some(disagreement) => {
            (format!("⚠ {disagreement:.1} cm  {} of {}", check.placed_views, check.seen_views), LabelTone::Warning)
        }
        None if check.solved => {
            let error = check.view_error_px.map_or(String::new(), |error_px| format!("{error_px:.1} px "));

            (format!("✓ {error} {} of {}", check.placed_views, check.seen_views), LabelTone::Info)
        }
        None => (
            format!("{} of {}", check.placed_views, check.seen_views),
            if joint.mark.is_some() { LabelTone::Dimmed } else { LabelTone::Warning },
        ),
    }
}

fn joint_entry(values: &mut SidebarValues, joint: &JointShown, state: &ReferenceViewState) -> ListedEntry {
    let (trailing, tone) = joint_row_trailing(joint);
    let selected = state.active_joint.as_deref() == Some(joint.name.as_str());

    values.toned(&format!("joint.{}", joint.name), tone);
    values.control(&format!("joint.{}", joint.name), ShownValue::Flag(selected));

    listed(joint.name.clone(), &short_joint_title(&joint.title), trailing)
}

fn fraction_text(done: usize, wanted: usize) -> String {
    (done as f32 / wanted.max(1) as f32).to_string()
}

fn rig_values(values: &mut SidebarValues, snapshot: &ReferenceEditorSnapshot, state: &ReferenceViewState) {
    let seen = snapshot.joints.iter().filter(|joint| joint.mark.is_some()).count();
    let measured = snapshot.joints.iter().filter(|joint| joint.width.is_some()).count();

    values.flag("rig.skeleton", snapshot.has_skeleton);
    values.flag("rig.aligned", snapshot.aligned_height_metres.is_some());
    values.flag("rig.checklist", snapshot.has_checklist);
    values.flag("rig.next", snapshot.next_joint.is_some());
    values.text("rig.next_prompt", snapshot.next_joint.as_ref().map_or("", |next| next.prompt.as_str()));
    values.text("rig.placed", &format!("{} of {} placed", snapshot.placed_joints, snapshot.required_joints));
    values.text("rig.placed_fraction", &fraction_text(snapshot.placed_joints, snapshot.required_joints));
    values.text("rig.measured", &format!("{measured} of {seen} joints measured on this view"));
    values.text("rig.measured_fraction", &fraction_text(measured, seen));
    values.control("measure_widths", ShownValue::Flag(state.measuring_widths));

    for (name, side) in [("centre", JointSide::Centre), ("left", JointSide::Left), ("right", JointSide::Right)] {
        let joints = snapshot
            .joints
            .iter()
            .filter(|joint| joint.side == side)
            .map(|joint| joint_entry(values, joint, state))
            .collect();

        values.list(&format!("rig.joints.{name}"), joints);
    }
}

fn net_values(values: &mut SidebarValues, snapshot: &ReferenceEditorSnapshot, state: &ReferenceViewState) {
    let bones = snapshot
        .cages
        .iter()
        .map(|cage| {
            let selected = state.active_bone.as_deref() == Some(cage.bone.as_str());

            values.control(&format!("bone.{}", cage.bone), ShownValue::Flag(selected));

            listed(cage.bone.clone(), &cage.title, format!("{} rings", cage.rings_along.len()))
        })
        .collect();
    let active = state.active_bone.as_deref().and_then(|bone| snapshot.cages.iter().find(|cage| cage.bone == bone));

    values.flag("net.skeleton", snapshot.has_skeleton);
    values.text("net.wrapped", &format!("{} bones wrapped", snapshot.cages.len()));
    values.list("net.bones", bones);

    if let Some(cage) = active {
        let removable = cage.rings_along.len() > 2;
        let rings = cage
            .rings_along
            .iter()
            .enumerate()
            .map(|(index, along)| ListedEntry {
                enabled: removable,
                ..listed(index.to_string(), &format!("Ring at {}%", (along * 100.0).round() as i64), String::new())
            })
            .collect();

        values.flag("net.cage", true);
        values.text("cage.title", &cage.section_title);
        values.text("cage.bone", &cage.bone);
        values.list("net.rings", rings);
    }
}

fn typed_fields(rows: &mut [PanelRow], fields: &mut Vec<ReferenceSidebarField>) {
    for row in rows {
        match row {
            PanelRow::Property { field, .. } => {
                let Some(typed) = field.path().strip_prefix(SIDEBAR_PREFIX).and_then(ReferenceSidebarField::parsed)
                else {
                    continue;
                };

                let index = u32::try_from(fields.len()).unwrap_or(u32::MAX);

                *field = PanelField::owned(local_field_key(REFERENCE_SIDEBAR_FIELD_OWNER, index), field.path());
                fields.push(typed);
            }
            PanelRow::Row { children, .. }
            | PanelRow::Column { children, .. }
            | PanelRow::Split { children, .. }
            | PanelRow::Boxed { children }
            | PanelRow::Tooltip { children, .. }
            | PanelRow::Inactive { children }
            | PanelRow::Pulldown { children } => typed_fields(children, fields),
            _ => {}
        }
    }
}

fn typed_panel_fields(panels: &mut [PanelLayout], fields: &mut Vec<ReferenceSidebarField>) {
    for panel in panels {
        typed_fields(&mut panel.body, fields);
        typed_panel_fields(&mut panel.children, fields);
    }
}

pub fn reference_sidebar_content(
    snapshot: &ReferenceEditorSnapshot,
    state: &ReferenceViewState,
    closed: &BTreeSet<String>,
) -> ReferenceSidebarContent {
    let reference = state.active_reference.and_then(|id| snapshot.reference(ReferenceId(id)));
    let mode = state.mode.as_str();
    let mut values = SidebarValues { shown: AppWindowSnapshot::default() };

    for panel in closed {
        values.flag(&format!("{CLOSED_PREFIX}{panel}"), true);
    }

    values.flag("sheet.reference", reference.is_some());
    grid_values(&mut values, state, reference);

    match mode {
        CUT_OUT_MODE => cut_out_values(&mut values, snapshot, state, reference),
        ALIGN_MODE => align_values(&mut values, snapshot, state),
        RIG_MODE => rig_values(&mut values, snapshot, state),
        NET_MODE => net_values(&mut values, snapshot, state),
        _ => {
            values.flag("sheet.opening", snapshot.references.is_empty());
            image_values(&mut values, snapshot);
        }
    }

    for (flag, shown_mode) in
        [("mode.cut_out", CUT_OUT_MODE), ("mode.align", ALIGN_MODE), ("mode.rig", RIG_MODE), ("mode.net", NET_MODE)]
    {
        values.flag(flag, mode == shown_mode);
    }

    values.flag("mode.image", ![CUT_OUT_MODE, ALIGN_MODE, RIG_MODE, NET_MODE].contains(&mode));

    let mut layout = form_of_table(SIDEBAR_FORM, &values.shown);
    let mut fields = Vec::new();

    typed_panel_fields(&mut layout.panels, &mut fields);

    ReferenceSidebarContent { layout, values: values.shown.values, fields }
}

pub fn widest_gap_middle(rings_along: &[f32]) -> f32 {
    rings_along
        .windows(2)
        .map(|pair| (pair[0], pair[1] - pair[0]))
        .max_by(|first, second| first.1.total_cmp(&second.1))
        .map_or(0.5, |(start, length)| start + length / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reference_editor::reference_snapshot::JointCheckShown;

    #[test]
    fn a_solved_joint_shows_its_error_in_the_shown_view_in_pixels() {
        let check = JointCheckShown { placed_views: 2, seen_views: 2, solved: true, ..JointCheckShown::default() };
        let mut joint = JointShown { check: Some(check), ..JointShown::default() };

        assert_eq!(joint_row_trailing(&joint), ("✓  2 of 2".to_owned(), LabelTone::Info));

        joint.check = Some(JointCheckShown { view_error_px: Some(10.04), ..check });

        assert_eq!(joint_row_trailing(&joint), ("✓ 10.0 px  2 of 2".to_owned(), LabelTone::Info));
    }

    fn panel_ids(content: &ReferenceSidebarContent) -> Vec<String> {
        content.layout.panels.iter().map(|panel| panel.id.clone()).collect()
    }

    #[test]
    fn each_mode_loads_its_panels_from_the_sidebar_table_in_table_order() {
        let snapshot = ReferenceEditorSnapshot::default();
        let shown =
            |mode: &str| reference_sidebar_content(&snapshot, &ReferenceViewState::showing(mode), &BTreeSet::new());
        let align = shown(ALIGN_MODE);

        assert_eq!(panel_ids(&align), ["REFERENCE_PT_opening", "REFERENCE_PT_Views", "REFERENCE_PT_Guides"]);
        assert_eq!(align.fields, [ReferenceSidebarField::RealHeight]);
        assert_eq!(panel_ids(&shown(CUT_OUT_MODE)), ["REFERENCE_PT_Pen"]);
        assert_eq!(panel_ids(&shown(RIG_MODE)), ["REFERENCE_PT_Skeleton"]);
        assert_eq!(panel_ids(&shown(NET_MODE)), ["REFERENCE_PT_Net"]);
    }

    #[test]
    fn a_closed_panel_stays_closed() {
        let closed = BTreeSet::from(["REFERENCE_PT_Guides".to_owned()]);
        let content = reference_sidebar_content(
            &ReferenceEditorSnapshot::default(),
            &ReferenceViewState::showing(ALIGN_MODE),
            &closed,
        );

        assert!(content.layout.panels.iter().any(|panel| panel.id == "REFERENCE_PT_Guides" && panel.closed));
    }
}
