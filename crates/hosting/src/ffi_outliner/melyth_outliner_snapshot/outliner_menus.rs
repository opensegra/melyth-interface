use melyth_action_values::assets::library::data::block_key::DataBlockKind;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::outliner::outliner_context_menu::OutlinerPopup;
use melyth_interface::outliner::outliner_id_operands::offers_id_operand;
use melyth_interface::outliner::outliner_menu_press::offers_library_pick;
use melyth_interface::outliner::outliner_menu_tables::{
    MenuEntry, RELOCATE_LIBRARY, RELOCATE_LINKED_BLOCK, has_shared_tail, menu_table, shared_tail,
};
use melyth_interface::outliner::outliner_menus::{FlatEntry, MENU_WIDTH_POINTS, REMAP, pick_key};
use melyth_interface::outliner::outliner_menus::{MenuFacts, is_object_row, menu_facts, menu_row, remap_row};
use melyth_interface::outliner::outliner_pick::OutlinerPick;
use melyth_interface::outliner::outliner_row_targets::RowTarget;
use melyth_interface::popup::menu_list_spec::{MenuListSpec, MenuRow};

fn is_available(key: &str, facts: &MenuFacts) -> bool {
    if key == RELOCATE_LIBRARY {
        return facts.relocates_library;
    }
    if key == RELOCATE_LINKED_BLOCK {
        return facts.clicked_linked_block.as_ref().is_some_and(|linked| !linked.is_indirect);
    }
    if let Some(offered) = OutlinerPick::parse_pick(key).and_then(|pick| {
        offers_library_pick(&pick, &facts.target).or_else(|| offers_id_operand(&pick, &facts.target, &facts.targets))
    }) {
        return offered;
    }

    let targets = &facts.targets;
    let has_collections = !targets.collections.is_empty();

    match key {
        "outliner.collection_exclude_set" => targets.offers.exclude_set,
        "outliner.collection_exclude_clear" => targets.offers.exclude_clear,
        "outliner.collection_holdout_set" => targets.offers.holdout_set,
        "outliner.collection_holdout_clear" => targets.offers.holdout_clear,
        "outliner.collection_indirect_only_set" => targets.offers.indirect_only_set,
        "outliner.collection_indirect_only_clear" => targets.offers.indirect_only_clear,
        "outliner.delete" | "outliner.delete.hierarchy" | "outliner.id_operation.delete" => targets.offers.delete,
        "outliner.id_copy" | "outliner.id_operation.copy" => facts.has_selection,
        "outliner.object_operation.select"
        | "outliner.object_operation.select_hierarchy"
        | "outliner.object_operation.deselect" => !targets.objects.is_empty(),
        "outliner.id_operation.unlink" => is_object_row(&facts.target) || has_collections,
        "outliner.id_operation.single" => is_object_row(&facts.target) && facts.has_selection,
        "outliner.id_operation.add_fake" => {
            facts.collection_fake_user == Some(false) || facts.block_fake_user == Some(false)
        }
        "outliner.id_operation.clear_fake" => {
            facts.collection_fake_user == Some(true) || facts.block_fake_user == Some(true)
        }
        "outliner.id_operation.rename" => facts.row.is_some(),
        "outliner.id_operation.select_linked" => facts.linked_block.is_some(),
        "outliner.show_active" => facts.has_active,
        key if key.starts_with("outliner.collection_") && key != "outliner.collection_new" => has_collections,
        _ => true,
    }
}

fn appended_rows(entries: &[MenuEntry], facts: &MenuFacts, rows: &mut Vec<MenuRow>, starts_group: &mut bool) {
    for entry in entries {
        match entry {
            MenuEntry::Separator => *starts_group = true,
            MenuEntry::Operation { key, .. }
                if *key == RELOCATE_LINKED_BLOCK && facts.clicked_linked_block.is_none() => {}
            MenuEntry::Operation { key, title, arrives, icon } => {
                let listed = FlatEntry {
                    key,
                    label: (*title).to_owned(),
                    arrives: *arrives,
                    icon: *icon,
                    starts_group: std::mem::take(starts_group) && !rows.is_empty(),
                };

                if listed.key == REMAP && listed.arrives.is_none() {
                    rows.push(remap_row(facts, &listed));
                    continue;
                }

                let enabled = is_available(listed.key, facts);
                let key = pick_key(listed.key, facts.row.as_deref());
                let label = listed.label.clone();

                rows.push(menu_row(facts, &listed, key, label, enabled));
            }
            MenuEntry::Submenu { menu, title, icon } => {
                let Some(table) = menu_table(menu) else { continue };

                let mut children = Vec::new();
                let mut child_group = false;

                appended_rows(table.entries, facts, &mut children, &mut child_group);
                rows.push(MenuRow {
                    key: (*menu).to_owned(),
                    label: (*title).to_owned(),
                    enabled: !children.is_empty(),
                    starts_group: std::mem::take(starts_group) && !rows.is_empty(),
                    icon: icon.map(str::to_owned),
                    submenu: children,
                    ..MenuRow::default()
                });
            }
        }
    }
}

pub fn outliner_popup_content(engine: &dyn SnapshotReads, popup: &OutlinerPopup) -> Option<MenuListSpec> {
    let facts = menu_facts(engine, popup.row.as_deref());
    let menu = match (&facts.target, popup.menu.as_str()) {
        (RowTarget::Block(block), "OUTLINER_MT_id_data") if block.kind == DataBlockKind::Object => "OUTLINER_MT_object",
        (RowTarget::Block(block), "OUTLINER_MT_id_data") if block.kind == DataBlockKind::Collection => {
            "OUTLINER_MT_collection"
        }
        (_, menu) => menu,
    };
    let table = menu_table(menu)?;
    let mut rows = Vec::new();
    let mut starts_group = false;

    appended_rows(table.entries, &facts, &mut rows, &mut starts_group);
    if has_shared_tail(menu) {
        starts_group = true;

        appended_rows(shared_tail(), &facts, &mut rows, &mut starts_group);
    }

    Some(MenuListSpec {
        title: Some(table.title.to_owned()),
        rows,
        width_points: Some(MENU_WIDTH_POINTS),
        ..MenuListSpec::default()
    })
}
