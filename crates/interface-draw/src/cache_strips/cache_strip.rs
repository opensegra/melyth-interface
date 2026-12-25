#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CacheStripKind {
    SoftBody,
    Particles,
    Cloth,
    Smoke,
    DynamicPaint,
    RigidBody,
    SimulationNodes,
}

impl CacheStripKind {
    pub const ALL: [Self; 7] = [
        Self::SoftBody,
        Self::Particles,
        Self::Cloth,
        Self::Smoke,
        Self::DynamicPaint,
        Self::RigidBody,
        Self::SimulationNodes,
    ];

    pub const fn property_identifier(self) -> &'static str {
        match self {
            Self::SoftBody => "cache_softbody",
            Self::Particles => "cache_particles",
            Self::Cloth => "cache_cloth",
            Self::Smoke => "cache_smoke",
            Self::DynamicPaint => "cache_dynamicpaint",
            Self::RigidBody => "cache_rigidbody",
            Self::SimulationNodes => "cache_simulation_nodes",
        }
    }

    pub const fn stacked_at(self) -> usize {
        match self {
            Self::SoftBody => 0,
            Self::Particles => 1,
            Self::Cloth => 2,
            Self::Smoke => 3,
            Self::DynamicPaint => 4,
            Self::RigidBody => 5,
            Self::SimulationNodes => 6,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheStripState {
    Cached,
    Baked,
    Outdated,
    Baking,
    Previewed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CacheStrip {
    pub kind: CacheStripKind,
    pub slot: u32,
    pub state: CacheStripState,
    pub frame_start: i32,
    pub frame_end: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CacheDisplaySettings {
    pub shows_cache: bool,
    pub soft_body: bool,
    pub particles: bool,
    pub cloth: bool,
    pub simulation_nodes: bool,
    pub smoke: bool,
    pub dynamic_paint: bool,
    pub rigid_body: bool,
}

impl Default for CacheDisplaySettings {
    fn default() -> Self {
        Self {
            shows_cache: true,
            soft_body: true,
            particles: true,
            cloth: true,
            simulation_nodes: true,
            smoke: true,
            dynamic_paint: true,
            rigid_body: true,
        }
    }
}

impl CacheDisplaySettings {
    pub fn shows_kind(&self, kind: CacheStripKind) -> bool {
        if !self.shows_cache {
            return false;
        }

        match kind {
            CacheStripKind::SoftBody => self.soft_body,
            CacheStripKind::Particles => self.particles,
            CacheStripKind::Cloth => self.cloth,
            CacheStripKind::Smoke => self.smoke,
            CacheStripKind::DynamicPaint => self.dynamic_paint,
            CacheStripKind::RigidBody => self.rigid_body,
            CacheStripKind::SimulationNodes => self.simulation_nodes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_stands_for_one_of_the_recorded_cache_menu_rows() {
        let identifiers: Vec<&str> = CacheStripKind::ALL.iter().map(|kind| kind.property_identifier()).collect();

        assert_eq!(
            identifiers,
            [
                "cache_softbody",
                "cache_particles",
                "cache_cloth",
                "cache_smoke",
                "cache_dynamicpaint",
                "cache_rigidbody",
                "cache_simulation_nodes",
            ]
        );
    }

    #[test]
    fn the_kinds_stack_in_the_order_the_reference_lists_its_point_caches() {
        let stacked: Vec<usize> = CacheStripKind::ALL.iter().map(|kind| kind.stacked_at()).collect();

        assert_eq!(stacked, [0, 1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn every_cache_is_shown_until_a_toggle_is_turned_off() {
        let shown = CacheDisplaySettings::default();
        let without_cloth = CacheDisplaySettings { cloth: false, ..CacheDisplaySettings::default() };
        let hidden = CacheDisplaySettings { shows_cache: false, ..CacheDisplaySettings::default() };

        assert!(CacheStripKind::ALL.iter().all(|kind| shown.shows_kind(*kind)));
        assert!(!without_cloth.shows_kind(CacheStripKind::Cloth));
        assert!(without_cloth.shows_kind(CacheStripKind::SoftBody));
        assert!(CacheStripKind::ALL.iter().all(|kind| !hidden.shows_kind(*kind)));
    }
}
