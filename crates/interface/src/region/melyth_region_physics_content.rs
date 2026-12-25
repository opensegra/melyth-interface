use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use std::collections::HashMap;
use std::sync::LazyLock;

use crate::panels::properties_content::{PhysicsCard, PhysicsEnableButton, PropertiesContent};
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::rigging::object::kind::ObjectKind;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_operators::physics_card_lists::active_canvas_surface;

use crate::region::path_key_quoting::quoted;

const PHYSICS_TAB: &str = "physics";
const PARTICLES_TAB: &str = "particles";
const PARTICLE_SYSTEM_READ: &str = "context.particle_system";
const PINNED_BLOCK_READ: &str = "SpaceProperties.pin_id";
const SCENE_TAB: &str = "scene";

const MODIFIER_CARDS: [(&str, &str); 6] = [
    ("CLOTH", "ClothModifier"),
    ("SOFT_BODY", "SoftBodyModifier"),
    ("FLUID", "FluidModifier"),
    ("DYNAMIC_PAINT", "DynamicPaintModifier"),
    ("GEOMETRY_NODES", "NodesModifier"),
    ("COLLISION", "CollisionModifier"),
];

static MODIFIER_KINDS_BY_STRUCT: LazyLock<HashMap<&'static str, &'static str>> =
    LazyLock::new(|| MODIFIER_CARDS.iter().map(|(kind, struct_name)| (*struct_name, *kind)).collect());

static MODIFIER_STRUCTS_BY_KIND: LazyLock<HashMap<&'static str, &'static str>> =
    LazyLock::new(|| MODIFIER_CARDS.iter().copied().collect());

const BUTTON_ORDER: [&str; 8] =
    ["FORCE_FIELD", "COLLISION", "CLOTH", "DYNAMIC_PAINT", "SOFT_BODY", "FLUID", "RIGID_BODY", "RIGID_BODY_CONSTRAINT"];

const SOFT_BODY_KINDS: [&str; 5] = ["MESH", "LATTICE", "CURVE", "SURFACE", "FONT"];
const EVERY_OBJECT_BUTTONS: [&str; 2] = ["FORCE_FIELD", "RIGID_BODY_CONSTRAINT"];

