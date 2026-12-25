use crate::operations::cache_operator_site::CacheOperatorSite;
use crate::panels::properties_content::PropertiesContent;
use melyth_action_values::document::property_owner_part_record::PropertyOwner;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::{ChoicePart, OperatorChoice};
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_action_values::sculpt_paint::physics_dynamic::DynamicPaintType;
use melyth_actions::data::DataAction;
use melyth_actions::operator_ids::Action;
use melyth_operators::physics_card_lists::PhysicsCardKind;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_actions::actions_physics::boid_action::{BoidAction, BoidRuleType};
use melyth_actions::actions_physics::dynamic_paint_action::{DynamicPaintAction, DynamicPaintOutput};
use melyth_actions::actions_physics::force_field_action::ForceFieldAction;
use melyth_actions::actions_physics::particle_action::ParticleAction;
use melyth_actions::actions_physics::point_cache_action::{PointCacheAction, PointCacheTarget};
use melyth_actions::actions_physics::rigid_body_action::RigidBodyAction;
use melyth_actions::actions_physics::simulation_node_action::SimulationNodeAction;

pub fn physics_cache_request(content: &PropertiesContent, site: &CacheOperatorSite) -> Option<Action> {
    let whole_scene = match site.operator.as_str() {
        "bake_all" => Some(PointCacheAction::BakeAll { bake: Some(true) }),
        "bake_all_to_frame" => Some(PointCacheAction::BakeAll { bake: Some(false) }),
        "free_bake_all" => Some(PointCacheAction::FreeBakeAll),
        _ => None,
    };

    if let Some(built) = whole_scene {
        return Some(Action::PointCache(built));
    }

    let card = content.physics.get(site.card)?;
    let kind = PhysicsCardKind::of_card(&card.kind)?.point_cache_kind();
    let target = PointCacheTarget { part: None, kind, slot: Some(card.cache_slot) };
    let built = match site.operator.as_str() {
        "bake" => PointCacheAction::Bake { target, bake: Some(true) },
        "bake_to_frame" => PointCacheAction::Bake { target, bake: Some(false) },
        "free_bake" => PointCacheAction::FreeBake { target },
        "bake_from_cache" => PointCacheAction::BakeFromCache { target },
        "add" => PointCacheAction::Add { target },
        "remove" => PointCacheAction::Remove { target },
        _ => return None,
    };

    Some(Action::PointCache(built))
}

pub fn particle_tab_action(operator: OperatorId, choice: &OperatorChoice) -> Option<ParticleAction> {
    let built = match (operator, choice.parts()) {
        (OperatorId::OBJECT_PARTICLE_SYSTEM_ADD, []) => ParticleAction::ParticleSystemAdd { part: None },
        (OperatorId::OBJECT_PARTICLE_SYSTEM_REMOVE, []) => {
            ParticleAction::ParticleSystemRemove { part: None, system: None }
        }
        (OperatorId::PARTICLE_NEW_TARGET, []) => ParticleAction::NewTarget { part: None, system: None },
        (OperatorId::PARTICLE_TARGET_REMOVE, []) => ParticleAction::TargetRemove { part: None, system: None },
        (OperatorId::PARTICLE_TARGET_MOVE_UP, []) => ParticleAction::TargetMoveUp { part: None, system: None },
        (OperatorId::PARTICLE_TARGET_MOVE_DOWN, []) => ParticleAction::TargetMoveDown { part: None, system: None },
        (OperatorId::PARTICLE_DUPLIOB_COPY, []) => ParticleAction::DupliobCopy { part: None, system: None },
        (OperatorId::PARTICLE_DUPLIOB_REMOVE, []) => ParticleAction::DupliobRemove { part: None, system: None },
        (OperatorId::PARTICLE_DUPLIOB_MOVE_UP, []) => ParticleAction::DupliobMoveUp { part: None, system: None },
        (OperatorId::PARTICLE_DUPLIOB_MOVE_DOWN, []) => ParticleAction::DupliobMoveDown { part: None, system: None },
        (OperatorId::PARTICLE_DUPLIOB_REFRESH, []) => ParticleAction::DupliobRefresh { part: None, system: None },
        (OperatorId::TEXTURE_SLOT_MOVE, []) => ParticleAction::TextureSlotMoveUp { part: None, system: None },
        (OperatorId::TEXTURE_SLOT_MOVE, [ChoicePart::Word(ChoiceWord::Down)]) => {
            ParticleAction::TextureSlotMoveDown { part: None, system: None }
        }
        (OperatorId::TEXTURE_SLOT_COPY, []) => ParticleAction::TextureSlotCopy { part: None, system: None },
        (OperatorId::TEXTURE_SLOT_PASTE, []) => ParticleAction::TextureSlotPaste { part: None, system: None },
        _ => return None,
    };

    Some(built)
}

pub fn rigid_body_tab_action(operator: OperatorId) -> Option<RigidBodyAction> {
    let built = match operator {
        OperatorId::RIGIDBODY_OBJECT_ADD => RigidBodyAction::ObjectAdd { body_type: None },
        OperatorId::RIGIDBODY_OBJECT_REMOVE => RigidBodyAction::ObjectRemove,
        OperatorId::RIGIDBODY_CONSTRAINT_ADD => RigidBodyAction::ConstraintAdd { constraint_type: None },
        OperatorId::RIGIDBODY_CONSTRAINT_REMOVE => RigidBodyAction::ConstraintRemove,
        OperatorId::RIGIDBODY_WORLD_ADD => RigidBodyAction::WorldAdd,
        OperatorId::RIGIDBODY_WORLD_REMOVE => RigidBodyAction::WorldRemove,
        _ => return None,
    };

    Some(built)
}

