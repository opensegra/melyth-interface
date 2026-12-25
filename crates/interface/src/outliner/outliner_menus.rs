use crate::outliner::outliner_actions::object_data_block;
use crate::outliner::outliner_file_rows::blocks_of_kind;
use crate::outliner::outliner_operator::OutlinerOperator;
use crate::outliner::outliner_pick::OutlinerPick;
use crate::outliner::outliner_row_targets::RowTarget;
use crate::outliner::outliner_row_targets::parse_row_target;
use crate::popup::menu_list_spec::MenuRow;
use melyth_action_values::assets::library::data::block_key::{DataBlockKey, DataBlockKind};
use melyth_action_values::document::data_block_users::DataBlock;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_action_values::rigging::collection::CollectionColorTag;
use melyth_action_values::rigging::collection::CollectionId;
use melyth_action_values::rigging::part_selection::OutlinerRowElement;
use melyth_actions::data::data_actions::data_reads::OutlinerRead;
use melyth_actions::outliner_view::outliner_menu::OutlinerMenuOffers;
use melyth_foundation::names::variant_names::named_variant;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_operators::session_outliner_core::outliner_action_answers::{OutlinerAnswer, answer_outliner_read};

pub const REMAP: &str = "outliner.id_operation.remap";

pub const REMAP_TO: char = '_';

pub const COLOR_TAG_SET: &str = OperatorId::OUTLINER_COLLECTION_COLOR_TAG_SET.idname();

pub const MENU_WIDTH_POINTS: f32 = 260.0;

pub struct MenuTargets {
    pub objects: Vec<u64>,
    pub collections: Vec<u64>,
    pub offers: OutlinerMenuOffers,
}

pub struct FlatEntry {
    pub key: &'static str,
    pub label: String,
    pub arrives: Option<&'static str>,
    pub icon: Option<&'static str>,
    pub starts_group: bool,
}

pub fn linked_data_block(block: DataBlockKey) -> Option<DataBlock> {
    let id = block.id;

    match block.kind {
        DataBlockKind::Mesh => Some(DataBlock::Mesh(id)),
        DataBlockKind::Camera => Some(DataBlock::Camera(id)),
        DataBlockKind::Light => Some(DataBlock::Light(id)),
        DataBlockKind::Curve => Some(DataBlock::Curve(id)),
        DataBlockKind::PointCloud => Some(DataBlock::PointCloud(id)),
        DataBlockKind::Lattice => Some(DataBlock::Lattice(id)),
        DataBlockKind::Metaball => Some(DataBlock::Metaball(id)),
        DataBlockKind::HairCurves => Some(DataBlock::HairCurves(id)),
        DataBlockKind::Volume => Some(DataBlock::Volume(id)),
        DataBlockKind::Collection => Some(DataBlock::Collection(id)),
        DataBlockKind::Material => Some(DataBlock::Material(id)),
        _ => None,
    }
}

pub fn data_block_kind_of(block: DataBlock) -> DataBlockKind {
    match block {
        DataBlock::Mesh(_) => DataBlockKind::Mesh,
        DataBlock::Camera(_) => DataBlockKind::Camera,
        DataBlock::Light(_) => DataBlockKind::Light,
        DataBlock::Curve(_) => DataBlockKind::Curve,
        DataBlock::PointCloud(_) => DataBlockKind::PointCloud,
        DataBlock::Lattice(_) => DataBlockKind::Lattice,
        DataBlock::Metaball(_) => DataBlockKind::Metaball,
        DataBlock::HairCurves(_) => DataBlockKind::HairCurves,
        DataBlock::Volume(_) => DataBlockKind::Volume,
        DataBlock::Collection(_) => DataBlockKind::Collection,
        DataBlock::Material(_) => DataBlockKind::Material,
    }
}

const SCREEN_NAMESPACE: &str = "screen";

fn parse_operation_namespace(operation: &str) -> Option<&str> {
    operation.split_once('.').map(|(namespace, _)| namespace)
}

fn parse_color_tag_entry(key: &str) -> Option<CollectionColorTag> {
    let rest = key.strip_prefix(COLOR_TAG_SET)?;

    match rest.strip_prefix('.') {
        Some(tag) => named_variant(tag),
        None => rest.is_empty().then_some(CollectionColorTag::None),
    }
}

pub fn pick_key(operation: &str, row: Option<&str>) -> String {
    if parse_operation_namespace(operation) == Some(SCREEN_NAMESPACE) {
        return operation.to_owned();
    }

    OutlinerOperator::MenuPick { operation: operation.to_owned(), row: row.map(str::to_owned) }.operator_id()
}

pub fn remap_target(pick: &OutlinerPick) -> Option<u64> {
    if pick.operator != OperatorId::OUTLINER_ID_OPERATION {
        return None;
    }

    pick.choice.number_of(ChoiceWord::Remap).map(|id| id as u64)
}

pub struct MenuFacts {
    pub target: RowTarget,
    pub row: Option<String>,
    pub targets: MenuTargets,
    pub collection_fake_user: Option<bool>,
    pub collection_color_tag: Option<CollectionColorTag>,
    pub block_fake_user: Option<bool>,
    pub linked_block: Option<DataBlock>,
    pub remap_candidates: Vec<(u64, String)>,
    pub has_selection: bool,
    pub has_active: bool,
}