struct PhysicsHolders {
    object: String,
    canvas_surface: u32,
    modifiers: Vec<(&'static str, usize, String)>,
    field: bool,
    collision: bool,
    rigid_body: bool,
    rigid_body_constraint: bool,
    particle_systems: usize,
    kind: &'static str,
}

pub fn add_physics_content(engine: &EngineSnapshot, part: Option<PartId>, content: &mut PropertiesContent) {
    if engine.project().active_scene().is_some_and(|scene| scene.rigid_body_world.is_some()) {
        content.physics.push(PhysicsCard {
            kind: "RIGID_BODY_WORLD".to_owned(),
            tab: SCENE_TAB.to_owned(),
            struct_name: "RigidBodyWorld".to_owned(),
            path: "scene.rigid_body_world".to_owned(),
            object_path: "scene".to_owned(),
            cache_slot: 0,
        });
    }

    let holders = physics_holders_of(engine, part);
    let has_particle_system = holders.as_ref().is_some_and(|found| found.particle_systems > 0);

    content.local_values.extend([
        (PARTICLE_SYSTEM_READ.to_owned(), ShownValue::Flag(has_particle_system)),
        (PINNED_BLOCK_READ.to_owned(), ShownValue::Flag(false)),
    ]);

    let Some(holders) = holders else { return };

    content.physics.extend(physics_cards_of(&holders));
    content.physics_buttons = enable_buttons_of(&holders);
}

fn physics_holders_of(engine: &EngineSnapshot, part: Option<PartId>) -> Option<PhysicsHolders> {
    let found = engine.project().parts().iter().find(|candidate| Some(candidate.id) == part)?;
    let object = format!("objects[\"{}\"]", quoted(&found.name));
    let modifiers: Vec<(&'static str, usize, String)> = found
        .modifiers
        .iter()
        .enumerate()
        .filter_map(|(index, modifier)| {
            let struct_name = modifier.settings.struct_name();
            let kind = MODIFIER_KINDS_BY_STRUCT.get(struct_name).copied()?;

            Some((kind, index, format!("{object}.modifiers[\"{}\"]", quoted(&modifier.name))))
        })
        .collect();

    let has_collision_modifier = modifiers.iter().any(|(kind, _, _)| *kind == "COLLISION");

    Some(PhysicsHolders {
        object,
        canvas_surface: active_canvas_surface(engine, found.id),
        field: found.physics.field.is_some(),
        collision: has_collision_modifier || found.physics.collision.is_some(),
        modifiers,
        rigid_body: found.physics.rigid_body.is_some(),
        rigid_body_constraint: found.physics.rigid_body_constraint.is_some(),
        particle_systems: found.physics.particle_systems.len(),
        kind: object_kind_name(&found.kind),
    })
}

fn object_kind_name(kind: &ObjectKind) -> &'static str {
    match kind {
        ObjectKind::Mesh => "MESH",
        ObjectKind::Curve { .. } => "CURVE",
        ObjectKind::Surface { .. } => "SURFACE",
        ObjectKind::Text { .. } => "FONT",
        ObjectKind::Lattice { .. } => "LATTICE",
        _ => "OTHER",
    }
}

fn physics_cards_of(holders: &PhysicsHolders) -> Vec<PhysicsCard> {
    let mut cards = Vec::new();
    let mut card = |kind: &str, struct_name: &str, path: String, tab: &str, cache_slot: u32| {
        cards.push(PhysicsCard {
            kind: kind.to_owned(),
            tab: tab.to_owned(),
            struct_name: struct_name.to_owned(),
            path,
            object_path: holders.object.clone(),
            cache_slot,
        });
    };

    if holders.field {
        card("FORCE_FIELD", "FieldSettings", format!("{}.physics.field", holders.object), PHYSICS_TAB, 0);
    }
    if holders.collision {
        card("COLLISION", "CollisionSettings", format!("{}.physics.collision", holders.object), PHYSICS_TAB, 0);
    }
    if holders.rigid_body {
        card("RIGID_BODY", "RigidBodyObject", format!("{}.physics.rigid_body", holders.object), PHYSICS_TAB, 0);
    }
    if holders.rigid_body_constraint {
        card(
            "RIGID_BODY_CONSTRAINT",
            "RigidBodyConstraint",
            format!("{}.physics.rigid_body_constraint", holders.object),
            PHYSICS_TAB,
            0,
        );
    }

    let mut kind_ordinals: Vec<(&str, u32)> = Vec::new();

    for (kind, _, path) in &holders.modifiers {
        if *kind == "COLLISION" {
            continue;
        }

        let Some(struct_name) = MODIFIER_STRUCTS_BY_KIND.get(kind).copied() else {
            continue;
        };

        let ordinal = match kind_ordinals.iter_mut().find(|(listed, _)| listed == kind) {
            Some((_, counted)) => {
                *counted += 1;

                *counted
            }
            None => {
                kind_ordinals.push((kind, 0));

                0
            }
        };
        let cache_slot = if *kind == "DYNAMIC_PAINT" { holders.canvas_surface } else { ordinal };

        card(kind, struct_name, path.clone(), PHYSICS_TAB, cache_slot);
    }

    for index in 0..holders.particle_systems {
        card(
            "PARTICLES",
            "ParticleSystem",
            format!("{}.physics.particle_systems[{index}]", holders.object),
            PARTICLES_TAB,
            index as u32,
        );
    }

    cards
}

fn enable_buttons_of(holders: &PhysicsHolders) -> Vec<PhysicsEnableButton> {
    BUTTON_ORDER
        .iter()
        .filter(|kind| shows_button(holders.kind, kind))
        .map(|kind| PhysicsEnableButton {
            kind: (*kind).to_owned(),
            holder_path: holder_path_of(holders, kind),
            modifier_index: holders.modifiers.iter().find(|(listed, _, _)| listed == kind).map(|(_, index, _)| *index),
        })
        .collect()
}

fn shows_button(object_kind: &str, button: &str) -> bool {
    if EVERY_OBJECT_BUTTONS.contains(&button) {
        return true;
    }
    if button == "SOFT_BODY" {
        return SOFT_BODY_KINDS.contains(&object_kind);
    }

    object_kind == "MESH"
}

fn holder_path_of(holders: &PhysicsHolders, button: &str) -> Option<String> {
    let object = &holders.object;

    match button {
        "FORCE_FIELD" => holders.field.then(|| format!("{object}.physics.field")),
        "COLLISION" => holders.collision.then(|| format!("{object}.physics.collision")),
        "RIGID_BODY" => holders.rigid_body.then(|| format!("{object}.physics.rigid_body")),
        "RIGID_BODY_CONSTRAINT" => {
            holders.rigid_body_constraint.then(|| format!("{object}.physics.rigid_body_constraint"))
        }
        _ => holders.modifiers.iter().find(|(listed, _, _)| *listed == button).map(|(_, _, path)| path.clone()),
    }
}
