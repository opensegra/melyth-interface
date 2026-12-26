use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::io::export::property::PropertyPath;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::outliner::shown_property_standings::shown_property_standings;
use melyth_interface::region::live_property::LiveProperty;
use melyth_interface::region::live_property_reading::live_property_of;
use melyth_interface::region::melyth_region_content::{active_collection_name, viewport_mode_of};
use melyth_interface::region::melyth_region_properties::{
    BRUSH_ICON, OBJECT_STRUCT_ICON, active_strip_crumb, navigation_of, shown_part_of,
};
use melyth_interface::region::parent_inverse_content::add_parent_inverse;
use melyth_interface::region::properties_editor::PropertiesEditor;
use melyth_interface::view_state::properties_subject::PropertiesSubject;
use melyth_interface::viewport_chrome::melyth_viewport_chrome_snapshot::SCENE_COLLECTION_NAME;
use melyth_screen_values::screen_layout::editor_kind::PropertiesTab;
use melyth_screen_values::screen_layout::properties_context_path::{
    PropertiesContext, PropertiesCrumb, PropertiesObjectFacts,
};
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;

pub mod image_paint_content;

pub mod melyth_region_brush_subject;

pub mod melyth_region_content;

pub mod melyth_region_lists;

pub mod melyth_region_node_view;

pub mod melyth_region_physics_commands;

pub fn refresh_properties_values(editor: &mut PropertiesEditor, melyth: &mut MelythEngine, tab: &str) -> bool {
    let published = melyth.engine.published_snapshot();
    let revision = published.project_revision();

    let subject = PropertiesSubject { tab: tab.to_owned(), ..editor.shown_subject() };

    editor.request_tab(tab);
    refresh_properties_editor(editor, &*published, &subject);

    if editor.active_panels_mut().is_none() {
        return false;
    }

    read_every_shown_value(editor, &*published, revision);

    true
}

fn shown_property_of(editor: &PropertiesEditor, engine: &dyn SnapshotReads, path: &str) -> LiveProperty {
    editor.preference_row(path).unwrap_or_else(|| live_property_of(engine, path))
}

pub fn read_every_shown_value(editor: &mut PropertiesEditor, engine: &dyn SnapshotReads, revision: u64) {
    resolve_path_reads(editor, engine);
    editor.note_values_read_through(revision);

    refresh_shown_standings(editor, engine);

    let Some(panels) = editor.active_panels_mut() else { return };

    if !panels.needs_values(revision) {
        return;
    }

    let paths = panels.property_paths().to_vec();
    let live = paths
        .into_iter()
        .map(|path| {
            let property = shown_property_of(editor, engine, &path);

            (path, property)
        })
        .collect();

    if let Some(panels) = editor.active_panels_mut() {
        panels.adopt_values(revision, live);
    }
}

pub fn read_changed_values(
    editor: &mut PropertiesEditor,
    engine: &dyn SnapshotReads,
    revision: u64,
    changed: &[FieldKey],
) {
    resolve_path_reads(editor, engine);
    editor.note_values_read_through(revision);

    refresh_shown_standings(editor, engine);

    let reached = editor.paths_reached_by(changed);
    if reached.is_empty() {
        return;
    }

    let live = reached
        .into_iter()
        .map(|path| {
            let property = shown_property_of(editor, engine, &path);

            (path, property)
        })
        .collect();

    editor.adopt_changed_values(revision, live, changed);
}

fn refresh_shown_standings(editor: &mut PropertiesEditor, engine: &dyn SnapshotReads) {
    let Some(panels) = editor.active_panels_mut() else { return };

    let paths = panels.property_paths().to_vec();

    panels.adopt_standings(shown_property_standings(engine, paths));
}

fn resolve_path_reads(editor: &mut PropertiesEditor, engine: &dyn SnapshotReads) {
    let Some(paths) = editor.paths_needing_reads() else { return };

    let resolved = paths
        .into_iter()
        .map(|path| {
            let keys = PropertyPath::parse(&path).map(|parsed| engine.property_keys(&parsed)).unwrap_or_default();

            (path, keys)
        })
        .collect();

    editor.adopt_path_reads(resolved);
}

pub fn refresh_properties_editor(
    editor: &mut PropertiesEditor,
    engine: &dyn SnapshotReads,
    subject: &PropertiesSubject,
) -> bool {
    let part = shown_part_of(engine, editor, subject);
    let chosen_texture_user = editor.chosen_texture_user().map(str::to_owned);
    let mut content = melyth_region_content::properties_content_of(engine, part, chosen_texture_user.as_deref());

    add_parent_inverse(engine, part, editor.matrix_rotation_mode(), &mut content);

    let context = properties_context_of(engine, part, !content.texture_users.is_empty());
    let navigation = navigation_of(&context, subject);
    let content_changed = editor.set_content(content);
    let chosen = editor.chosen_properties_tab().unwrap_or(PropertiesTab::Object);
    let previous = editor.shown_properties_tab();

    let shown = PropertiesTab::shown(chosen, previous, &context, &subject.hidden);
    let navigation_changed = editor.set_navigation(Some(navigation));
    let tab_changed = editor.show_tab(shown.id());

    navigation_changed || tab_changed || content_changed
}

fn scene_collection_title(engine: &dyn SnapshotReads) -> Option<String> {
    engine.active_scene_id().map(|_| SCENE_COLLECTION_NAME.to_owned())
}

fn properties_context_of(
    engine: &dyn SnapshotReads,
    part: Option<PartId>,
    has_texture_user: bool,
) -> PropertiesContext {
    let part = part.and_then(|id| engine.object_facts(id));
    let collection = active_collection_name(engine).or_else(|| scene_collection_title(engine));
    let mode = viewport_mode_of(engine);
    let tool = mode.uses_brushes().then(|| PropertiesCrumb { icon: BRUSH_ICON.to_owned(), title: "Brush".to_owned() });
    let active_strip = active_strip_crumb(engine);
    let Some(part) = part else {
        return PropertiesContext {
            object: None,
            object_data: None,
            collection,
            tool,
            object_facts: None,
            has_texture_user,
            active_strip,
        };
    };

    let kind = &part.kind;
    let object_data = kind.data_title().map(|data_title| PropertiesCrumb {
        icon: kind.data_icon().unwrap_or_default().to_owned(),
        title: part.mesh_name.clone().unwrap_or_else(|| data_title.to_owned()),
    });
    let holds_bone = part.armature.as_ref().is_some_and(|armature| armature.active_bone.is_some());
    let facts = PropertiesObjectFacts {
        holds_modifiers: kind.holds_modifiers(),
        holds_shader_effects: kind.grease_pencil().is_some(),
        holds_particles: kind.holds_particles(),
        holds_materials: kind.holds_materials(),
        is_light_or_camera: kind.is_light_or_camera(),
        holds_bone,
        holds_pose_bone: holds_bone && mode != ViewportMode::Edit,
    };

    PropertiesContext {
        object: Some(PropertiesCrumb { icon: OBJECT_STRUCT_ICON.to_owned(), title: part.name }),
        object_data,
        collection,
        tool,
        object_facts: Some(facts),
        has_texture_user,
        active_strip,
    }
}
