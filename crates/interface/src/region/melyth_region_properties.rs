use crate::region::properties_editor::PropertiesEditor;
use crate::region::properties_navigation::{ContextCrumb, NavigationTab, PropertiesNavigation};
use crate::view_state::properties_subject::PropertiesSubject;
use melyth_action_values::document::part::id::PartId;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_screen_values::screen_layout::editor_kind::PropertiesTab;
use melyth_screen_values::screen_layout::properties_context_path::{PropertiesContext, PropertiesCrumb};

pub const BRUSH_ICON: &str = "BRUSH_DATA";

pub const OBJECT_STRUCT_ICON: &str = "OBJECT_DATA";

pub const STRIP_ICON: &str = "SEQ_SEQUENCER";

pub fn active_strip_crumb(engine: &EngineSnapshot) -> Option<PropertiesCrumb> {
    let editor = engine.project().active_scene()?.sequence_editor.as_ref()?;
    let active = editor.active_strip?;
    let strip = editor.strips.by_id(active)?;

    Some(PropertiesCrumb { icon: STRIP_ICON.to_owned(), title: strip.name.clone() })
}

pub fn shown_part_of(
    engine: &EngineSnapshot,
    editor: &mut PropertiesEditor,
    subject: &PropertiesSubject,
) -> Option<PartId> {
    let project = engine.project();
    let holds = |id: u64| project.parts().contains_id(PartId(id));

    if let Some(pinned) = editor.pinned_part().filter(|pinned| !holds(*pinned)) {
        editor.forget_pin_of(pinned);
    }

    let shown_id = editor
        .pinned_part()
        .or_else(|| subject.pinned.filter(|pinned| holds(*pinned)))
        .or(project.active_part().map(|active| active.0));

    shown_id.and_then(|id| project.parts().by_id(PartId(id))).map(|part| part.id)
}

pub fn navigation_of(context: &PropertiesContext, subject: &PropertiesSubject) -> PropertiesNavigation {
    let groups = PropertiesTab::available(context, &subject.hidden)
        .into_iter()
        .map(|group| {
            group
                .into_iter()
                .map(|tab| NavigationTab {
                    tab,
                    id: tab.id().to_owned(),
                    title: tab.title().to_owned(),
                    icon: tab_icon_of(tab, context),
                    dimmed: subject.dimmed.contains(tab.id()),
                    crumbs: tab
                        .context_path(context)
                        .into_iter()
                        .map(|crumb| ContextCrumb { icon: crumb.icon, title: crumb.title })
                        .collect(),
                })
                .collect()
        })
        .collect();

    PropertiesNavigation {
        groups,
        rail_width_points: subject.rail_width_points,
        context_height_points: subject.context_height_points,
        rail_on_right: subject.rail_on_right,
    }
}

pub fn tab_icon_of(tab: PropertiesTab, context: &PropertiesContext) -> String {
    if tab == PropertiesTab::Data {
        return context.object_data.as_ref().map_or_else(|| tab.icon().to_owned(), |crumb| crumb.icon.clone());
    }

    tab.icon().to_owned()
}
