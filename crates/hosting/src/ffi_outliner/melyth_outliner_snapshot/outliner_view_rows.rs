use melyth_action_values::data_keys::DataKey;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::rigging::collection::CollectionId;
use melyth_actions::outliner_view::OutlinerView;
use melyth_actions::outliner_view::outliner_element::OutlinerSelectable;
use melyth_actions::outliner_view::outliner_settings::OutlinerObjectState;
use melyth_interface::outliner::outliner_filter_entries::displays_shown;
use melyth_interface::outliner::outliner_filter_entries::filter_entries;
use melyth_interface::outliner::outliner_operator::{COLUMN_COUNT, OutlinerColumn};
use melyth_interface::outliner::outliner_press_plans::outliner_own_selection;
use melyth_interface::outliner::outliner_row_targets::RowTarget;
use melyth_interface::outliner::outliner_row_targets::collection_icon;
use melyth_interface::outliner::outliner_row_targets::icon_of;
use melyth_interface::outliner::outliner_row_targets::kind_of;
use melyth_interface::outliner::outliner_row_targets::last_key;
use melyth_interface::outliner::outliner_row_targets::name_of;
use melyth_interface::outliner::outliner_row_targets::object_data_icon;
use melyth_interface::outliner::outliner_row_targets::object_icon;
use melyth_interface::outliner::outliner_row_targets::object_name;
use melyth_interface::outliner::outliner_row_targets::parse_row_target;
use melyth_interface::outliner::outliner_snapshot::{
    CollapsedIcon, OutlinerMessage, OutlinerSnapshot, ShownOutlinerRow,
};
use melyth_interface::outliner::outliner_view_request::view_request_of;
use melyth_interface::outliner::outliner_view_rows::{
    COLLECTION_ROW_FIELDS, OBJECT_ROW_FIELDS, columns_of, header_of, is_mesh, opened_changes,
};
use melyth_interface::outliner::outliner_view_rows::{RowContext, mark_armature_row};
use melyth_interface::outliner::outliner_view_state::OutlinerViewState;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_operators::editing_scene_core::outliner_view_facts::OutlinerViewFactsEngine;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_screen_values::screen_layout::editor_kind::OutlinerDisplay;
use std::collections::BTreeMap;

fn object_restrictions(engine: &(impl EngineReads + ?Sized), id: u64) -> [Option<bool>; COLUMN_COUNT] {
    let mut restrictions = [None; COLUMN_COUNT];
    let Some(part) = engine.project().part(PartId(id)) else { return restrictions };

    restrictions[OutlinerColumn::Selectable.index()] = Some(part.unselectable);
    restrictions[OutlinerColumn::Hide.index()] = Some(part.hidden);
    restrictions[OutlinerColumn::DisableInViewports.index()] = Some(part.disabled_in_viewports);
    restrictions[OutlinerColumn::DisableInRenders.index()] = Some(part.disabled_in_renders);

    restrictions
}

fn collection_restrictions(engine: &(impl EngineReads + ?Sized), id: u64) -> [Option<bool>; COLUMN_COUNT] {
    let mut restrictions = [None; COLUMN_COUNT];
    let Some(collection) = engine.project().collection(CollectionId(id)) else { return restrictions };

    for (column, restricted) in [
        (OutlinerColumn::Exclude, collection.excluded),
        (OutlinerColumn::Selectable, collection.unselectable),
        (OutlinerColumn::Hide, collection.hidden),
        (OutlinerColumn::DisableInViewports, collection.disabled_in_viewports),
        (OutlinerColumn::DisableInRenders, collection.disabled_in_renders),
        (OutlinerColumn::Holdout, collection.holdout),
        (OutlinerColumn::IndirectOnly, collection.indirect_only),
    ] {
        restrictions[column.index()] = Some(restricted);
    }

    restrictions
}

fn mark_object(engine: &EngineSnapshot, id: u64, context: &RowContext<'_>, row: &mut ShownOutlinerRow) {
    let selection = engine.project().selection();
    let own = context.own_selection;
    let selected =
        if own.uses_sync_select { selection.selected.contains(&PartId(id)) } else { own.objects.contains(&id) };

    row.selected = selected;
    row.active = if own.uses_sync_select {
        selected && selection.active == Some(PartId(id))
    } else {
        own.active_object == Some(id)
    };
    row.restrictions = object_restrictions(engine, id);
    row.reads = OBJECT_ROW_FIELDS.iter().map(|field| DataKey::of(id, *field)).collect();
    row.faded = context.not_shown.contains(&id);
    row.renamable = true;
    row.locked =
        context.shows_melyth_tools.then(|| engine.project().part(PartId(id)).map(|part| part.locked)).flatten();
    row.editing_mode = (context.shows_mode && !engine.project().editing().is_empty() && is_mesh(engine, PartId(id)))
        .then(|| engine.project().editing().contains(&PartId(id)));
}

