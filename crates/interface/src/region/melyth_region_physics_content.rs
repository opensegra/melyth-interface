use std::collections::HashMap;
use std::sync::LazyLock;

use crate::panels::properties_content::{PhysicsCard, PhysicsEnableButton, PropertiesContent};
use melyth_engine_session::physics_facts::{PartPhysicsFacts, PhysicsFacts, PhysicsHolderKind};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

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

const EVERY_OBJECT_BUTTONS: [&str; 2] = ["FORCE_FIELD", "RIGID_BODY_CONSTRAINT"];

struct PhysicsHolders {
    object: String,
    canvas_surface: u32,
    modifiers: Vec<(&'static str, usize, String)>,
    field: bool,
    collision: bool,
    rigid_body: bool,
    rigid_body_constraint: bool,
    active_particle_system: Option<usize>,
    kind: PhysicsHolderKind,
}

pub fn add_physics_content(facts: &PhysicsFacts, content: &mut PropertiesContent) {
    if facts.has_rigid_body_world {
        content.physics.push(PhysicsCard {
            kind: "RIGID_BODY_WORLD".to_owned(),
            tab: SCENE_TAB.to_owned(),
            struct_name: "RigidBodyWorld".to_owned(),
            path: "scene.rigid_body_world".to_owned(),
            object_path: "scene".to_owned(),
            cache_slot: 0,
        });
    }

    let holders = facts.part.as_ref().map(physics_holders_of);
    let has_particle_system = holders.as_ref().is_some_and(|found| found.active_particle_system.is_some());

    content.local_values.extend([
        (PARTICLE_SYSTEM_READ.to_owned(), ShownValue::Flag(has_particle_system)),
        (PINNED_BLOCK_READ.to_owned(), ShownValue::Flag(false)),
    ]);

    let Some(holders) = holders else { return };

    content.physics.extend(physics_cards_of(&holders));
    content.physics_buttons = enable_buttons_of(&holders);
}

pub fn particle_owner_roots(facts: &PartPhysicsFacts) -> Vec<(&'static str, String)> {
    let holders = physics_holders_of(facts);
    let system =
        holders.active_particle_system.map(|index| format!("{}.physics.particle_systems[{index}]", holders.object));

    system
        .map(|system| {
            vec![("particles:ParticleSettings", format!("{system}.settings")), ("particles:ParticleSystem", system)]
        })
        .unwrap_or_default()
}

fn physics_holders_of(found: &PartPhysicsFacts) -> PhysicsHolders {
    let object = format!("objects[\"{}\"]", quoted(&found.name));
    let modifiers: Vec<(&'static str, usize, String)> = found
        .modifiers
        .iter()
        .enumerate()
        .filter_map(|(index, modifier)| {
            let kind = MODIFIER_KINDS_BY_STRUCT.get(modifier.struct_name.as_str()).copied()?;

            Some((kind, index, format!("{object}.modifiers[\"{}\"]", quoted(&modifier.name))))
        })
        .collect();

    let has_collision_modifier = modifiers.iter().any(|(kind, _, _)| *kind == "COLLISION");

    PhysicsHolders {
        object,
        canvas_surface: found.active_canvas_surface,
        field: found.has_field,
        collision: has_collision_modifier || found.has_collision,
        modifiers,
        rigid_body: found.has_rigid_body,
        rigid_body_constraint: found.has_rigid_body_constraint,
        active_particle_system: Some(found.particle_systems.active)
            .filter(|active| *active < found.particle_systems.rows.len()),
        kind: found.holder_kind,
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

    if let Some(index) = holders.active_particle_system {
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

fn shows_button(object_kind: PhysicsHolderKind, button: &str) -> bool {
    if EVERY_OBJECT_BUTTONS.contains(&button) {
        return true;
    }
    if button == "SOFT_BODY" {
        return object_kind != PhysicsHolderKind::Other;
    }

    object_kind == PhysicsHolderKind::Mesh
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
