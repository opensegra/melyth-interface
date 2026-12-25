use melyth_actions::actions_physics::point_cache_action::PointCacheKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhysicsCardKind {
    RigidBodyWorld,
    Cloth,
    SoftBody,
    DynamicPaint,
    Particles,
}

impl PhysicsCardKind {
    pub fn of_card(kind: &str) -> Option<PhysicsCardKind> {
        match kind {
            "RIGID_BODY_WORLD" => Some(PhysicsCardKind::RigidBodyWorld),
            "CLOTH" => Some(PhysicsCardKind::Cloth),
            "SOFT_BODY" => Some(PhysicsCardKind::SoftBody),
            "DYNAMIC_PAINT" => Some(PhysicsCardKind::DynamicPaint),
            "PARTICLES" => Some(PhysicsCardKind::Particles),
            _ => None,
        }
    }

    pub fn point_cache_kind(self) -> PointCacheKind {
        match self {
            PhysicsCardKind::RigidBodyWorld => PointCacheKind::RigidBodyWorld,
            PhysicsCardKind::Cloth => PointCacheKind::Cloth,
            PhysicsCardKind::SoftBody => PointCacheKind::SoftBody,
            PhysicsCardKind::DynamicPaint => PointCacheKind::DynamicPaint,
            PhysicsCardKind::Particles => PointCacheKind::Particles,
        }
    }

    pub fn draws_a_cache_list(self) -> bool {
        self != PhysicsCardKind::RigidBodyWorld
    }
}