fn mark_collection(engine: &EngineSnapshot, id: u64, context: &RowContext<'_>, row: &mut ShownOutlinerRow) {
    row.reads = COLLECTION_ROW_FIELDS.iter().map(|field| DataKey::of(id, *field)).collect();

    let project = engine.project();
    let own = context.own_selection;
    let collection = project.collection(CollectionId(id));
    let excluded = collection.is_some_and(|found| found.excluded);
    let object_count = collection.map_or(0, |found| found.objects.len());

    row.selected = if own.uses_sync_select {
        project.selected_collection_ids().contains(&CollectionId(id))
    } else {
        own.collections.contains(&id)
    };
    row.active = if own.uses_sync_select {
        project.active_collection_id() == Some(CollectionId(id))
    } else {
        own.active_collection == Some(id)
    };
    row.restrictions = collection_restrictions(engine, id);
    row.faded = excluded || collection.is_some_and(|found| found.hidden);
    row.renamable = true;
    row.tooltip = Some(if excluded {
        format!("Excluded from the view layer (objects: {object_count}). Include it to list and draw them again")
    } else {
        "Click to make this collection active, or drop a part here to move it in".to_owned()
    });
}

pub fn view_layer_snapshot(engine: &EngineSnapshot, state: &OutlinerViewState, area: &str) -> OutlinerSnapshot {
    let (display, displays) = displays_shown(state);
    let chosen = OutlinerDisplay::of_id(&display.id);
    let chosen = chosen.unwrap_or(OutlinerDisplay::ViewLayer);
    let mut request = view_request_of(state);
    let filters = request.filters.clone();
    let own_selection = outliner_own_selection(engine, area);
    let tree_selection_unsynced = own_selection.uses_sync_select && !engine.view.outliner_rows_flagged;
    let entries = filter_entries(engine, state, &filters, &own_selection);
    let columns = columns_of(&filters);
    let mut snapshot = OutlinerSnapshot {
        header: header_of(chosen, false),
        tree_selection_unsynced,
        display,
        displays,
        filter_entries: entries,
        columns,
        ..OutlinerSnapshot::default()
    };

    if let Some(arrives) = snapshot.display.arrives.clone() {
        snapshot.message = Some(OutlinerMessage {
            title: snapshot.display.title.clone(),
            detail: format!("This display mode arrives with {arrives}."),
        });

        return snapshot;
    }

    let (open_changes, scroll_to) = opened_changes(engine, state, &request);
    let mut open_state: BTreeMap<String, bool> = state.open_state.clone();

    for change in &open_changes {
        match change.open {
            Some(open) => open_state.insert(change.path.clone(), open),
            None => open_state.remove(&change.path),
        };
    }

    request.open_state = open_state;

    let shown = {
        let facts = engine.outliner_facts();

        OutlinerView::of(&facts, &request).shown()
    };

    let facts = engine.outliner_facts();
    let context = RowContext {
        not_shown: &facts.objects_not_shown,
        shows_melyth_tools: state.shows_melyth_tools,
        shows_mode: snapshot.columns.shows_mode,
        own_selection: &own_selection,
    };

    snapshot.rows = shown
        .rows
        .iter()
        .map(|shown_row| {
            let target = parse_row_target(&shown_row.path);
            let data_name = shown_row.data_block.as_ref().map(|block| block.name.as_str());
            let mut row = ShownOutlinerRow {
                id: shown_row.path.clone(),
                name: name_of(engine, &target, data_name).unwrap_or_else(|| shown_row.element.key()),
                icon: icon_of(engine, &target),
                depth: shown_row.depth,
                has_children: shown_row.has_children,
                expanded: shown_row.is_open,
                kind: kind_of(&target),
                highlighted: shown_row.is_highlighted,
                collapsed_icons: shown_row
                    .collapsed_icons
                    .iter()
                    .filter_map(|group| {
                        let shown = group.representative()?;
                        let icon = match (group.is_data(), shown.object_id(), shown.collection_id()) {
                            (true, Some(object), _) => object_data_icon(engine, object),
                            (false, Some(object), _) => object_icon(engine, object),
                            (false, None, Some(collection)) => collection_icon(engine, CollectionId(collection)),
                            _ => return None,
                        };
                        let members: Vec<ChoiceOption> = group
                            .members
                            .iter()
                            .map(|member| ChoiceOption {
                                identifier: member.activates.identifier(),
                                label: member.name.clone(),
                                icon: None,
                                tooltip: None,
                                arrives: None,
                            })
                            .collect();
                        let tooltip = members.iter().map(|member| member.label.as_str()).collect::<Vec<_>>().join(", ");

                        Some(CollapsedIcon {
                            icon,
                            count: members.len(),
                            holds_active: group.holds_active,
                            is_data: group.is_data(),
                            member: shown.identifier(),
                            tooltip,
                            members,
                        })
                    })
                    .collect(),
                ..ShownOutlinerRow::default()
            };

            mark_row(engine, &target, &context, &mut row);

            row
        })
        .collect();
    snapshot.header.is_filtered = shown.is_filtered;
    snapshot.locks_arrows = shown.locks_arrows;
    snapshot.rename_target = shown.rename_target.and_then(|target| {
        let key = target.key();

        snapshot.rows.iter().find(|row| last_key(&row.id) == key).map(|row| row.id.clone())
    });
    snapshot.open_changes = open_changes;
    snapshot.scroll_to = scroll_to;

    snapshot
}