pub fn dynamic_paint_tab_action(operator: OperatorId, choice: &OperatorChoice) -> Option<DynamicPaintAction> {
    let built = match (operator, choice.parts()) {
        (OperatorId::DPAINT_BAKE, []) => DynamicPaintAction::Bake,
        (OperatorId::DPAINT_SURFACE_SLOT_ADD, []) => DynamicPaintAction::SurfaceSlotAdd,
        (OperatorId::DPAINT_SURFACE_SLOT_REMOVE, []) => DynamicPaintAction::SurfaceSlotRemove,
        (OperatorId::DPAINT_TYPE_TOGGLE, [ChoicePart::Word(ChoiceWord::Canvas)]) => {
            DynamicPaintAction::TypeToggle { paint_type: DynamicPaintType::from_identifier("CANVAS") }
        }
        (OperatorId::DPAINT_TYPE_TOGGLE, [ChoicePart::Word(ChoiceWord::Brush)]) => {
            DynamicPaintAction::TypeToggle { paint_type: DynamicPaintType::from_identifier("BRUSH") }
        }
        (OperatorId::DPAINT_OUTPUT_TOGGLE, [ChoicePart::Word(ChoiceWord::A)]) => {
            DynamicPaintAction::OutputToggle { output: Some(DynamicPaintOutput::A) }
        }
        (OperatorId::DPAINT_OUTPUT_TOGGLE, [ChoicePart::Word(ChoiceWord::B)]) => {
            DynamicPaintAction::OutputToggle { output: Some(DynamicPaintOutput::B) }
        }
        _ => return None,
    };

    Some(built)
}

pub fn boid_rule_of(word: ChoiceWord) -> Option<BoidRuleType> {
    [
        (ChoiceWord::Goal, BoidRuleType::Goal),
        (ChoiceWord::Avoid, BoidRuleType::Avoid),
        (ChoiceWord::AvoidCollision, BoidRuleType::AvoidCollision),
        (ChoiceWord::Separate, BoidRuleType::Separate),
        (ChoiceWord::Flock, BoidRuleType::Flock),
        (ChoiceWord::FollowLeader, BoidRuleType::FollowLeader),
        (ChoiceWord::AverageSpeed, BoidRuleType::AverageSpeed),
        (ChoiceWord::Fight, BoidRuleType::Fight),
    ]
    .into_iter()
    .find_map(|(named, rule)| (named == word).then_some(rule))
}

pub fn boid_tab_action(operator: OperatorId, choice: &OperatorChoice) -> Option<BoidAction> {
    let built = match (operator, choice.parts()) {
        (OperatorId::BOID_RULE_ADD, [ChoicePart::Word(rule)]) => {
            BoidAction::RuleAdd { rule_type: Some(boid_rule_of(*rule)?), part: None }
        }
        (OperatorId::BOID_RULE_DEL, []) => BoidAction::RuleDel { part: None },
        (OperatorId::BOID_RULE_MOVE_UP, []) => BoidAction::RuleMoveUp { part: None },
        (OperatorId::BOID_RULE_MOVE_DOWN, []) => BoidAction::RuleMoveDown { part: None },
        _ => return None,
    };

    Some(built)
}

pub fn simulation_tab_action(operator: OperatorId) -> Option<SimulationNodeAction> {
    let built = match operator {
        OperatorId::OBJECT_SIMULATION_NODES_CACHE_BAKE => {
            SimulationNodeAction::SimulationNodesCacheBake { selected: None }
        }
        OperatorId::OBJECT_SIMULATION_NODES_CACHE_CALCULATE_TO_FRAME => {
            SimulationNodeAction::SimulationNodesCacheCalculateToFrame { selected: None }
        }
        OperatorId::OBJECT_SIMULATION_NODES_CACHE_DELETE => {
            SimulationNodeAction::SimulationNodesCacheDelete { selected: None }
        }
        _ => return None,
    };

    Some(built)
}

pub fn physics_tab_operator_request(operator: OperatorId, choice: &OperatorChoice) -> Option<Action> {
    if operator == OperatorId::OBJECT_FORCEFIELD_TOGGLE && choice.is_empty() {
        return Some(Action::ForceField(ForceFieldAction::ForcefieldToggle { part: None }));
    }
    if let Some(built) = particle_tab_action(operator, choice) {
        return Some(Action::Particle(built));
    }
    if let Some(built) = rigid_body_tab_action(operator).filter(|_| choice.is_empty()) {
        return Some(Action::RigidBody(built));
    }
    if let Some(built) = dynamic_paint_tab_action(operator, choice) {
        return Some(Action::DynamicPaint(built));
    }
    if let Some(built) = boid_tab_action(operator, choice) {
        return Some(Action::Boid(built));
    }

    simulation_tab_action(operator).filter(|_| choice.is_empty()).map(Action::SimulationNode)
}

pub fn particle_settings_property_request(
    engine: &(impl EngineReads + ?Sized),
    operator: OperatorId,
    choice: &OperatorChoice,
) -> Option<Action> {
    if operator != OperatorId::WM_PROPERTIES_ADD || choice.parts() != [ChoicePart::Word(ChoiceWord::ParticleSettings)] {
        return None;
    }

    let project = engine.project();
    let part = project.part(project.active_part()?)?;
    let index = part.physics.active_particle_system.unwrap_or(0);
    let system = part.physics.particle_systems.get(index)?;
    let settings = project.particle_settings().by_id(system.settings)?;

    Some(Action::Data(DataAction::AddCustomProperty { owner: PropertyOwner::ParticleSettings(settings.id) }))
}
