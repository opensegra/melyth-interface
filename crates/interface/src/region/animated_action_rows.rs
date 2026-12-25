use melyth_action_values::animation_core_values::marker_operations::ActionOperation;
use melyth_action_values::assets::library::data::block_key::DataBlockKind;
use melyth_action_values::document::curve_id::CurveId;
use melyth_action_values::document::id_type::IdType;
use melyth_action_values::document::lattice_id::LatticeId;
use melyth_action_values::document::mesh_id::MeshId;
use melyth_action_values::document::property_owner_part_record::PropertyOwner;
use melyth_action_values::io::export::property::PropertyValue;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_action_values::rigging::animated_owner::AnimatedOwner;
use melyth_action_values::rigging::drivers::action::{ActionDataBlock, ActionId, SlotHandle};
use melyth_action_values::rigging::line_style::id::LineStyleId;
use melyth_action_values::rigging::node_tree::id::NodeTreeId;
use melyth_actions::actions_animation::AnimationAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::names::name_words::words_after;
use melyth_interface_draw::layout_tree::ChoiceOption;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::action_template::{ACTION_FAMILY, ACTION_SLOT_FAMILY, action_row_key, tab_subject};
use crate::panels::data_block_template::{browse_path, browsed_family_of, template_key_of};
use crate::panels::properties_content::PropertiesContent;
use crate::region::custom_property_owners::{owner_text, parse_owner};
use crate::region::strip_tab_reading::read_property;

const ACTION_BLOCK: &str = "action_block";
const SLOT_BLOCK: &str = "action_slot_block";
const NAME_FIELD: &str = "name";
const FAKE_USER_FIELD: &str = "use_fake_user";
const DATA_SUBJECT: &str = "data";
const OBJECT_DATA_OWNER: &str = "object.data";
const SHAPE_KEYS_SUBJECT: &str = "shape_keys";
const CURVE_SHAPE_KEYS_WORD: &str = "curve_shape_keys";
const LATTICE_SHAPE_KEYS_WORD: &str = "lattice_shape_keys";
const NODE_TREE_SUBJECT: &str = "node_tree";
const LINE_STYLE_SUBJECT: &str = "viewLayer";
const LINE_STYLE_WORD: &str = "line_style";
const LINE_STYLE_NAME: &str = "scene.view_layer.freestyle_settings.linesets.active.linestyle.name";

fn animated_owner_of(owner: PropertyOwner) -> Option<AnimatedOwner> {
    Some(match owner {
        PropertyOwner::Object(id) => AnimatedOwner::Object(id),
        PropertyOwner::Mesh(id) => AnimatedOwner::Mesh(id),
        PropertyOwner::Camera(id) => AnimatedOwner::Camera(id),
        PropertyOwner::Light(id) => AnimatedOwner::Light(id),
        PropertyOwner::Curve(id) => AnimatedOwner::Curve(id),
        PropertyOwner::PointCloud(id) => AnimatedOwner::PointCloud(id),
        PropertyOwner::Lattice(id) => AnimatedOwner::Lattice(id),
        PropertyOwner::Metaball(id) => AnimatedOwner::Metaball(id),
        PropertyOwner::HairCurves(id) => AnimatedOwner::HairCurves(id),
        PropertyOwner::Volume(id) => AnimatedOwner::Volume(id),
        PropertyOwner::Material(id) => AnimatedOwner::Material(id),
        PropertyOwner::World(id) => AnimatedOwner::World(id),
        PropertyOwner::Texture(id) => AnimatedOwner::Texture(id),
        PropertyOwner::LightProbe(id) => AnimatedOwner::LightProbe(id),
        PropertyOwner::Armature(id) => AnimatedOwner::Armature(id),
        PropertyOwner::Scene(id) => AnimatedOwner::Scene(id),
        PropertyOwner::Speaker(id) => AnimatedOwner::Speaker(id),
        PropertyOwner::GreasePencil(id) => AnimatedOwner::GreasePencil(id),
        PropertyOwner::ParticleSettings(id) => AnimatedOwner::ParticleSettings(id),
        PropertyOwner::Collection(_)
        | PropertyOwner::ViewLayer(_)
        | PropertyOwner::Bone { .. }
        | PropertyOwner::PoseBone { .. }
        | PropertyOwner::BoneCollection { .. }
        | PropertyOwner::Strip { .. }
        | PropertyOwner::Node { .. }
        | PropertyOwner::Action(_)
        | PropertyOwner::Workspace(_) => return None,
    })
}