pub fn view_layer_selection_patch(
    engine: &EngineSnapshot,
    state: &OutlinerViewState,
    area: &str,
    previous: &OutlinerSnapshot,
) -> Option<OutlinerSnapshot> {
    let filters = view_request_of(state).filters;

    if state.opening.is_some()
        || filters.object_state != OutlinerObjectState::All
        || previous.message.is_some()
        || previous.rows.is_empty()
    {
        return None;
    }

    let own_selection = outliner_own_selection(engine, area);
    let facts = engine.outliner_facts();
    let context = RowContext {
        not_shown: &facts.objects_not_shown,
        shows_melyth_tools: state.shows_melyth_tools,
        shows_mode: previous.columns.shows_mode,
        own_selection: &own_selection,
    };
    let active = facts.active_object.map(|object| OutlinerSelectable::Object(object).identifier());
    let mut snapshot = previous.clone();

    snapshot.filter_entries = filter_entries(engine, state, &filters, &own_selection);
    snapshot.tree_selection_unsynced = own_selection.uses_sync_select && !engine.view.outliner_rows_flagged;
    snapshot.open_changes = Vec::new();
    snapshot.scroll_to = None;

    for row in snapshot.rows.iter_mut() {
        if let RowTarget::Object(id) = parse_row_target(&row.id) {
            mark_object(engine, id, &context, row);
        }

        for icon in &mut row.collapsed_icons {
            icon.holds_active = !icon.is_data
                && active.as_ref().is_some_and(|active| icon.members.iter().any(|member| &member.identifier == active));
        }
    }

    Some(snapshot)
}

fn mark_row(engine: &EngineSnapshot, target: &RowTarget, context: &RowContext<'_>, row: &mut ShownOutlinerRow) {
    let project = engine.project();

    match target {
        RowTarget::Object(id) => mark_object(engine, *id, context, row),
        RowTarget::Collection(id) => mark_collection(engine, *id, context, row),
        RowTarget::SceneCollection => {
            row.active = project.active_collection_id().is_none();
            row.tooltip = Some(
                "Click to make the Scene Collection active, or drop a part here to move it out of every collection"
                    .to_owned(),
            );
        }
        RowTarget::Scene(id) => {
            row.active = project.active_scene().is_some_and(|scene| scene.id.0 == *id);
            row.renamable = true;
            row.tooltip =
                Some(if row.active { "The scene shown in this window" } else { "Click to show this scene" }.to_owned());
        }
        RowTarget::ViewLayer(index) => {
            row.active = project.active_scene().is_some_and(|scene| scene.active_view_layer == *index);
            row.renamable = true;
            row.tooltip = Some(
                if row.active { "The active view layer" } else { "Click to make this the active view layer" }
                    .to_owned(),
            );
        }
        RowTarget::StoredCollection(_) | RowTarget::StoredObject(_) => {
            row.tooltip = Some(format!("{} is in another scene. Click to show that scene with it selected", row.name));
        }
        RowTarget::ObjectData(id) => {
            row.faded = context.not_shown.contains(id);
            row.renamable = true;

            if let Some(owner) = object_name(engine, PartId(*id)) {
                row.tooltip = Some(format!("{} · data of {owner}", row.name));
            }
        }
        RowTarget::Reference(_) => {
            row.tooltip = Some("Show this reference in the Reference editor".to_owned());
        }
        RowTarget::Pose(object) => {
            if let Some(owner) = object_name(engine, PartId(*object)) {
                row.tooltip = Some(format!("The pose of {owner}"));
            }
        }
        _ => mark_armature_row(engine, target, row),
    }
}