pub fn clicked_element(target: &RowTarget) -> Option<OutlinerRowElement> {
    match target {
        RowTarget::Object(id) | RowTarget::StoredObject(id) => Some(OutlinerRowElement::Object(PartId(*id))),
        RowTarget::Collection(id) | RowTarget::StoredCollection(id) => {
            Some(OutlinerRowElement::Collection(CollectionId(*id)))
        }
        RowTarget::Block(block) if block.kind == DataBlockKind::Object => {
            Some(OutlinerRowElement::Object(PartId(block.id)))
        }
        RowTarget::Block(block) if block.kind == DataBlockKind::Collection => {
            Some(OutlinerRowElement::Collection(CollectionId(block.id)))
        }
        _ => None,
    }
}

pub fn menu_targets(engine: &EngineSnapshot, target: &RowTarget) -> MenuTargets {
    let read = OutlinerRead::OutlinerMenuTargets { clicked: clicked_element(target) };
    let OutlinerAnswer::MenuTargets(found) = answer_outliner_read(engine, read) else {
        return MenuTargets { objects: Vec::new(), collections: Vec::new(), offers: OutlinerMenuOffers::default() };
    };

    MenuTargets { objects: found.objects, collections: found.collections, offers: found.offers }
}

pub fn linked_block_of(engine: &EngineSnapshot, target: &RowTarget) -> Option<DataBlock> {
    match target {
        RowTarget::Object(object) | RowTarget::StoredObject(object) => {
            object_data_block(engine, PartId(*object)).and_then(linked_data_block)
        }
        RowTarget::Collection(id) | RowTarget::StoredCollection(id) => Some(DataBlock::Collection(*id)),
        RowTarget::Block(block) => linked_data_block(*block),
        _ => None,
    }
}

pub fn remap_candidates(engine: &EngineSnapshot, target: &RowTarget) -> Vec<(u64, String)> {
    let clicked = match target {
        RowTarget::Collection(id) | RowTarget::StoredCollection(id) => {
            DataBlockKey { kind: DataBlockKind::Collection, id: *id }
        }
        RowTarget::Block(block) if linked_data_block(*block).is_some() => *block,
        _ => return Vec::new(),
    };

    blocks_of_kind(engine, clicked.kind)
        .into_iter()
        .filter(|block| block.id != clicked.id)
        .map(|block| (block.id, block.name))
        .collect()
}

pub fn block_fake_user(engine: &EngineSnapshot, target: &RowTarget) -> Option<bool> {
    let RowTarget::Block(clicked) = target else { return None };

    blocks_of_kind(engine, clicked.kind)
        .into_iter()
        .find(|block| block.id == clicked.id)
        .and_then(|block| block.fake_user)
}

pub fn menu_facts(engine: &EngineSnapshot, row: Option<&str>) -> MenuFacts {
    let target = row.map_or(RowTarget::Unknown, parse_row_target);
    let targets = menu_targets(engine, &target);
    let clicked_collection = match &target {
        RowTarget::Collection(id) | RowTarget::StoredCollection(id) => engine.project().collection(CollectionId(*id)),
        RowTarget::Block(block) if block.kind == DataBlockKind::Collection => {
            engine.project().collection(CollectionId(block.id))
        }
        _ => None,
    };
    let collection_fake_user = clicked_collection.map(|collection| collection.fake_user);
    let collection_color_tag = clicked_collection.map(|collection| collection.color_tag);
    let selection = engine.project().selection();
    let has_selection = !selection.selected.is_empty() || !engine.project().selected_collection_ids().is_empty();
    let has_active = selection.active.is_some() || engine.project().active_collection_id().is_some();

    MenuFacts {
        block_fake_user: block_fake_user(engine, &target),
        linked_block: linked_block_of(engine, &target),
        remap_candidates: remap_candidates(engine, &target),
        target,
        row: row.map(str::to_owned),
        targets,
        collection_fake_user,
        collection_color_tag,
        has_selection,
        has_active,
    }
}

pub fn is_object_row(target: &RowTarget) -> bool {
    matches!(target, RowTarget::Object(_) | RowTarget::StoredObject(_))
        || matches!(target, RowTarget::Block(block) if block.kind == DataBlockKind::Object)
}

pub fn menu_row(facts: &MenuFacts, entry: &FlatEntry, key: String, label: String, enabled: bool) -> MenuRow {
    let checked = parse_color_tag_entry(entry.key).map(|tag| facts.collection_color_tag == Some(tag));

    MenuRow {
        key,
        label,
        enabled: enabled && entry.arrives.is_none(),
        checked,
        starts_group: entry.starts_group,
        arrives: entry.arrives.map(str::to_owned),
        icon: entry.icon.map(str::to_owned),
        ..MenuRow::default()
    }
}

pub fn remap_row(facts: &MenuFacts, entry: &FlatEntry) -> MenuRow {
    let children: Vec<MenuRow> = facts
        .remap_candidates
        .iter()
        .map(|(id, name)| {
            let operation = format!("{REMAP}{REMAP_TO}{id}");
            let candidate = FlatEntry {
                key: entry.key,
                label: name.clone(),
                arrives: entry.arrives,
                icon: entry.icon,
                starts_group: false,
            };

            menu_row(facts, &candidate, pick_key(&operation, facts.row.as_deref()), name.clone(), true)
        })
        .collect();

    if children.is_empty() {
        return menu_row(facts, entry, pick_key(entry.key, facts.row.as_deref()), entry.label.clone(), false);
    }

    MenuRow {
        key: entry.key.to_owned(),
        label: entry.label.clone(),
        enabled: true,
        starts_group: entry.starts_group,
        submenu: children,
        ..MenuRow::default()
    }
}