fn shape_key_owner_of(owner: PropertyOwner) -> Option<(AnimatedOwner, String)> {
    match owner {
        PropertyOwner::Mesh(id) => Some((AnimatedOwner::ShapeKeys(id), format!("{SHAPE_KEYS_SUBJECT}.{}", id.0))),
        PropertyOwner::Curve(id) => {
            Some((AnimatedOwner::CurveShapeKeys(id), format!("{CURVE_SHAPE_KEYS_WORD}.{}", id.0)))
        }
        PropertyOwner::Lattice(id) => {
            Some((AnimatedOwner::LatticeShapeKeys(id), format!("{LATTICE_SHAPE_KEYS_WORD}.{}", id.0)))
        }
        _ => None,
    }
}

fn parse_animated_owner(text: &str) -> Option<AnimatedOwner> {
    let (word, id) = text.split_once('.')?;

    match word {
        SHAPE_KEYS_SUBJECT => Some(AnimatedOwner::ShapeKeys(MeshId(id.parse().ok()?))),
        CURVE_SHAPE_KEYS_WORD => Some(AnimatedOwner::CurveShapeKeys(CurveId(id.parse().ok()?))),
        LATTICE_SHAPE_KEYS_WORD => Some(AnimatedOwner::LatticeShapeKeys(LatticeId(id.parse().ok()?))),
        NODE_TREE_SUBJECT => Some(AnimatedOwner::NodeTree(NodeTreeId(id.parse().ok()?))),
        LINE_STYLE_WORD => Some(AnimatedOwner::LineStyle(LineStyleId(id.parse().ok()?))),
        _ => animated_owner_of(parse_owner(text)?),
    }
}

fn active_line_style(engine: &dyn SnapshotReads) -> Option<LineStyleId> {
    let Some(PropertyValue::Text(name)) = read_property(engine, LINE_STYLE_NAME) else { return None };

    engine.data_block_rows(DataBlockKind::LineStyle).iter().find(|row| row.name == name).map(|row| LineStyleId(row.id))
}

