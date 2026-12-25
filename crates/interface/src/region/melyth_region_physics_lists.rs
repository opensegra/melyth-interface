use crate::panels::list_site::card_list_key;
use crate::panels::properties_content::{ListContent, PhysicsCard, PropertiesContent};
use crate::region::melyth_region_list_rows::ListRowRequest;
use melyth_action_values::document::part::id::PartId;
use melyth_actions::operator_ids::Action;
use melyth_operators::physics_card_lists::{
    PhysicsCardKind, PhysicsListRows, boid_rule_rows, canvas_surface_rows, instance_weight_rows, particle_target_rows,
    particle_texture_slot_rows, point_cache_rows,
};
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_actions::actions_physics::dynamic_paint_action::DynamicPaintAction;
use melyth_actions::actions_physics::point_cache_action::{PointCacheAction, PointCacheTarget};

pub const POINT_CACHES: &str = "point_caches";

pub const TARGETS: &str = "targets";

pub const BOID_RULES: &str = "rules";

pub const INSTANCE_WEIGHTS: &str = "instance_weights";

pub const TEXTURE_SLOTS: &str = "texture_slots";

pub const CANVAS_SURFACES: &str = "canvas_surfaces";

pub const PARTICLES_CARD: &str = "PARTICLES";

pub const DYNAMIC_PAINT_CARD: &str = "DYNAMIC_PAINT";

pub fn listed(rows: PhysicsListRows) -> ListContent {
    let active = Some(rows.active).filter(|index| *index < rows.rows.len());

    ListContent { rows: rows.rows, active, arrival: None }
}

pub fn add_physics_card_lists(engine: &EngineSnapshot, part: Option<PartId>, content: &mut PropertiesContent) {
    let Some(part) = part else { return };

    let mut added: Vec<(String, ListContent)> = Vec::new();

    for (card, found) in content.physics.iter().enumerate() {
        for (list, rows) in card_lists_of(engine, part, found) {
            added.push((card_list_key(Some(card), list), listed(rows)));
        }
    }

    content.add_lists(added);
}

pub fn card_lists_of(
    engine: &EngineSnapshot,
    part: PartId,
    card: &PhysicsCard,
) -> Vec<(&'static str, PhysicsListRows)> {
    let mut lists = Vec::new();

    if let Some(kind) = PhysicsCardKind::of_card(&card.kind)
        && let Some(caches) = point_cache_rows(engine, part, kind, card.cache_slot)
    {
        lists.push((POINT_CACHES, caches));
    }

    if card.kind == DYNAMIC_PAINT_CARD
        && let Some(surfaces) = canvas_surface_rows(engine, part)
    {
        lists.push((CANVAS_SURFACES, surfaces));
    }

    if card.kind != PARTICLES_CARD {
        return lists;
    }

    let system = card.cache_slot;

    lists.extend(particle_target_rows(engine, part, system).map(|rows| (TARGETS, rows)));
    lists.extend(boid_rule_rows(engine, part, system).map(|rows| (BOID_RULES, rows)));
    lists.extend(instance_weight_rows(engine, part, system).map(|rows| (INSTANCE_WEIGHTS, rows)));
    lists.extend(particle_texture_slot_rows(engine, part, system).map(|rows| (TEXTURE_SLOTS, rows)));

    lists
}

pub fn physics_card_row_request(
    content: &PropertiesContent,
    engine: &EngineSnapshot,
    (card, list): (usize, &str),
    row: usize,
) -> Option<ListRowRequest> {
    let found = content.physics.get(card)?;
    let part = engine.project().active_part()?;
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
