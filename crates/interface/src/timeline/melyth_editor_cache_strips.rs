use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use melyth_action_values::document::part::id::PartId;
use melyth_interface_draw::cache_strips::cache_strip::{CacheDisplaySettings, CacheStrip, CacheStripKind, CacheStripState};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::sim_cache_core::cache_owner::CacheKind;
use melyth_foundation::sim_cache_core::cache_status::{CacheSpanState, CacheStatusSpan};
use melyth_operators::point_cache_application::{WORLD_PART, cache_status_spans};
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_rigging_core::action_values_preferences_tools_requests::timeline_settings;

pub fn stored_flag(preferences: Option<&AppWindowSnapshot>, key: &str, standard: bool) -> bool {
    match preferences.and_then(|stored| stored.values.get(key)) {
        Some(ShownValue::Flag(flag)) => *flag,
        _ => standard,
    }
}

pub fn cache_display_in(preferences: Option<&AppWindowSnapshot>) -> CacheDisplaySettings {
    let shown = |key: &str| stored_flag(preferences, key, true);

    CacheDisplaySettings {
        shows_cache: shown(timeline_settings::SHOWS_CACHE_KEY),
        soft_body: shown(timeline_settings::CACHE_SOFT_BODY_KEY),
        particles: shown(timeline_settings::CACHE_PARTICLES_KEY),
        cloth: shown(timeline_settings::CACHE_CLOTH_KEY),
        simulation_nodes: shown(timeline_settings::CACHE_SIMULATION_NODES_KEY),
        smoke: shown(timeline_settings::CACHE_SMOKE_KEY),
        dynamic_paint: shown(timeline_settings::CACHE_DYNAMIC_PAINT_KEY),
        rigid_body: shown(timeline_settings::CACHE_RIGID_BODY_KEY),
    }
}

fn strip_kind_of(kind: CacheKind) -> Option<CacheStripKind> {
    match kind {
        CacheKind::SoftBody => Some(CacheStripKind::SoftBody),
        CacheKind::Particles | CacheKind::HairDynamics => Some(CacheStripKind::Particles),
        CacheKind::Cloth => Some(CacheStripKind::Cloth),
        CacheKind::Fluid => Some(CacheStripKind::Smoke),
        CacheKind::DynamicPaint => Some(CacheStripKind::DynamicPaint),
        CacheKind::RigidBodyWorld => Some(CacheStripKind::RigidBody),
        CacheKind::SimulationZone => Some(CacheStripKind::SimulationNodes),
        CacheKind::SpringBones | CacheKind::Collision | CacheKind::Ocean => None,
    }
}

fn strip_state_of(state: CacheSpanState) -> CacheStripState {
    match state {
        CacheSpanState::Cached => CacheStripState::Cached,
        CacheSpanState::Baked => CacheStripState::Baked,
        CacheSpanState::Outdated => CacheStripState::Outdated,
        CacheSpanState::Baking => CacheStripState::Baking,
        CacheSpanState::Previewed => CacheStripState::Previewed,
    }
}

fn span_is_of_active_part(span: &CacheStatusSpan, active: PartId, active_is_rigid_body: bool) -> bool {
    if span.owner.kind == CacheKind::RigidBodyWorld {
        return span.owner.part == WORLD_PART && active_is_rigid_body;
    }

    span.owner.part == active.0
}

pub fn active_object_cache_strips(engine: &EngineSnapshot) -> Vec<CacheStrip> {
    let project = engine.project();
    let Some(active) = project.active_part() else { return Vec::new() };

    let active_is_rigid_body = project.part(active).is_some_and(|part| part.physics.rigid_body.is_some());

    cache_status_spans(engine)
        .into_iter()
        .filter(|span| span_is_of_active_part(span, active, active_is_rigid_body))
        .filter_map(|span| {
            Some(CacheStrip {
                kind: strip_kind_of(span.owner.kind)?,
                slot: span.owner.slot,
                state: strip_state_of(span.state),
                frame_start: span.frame_start,
                frame_end: span.frame_end,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_foundation::sim_cache_core::cache_owner::CacheOwner;

    #[test]
    fn every_drawn_kind_stands_for_the_cache_menu_row_its_cache_names() {
        for kind in CacheKind::ALL {
            let drawn = strip_kind_of(kind).map(CacheStripKind::property_identifier);

            assert_eq!(drawn, kind.timeline_identifier(), "{kind:?}");
        }
    }

    #[test]
    fn the_rigid_body_world_strip_waits_for_an_active_object_that_is_a_rigid_body() {
        let world = CacheStatusSpan {
            owner: CacheOwner { part: WORLD_PART, kind: CacheKind::RigidBodyWorld, slot: 0 },
            frame_start: 1,
            frame_end: 10,
            state: CacheSpanState::Cached,
        };

        assert!(span_is_of_active_part(&world, PartId(7), true));
        assert!(!span_is_of_active_part(&world, PartId(7), false));
    }

    #[test]
    fn preferences_that_name_nothing_leave_every_cache_shown() {
        assert_eq!(cache_display_in(None), CacheDisplaySettings::default());
        assert_eq!(cache_display_in(Some(&AppWindowSnapshot::default())), CacheDisplaySettings::default());

        let mut cloth_hidden = AppWindowSnapshot::default();

        cloth_hidden.values.insert(timeline_settings::CACHE_CLOTH_KEY.to_owned(), ShownValue::Flag(false));

        assert_eq!(
            cache_display_in(Some(&cloth_hidden)),
            CacheDisplaySettings { cloth: false, ..CacheDisplaySettings::default() }
        );
    }
}