fn action_choices(engine: &dyn SnapshotReads) -> Vec<ChoiceOption> {
    engine
        .data_block_rows(DataBlockKind::Action)
        .iter()
        .map(|row| ChoiceOption {
            identifier: row.id.to_string(),
            label: row.name.clone(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect()
}

fn slot_choices(assigned: Option<&ActionDataBlock>, owner: AnimatedOwner) -> Vec<ChoiceOption> {
    let slots = assigned.map(|action| action.slots.as_slice()).unwrap_or_default();

    slots
        .iter()
        .filter(|slot| slot.id_type == owner.id_type() || slot.id_type == IdType::Unspecified)
        .map(|slot| ChoiceOption {
            identifier: slot.handle.0.to_string(),
            label: slot.name.clone(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect()
}

fn add_owner(
    engine: &dyn SnapshotReads,
    subject: &str,
    (owner, text): (AnimatedOwner, String),
    content: &mut PropertiesContent,
) {
    let animation = engine.animation_data(owner);
    let assigned = animation.and_then(|found| found.action).and_then(|id| engine.action(id));
    let slot = animation
        .and_then(|found| found.slot)
        .and_then(|handle| assigned.and_then(|action| action.slots.iter().find(|slot| slot.handle == handle)));
    let action_key = action_row_key(ACTION_FAMILY, &text);
    let slot_key = action_row_key(ACTION_SLOT_FAMILY, &text);
    let shown_action = assigned.map_or(ShownValue::Missing, |action| ShownValue::Choice(action.id.0.to_string()));
    let shown_slot = slot.map_or(ShownValue::Missing, |found| ShownValue::Choice(found.handle.0.to_string()));

    content.local_values.push((browse_path(&action_key), shown_action));
    content.local_values.push((browse_path(&slot_key), shown_slot));
    content.data_block_choices.push((slot_key.clone(), slot_choices(assigned, owner)));

    if let Some(action) = assigned {
        let block = format!("{ACTION_BLOCK}.{}", action.id.0);
        let name_path = format!("{block}.{NAME_FIELD}");

        content.local_values.push((name_path.clone(), ShownValue::Text(action.name.clone())));
        content.local_values.push((format!("{block}.{FAKE_USER_FIELD}"), ShownValue::Flag(action.fake_user)));
        content.data_block_names.push((action_key, name_path));

        if let Some(found) = slot {
            let name_path = format!("{SLOT_BLOCK}.{}.{}.{NAME_FIELD}", action.id.0, found.handle.0);

            content.local_values.push((name_path.clone(), ShownValue::Text(found.name.clone())));
            content.data_block_names.push((slot_key, name_path));
        }
    }

    content.animated_owners.push((subject.to_owned(), text));
}

pub fn add_action_rows(
    engine: &dyn SnapshotReads,
    owners: &[(&'static str, PropertyOwner)],
    content: &mut PropertiesContent,
) {
    content.data_block_choices.push((ACTION_FAMILY.to_owned(), action_choices(engine)));

    for (subject, owner) in owners {
        if let Some(animated) = animated_owner_of(*owner) {
            let subject = if *subject == OBJECT_DATA_OWNER { DATA_SUBJECT } else { *subject };

            add_owner(engine, subject, (animated, owner_text(*owner)), content);

            if let Some(tree) = engine.embedded_node_tree(animated) {
                let of_tree = (AnimatedOwner::NodeTree(tree), format!("{NODE_TREE_SUBJECT}.{}", tree.0));

                add_owner(engine, &tab_subject(subject, NODE_TREE_SUBJECT), of_tree, content);
            }
        }
    }

    let data_owner = owners.iter().find(|(subject, _)| *subject == OBJECT_DATA_OWNER).map(|(_, owner)| *owner);

    if let Some(shape_keys) = data_owner.and_then(shape_key_owner_of) {
        add_owner(engine, SHAPE_KEYS_SUBJECT, shape_keys, content);
    }
    if let Some(id) = active_line_style(engine) {
        let line_style = (AnimatedOwner::LineStyle(id), format!("{LINE_STYLE_WORD}.{}", id.0));

        add_owner(engine, LINE_STYLE_SUBJECT, line_style, content);
    }
}

fn edited(operation: ActionOperation) -> Action {
    Action::Animation(AnimationAction::EditAction { operation })
}

fn owner_in_key(key: &str, family: &str) -> Option<AnimatedOwner> {
    parse_animated_owner(words_after(key, &[family], '.')?)
}

fn browsed_action(path: &str, shown: &ShownValue) -> Option<ActionOperation> {
    let owner = owner_in_key(browsed_family_of(path)?, ACTION_FAMILY)?;
    let ShownValue::Choice(identifier) = shown else { return None };

    Some(ActionOperation::Assign { owner, action: Some(ActionId(identifier.parse().ok()?)) })
}

fn browsed_slot(path: &str, shown: &ShownValue) -> Option<ActionOperation> {
    let owner = owner_in_key(browsed_family_of(path)?, ACTION_SLOT_FAMILY)?;
    let ShownValue::Choice(identifier) = shown else { return None };

    Some(ActionOperation::AssignSlotTo { owner, slot: SlotHandle(identifier.parse().ok()?) })
}

fn edited_action_block(path: &str, shown: &ShownValue) -> Option<ActionOperation> {
    let (id, field) = words_after(path, &[ACTION_BLOCK], '.')?.split_once('.')?;
    let action = ActionId(id.parse().ok()?);

    match (field, shown) {
        (NAME_FIELD, ShownValue::Text(name)) => Some(ActionOperation::Rename { action, name: name.clone() }),
        (FAKE_USER_FIELD, ShownValue::Flag(fake_user)) => {
            Some(ActionOperation::SetFakeUser { action, fake_user: *fake_user })
        }
        _ => None,
    }
}

fn renamed_slot(path: &str, shown: &ShownValue) -> Option<ActionOperation> {
    let (id, rest) = words_after(path, &[SLOT_BLOCK], '.')?.split_once('.')?;
    let (handle, field) = rest.split_once('.')?;
    let ShownValue::Text(name) = shown else { return None };
    if field != NAME_FIELD {
        return None;
    }

    Some(ActionOperation::RenameSlot {
        action: ActionId(id.parse().ok()?),
        slot: SlotHandle(handle.parse().ok()?),
        name: name.clone(),
    })
}

pub fn action_row_request(path: &str, shown: &ShownValue) -> Option<Action> {
    browsed_action(path, shown)
        .or_else(|| browsed_slot(path, shown))
        .or_else(|| edited_action_block(path, shown))
        .or_else(|| renamed_slot(path, shown))
        .map(edited)
}

pub fn action_row_operator_request(operation: &PressedOperation) -> Option<Action> {
    if let Some(key) = template_key_of(operation, ChoiceWord::New) {
        return owner_in_key(&key, ACTION_FAMILY)
            .map(|owner| ActionOperation::New { owner })
            .or_else(|| owner_in_key(&key, ACTION_SLOT_FAMILY).map(|owner| ActionOperation::NewSlotFor { owner }))
            .map(edited);
    }

    let key = template_key_of(operation, ChoiceWord::Unlink)?;

    owner_in_key(&key, ACTION_FAMILY)
        .map(|owner| ActionOperation::Assign { owner, action: None })
        .or_else(|| owner_in_key(&key, ACTION_SLOT_FAMILY).map(|owner| ActionOperation::UnassignSlotFrom { owner }))
        .map(edited)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::operations::row_operation::PanelTemplate;
    use melyth_action_values::document::part::id::PartId;
    use melyth_action_values::operator_connection::choice::OperatorChoice;

    fn operation_of(action: Option<Action>) -> ActionOperation {
        match action {
            Some(Action::Animation(AnimationAction::EditAction { operation })) => operation,
            other => panic!("an action edit, not {other:?}"),
        }
    }

    fn pressed(choice: &str) -> ActionOperation {
        operation_of(action_row_operator_request(&PressedOperation::Template {
            template: PanelTemplate::Id,
            choice: OperatorChoice::parse_choice(choice),
        }))
    }

    #[test]
    fn every_owner_text_reads_back() {
        for (text, owner) in [
            ("object.5", AnimatedOwner::Object(PartId(5))),
            ("shape_keys.2", AnimatedOwner::ShapeKeys(MeshId(2))),
            ("curve_shape_keys.3", AnimatedOwner::CurveShapeKeys(CurveId(3))),
            ("lattice_shape_keys.4", AnimatedOwner::LatticeShapeKeys(LatticeId(4))),
            ("line_style.6", AnimatedOwner::LineStyle(LineStyleId(6))),
            ("node_tree.7", AnimatedOwner::NodeTree(NodeTreeId(7))),
        ] {
            assert_eq!(parse_animated_owner(text), Some(owner), "{text}");
        }

        assert_eq!(parse_animated_owner("collection.1"), None);
    }

    #[test]
    fn choosing_an_action_assigns_it_to_the_rows_owner() {
        let chosen = ShownValue::Choice("7".to_owned());

        assert_eq!(
            operation_of(action_row_request("template_id.action.object.5", &chosen)),
            ActionOperation::Assign { owner: AnimatedOwner::Object(PartId(5)), action: Some(ActionId(7)) }
        );
        assert!(action_row_request("template_id.world", &chosen).is_none());
    }

    #[test]
    fn choosing_a_slot_assigns_it_to_the_rows_owner() {
        let chosen = ShownValue::Choice("2".to_owned());

        assert_eq!(
            operation_of(action_row_request("template_id.action_slot.node_tree.7", &chosen)),
            ActionOperation::AssignSlotTo { owner: AnimatedOwner::NodeTree(NodeTreeId(7)), slot: SlotHandle(2) }
        );
    }

    #[test]
    fn the_slot_list_offers_the_slots_made_for_the_owner() {
        let mut action = ActionDataBlock::named(ActionId(1), "Walk");

        for (name, id_type) in [("Cube", IdType::Object), ("Paint", IdType::Material), ("Loose", IdType::Unspecified)] {
            action.added_slot(name, id_type);
        }

        let choices = slot_choices(Some(&action), AnimatedOwner::Object(PartId(5)));
        let labels: Vec<&str> = choices.iter().map(|choice| choice.label.as_str()).collect();

        assert_eq!(labels, ["Cube", "Loose"]);
        assert!(slot_choices(None, AnimatedOwner::Object(PartId(5))).is_empty());
    }

    #[test]
    fn the_name_and_the_shield_edit_the_action_itself() {
        assert_eq!(
            operation_of(action_row_request("action_block.7.name", &ShownValue::Text("Walk".to_owned()))),
            ActionOperation::Rename { action: ActionId(7), name: "Walk".to_owned() }
        );
        assert_eq!(
            operation_of(action_row_request("action_block.7.use_fake_user", &ShownValue::Flag(true))),
            ActionOperation::SetFakeUser { action: ActionId(7), fake_user: true }
        );
        assert_eq!(
            operation_of(action_row_request("action_slot_block.7.1.name", &ShownValue::Text("Leg".to_owned()))),
            ActionOperation::RenameSlot { action: ActionId(7), slot: SlotHandle(1), name: "Leg".to_owned() }
        );
    }

    #[test]
    fn new_and_unlink_reach_the_action_and_the_slot() {
        let owner = AnimatedOwner::Object(PartId(5));

        assert_eq!(pressed("new.action.object.5"), ActionOperation::New { owner });
        assert_eq!(pressed("unlink.action.object.5"), ActionOperation::Assign { owner, action: None });
        assert_eq!(pressed("new.action_slot.object.5"), ActionOperation::NewSlotFor { owner });
        assert_eq!(pressed("unlink.action_slot.object.5"), ActionOperation::UnassignSlotFrom { owner });
    }
}
