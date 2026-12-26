use crate::panels::list_site::card_list_key;
use crate::panels::properties_content::{ListContent, PhysicsCard, PropertiesContent};
use crate::region::melyth_region_list_rows::ListRowRequest;
use crate::region::physics_card_kind::PhysicsCardKind;
use crate::region::strip_tab_reading::read_property;
use melyth_action_values::simulation::physics::particle::edit::ParticleEditType;
use melyth_actions::actions_physics::dynamic_paint_action::DynamicPaintAction;
use melyth_actions::actions_physics::point_cache_action::{PointCacheAction, PointCacheKind, PointCacheTarget};
use melyth_actions::operator_ids::Action;
use melyth_engine_session::physics_facts::{PartPhysicsFacts, PhysicsListRows, PointCacheFacts};
use melyth_engine_session::snapshot_reads::SnapshotReads;

pub const POINT_CACHES: &str = "point_caches";

pub const TARGETS: &str = "targets";

pub const BOID_RULES: &str = "rules";

pub const INSTANCE_WEIGHTS: &str = "instance_weights";

pub const TEXTURE_SLOTS: &str = "texture_slots";

pub const CANVAS_SURFACES: &str = "canvas_surfaces";

pub const PARTICLES_CARD: &str = "PARTICLES";

pub const DYNAMIC_PAINT_CARD: &str = "DYNAMIC_PAINT";

const PARTICLE_EDIT_TYPE: &str = "scene.tool_settings.particle_edit.type";

pub fn listed(rows: PhysicsListRows) -> ListContent {
    let active = Some(rows.active).filter(|index| *index < rows.rows.len());

    ListContent { rows: rows.rows, active, arrival: None, checks: Vec::new(), icons: Vec::new() }
}

pub fn add_physics_card_lists(part: Option<&PartPhysicsFacts>, content: &mut PropertiesContent) {
    let Some(part) = part else { return };

    let mut added: Vec<(String, ListContent)> = Vec::new();

    for (card, found) in content.physics.iter().enumerate() {
        for (list, rows) in card_lists_of(part, found) {
            added.push((card_list_key(Some(card), list), listed(rows)));
        }
    }

    content.add_lists(added);
}

fn edited_point_caches<'part>(
    engine: &dyn SnapshotReads,
    part: &'part PartPhysicsFacts,
) -> Option<&'part PointCacheFacts> {
    if !engine.mode_facts().edits_particles {
        return None;
    }

    let chosen = read_property(engine, PARTICLE_EDIT_TYPE)?;
    let (kind, slot) = match ParticleEditType::from_identifier(chosen.as_text()?)? {
        ParticleEditType::Particles => (PointCacheKind::Particles, u32::try_from(part.particle_systems.active).ok()?),
        ParticleEditType::SoftBody => (PointCacheKind::SoftBody, 0),
        ParticleEditType::Cloth => (PointCacheKind::Cloth, 0),
    };

    part.point_caches.iter().find(|caches| caches.kind == kind && caches.slot == slot)
}

pub fn edited_point_cache_list(engine: &dyn SnapshotReads, part: &PartPhysicsFacts) -> Option<(String, ListContent)> {
    let caches = edited_point_caches(engine, part)?;

    Some((POINT_CACHES.to_owned(), listed(caches.rows.clone())))
}

pub fn edited_point_cache_request(engine: &dyn SnapshotReads, row: usize) -> Option<ListRowRequest> {
    let part = engine.active_part()?;
    let physics = engine.physics_facts(Some(part)).part?;
    let caches = edited_point_caches(engine, &physics)?;

    Some(ListRowRequest::Action(Box::new(Action::PointCache(PointCacheAction::SetActive {
        target: PointCacheTarget { part: Some(part), kind: caches.kind, slot: Some(caches.slot) },
        index: row,
    }))))
}

pub fn card_lists_of(part: &PartPhysicsFacts, card: &PhysicsCard) -> Vec<(&'static str, PhysicsListRows)> {
    let mut lists = Vec::new();

    if let Some(kind) = PhysicsCardKind::of_card(&card.kind).map(PhysicsCardKind::point_cache_kind)
        && let Some(caches) =
            part.point_caches.iter().find(|caches| caches.kind == kind && caches.slot == card.cache_slot)
    {
        lists.push((POINT_CACHES, caches.rows.clone()));
    }

    if card.kind == DYNAMIC_PAINT_CARD
        && let Some(surfaces) = &part.canvas_surfaces
    {
        lists.push((CANVAS_SURFACES, surfaces.clone()));
    }

    if card.kind != PARTICLES_CARD {
        return lists;
    }

    let Some(system) = part.particle_system_lists.get(card.cache_slot as usize) else { return lists };
    let system_lists = [
        (TARGETS, &system.targets),
        (BOID_RULES, &system.boid_rules),
        (INSTANCE_WEIGHTS, &system.instance_weights),
        (TEXTURE_SLOTS, &system.texture_slots),
    ];

    lists.extend(system_lists.into_iter().filter_map(|(list, rows)| Some((list, rows.clone()?))));

    lists
}

pub fn physics_card_row_request(
    content: &PropertiesContent,
    engine: &dyn SnapshotReads,
    (card, list): (usize, &str),
    row: usize,
) -> Option<ListRowRequest> {
    let found = content.physics.get(card)?;
    let part = engine.active_part()?;
    let index = i64::try_from(row).ok()?;

    match list {
        POINT_CACHES => {
            let kind = PhysicsCardKind::of_card(&found.kind).filter(|kind| kind.draws_a_cache_list())?;

            Some(ListRowRequest::Action(Box::new(Action::PointCache(PointCacheAction::SetActive {
                target: PointCacheTarget {
                    part: Some(part),
                    kind: kind.point_cache_kind(),
                    slot: Some(found.cache_slot),
                },
                index: row,
            }))))
        }
        CANVAS_SURFACES => {
            Some(ListRowRequest::Action(Box::new(Action::DynamicPaint(DynamicPaintAction::SurfaceSlotSetActive {
                index: row,
            }))))
        }
        TARGETS => {
            Some(ListRowRequest::Property { path: format!("{}.active_particle_target_index", found.path), index })
        }
        BOID_RULES => Some(ListRowRequest::Property {
            path: format!("{}.settings.boids.active_boid_state.active_boid_rule_index", found.path),
            index,
        }),
        INSTANCE_WEIGHTS => Some(ListRowRequest::Property {
            path: format!("{}.settings.active_instanceweight_index", found.path),
            index,
        }),
        TEXTURE_SLOTS => {
            Some(ListRowRequest::Property { path: format!("{}.settings.active_texture_index", found.path), index })
        }
        _ => None,
    }
}
