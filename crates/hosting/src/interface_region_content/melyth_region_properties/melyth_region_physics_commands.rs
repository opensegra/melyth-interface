#[cfg(test)]
mod tests {
    use melyth_action_values::operator_connection::OperatorId;
    use melyth_action_values::operator_connection::choice::OperatorChoice;
    use melyth_action_values::sculpt_paint::physics_dynamic::DynamicPaintType;
    use melyth_interface::operations::cache_operator_site::CacheOperatorSite;
    use melyth_interface::panels::properties_content::PhysicsCard;
    use melyth_interface::panels::properties_content::PropertiesContent;
    use melyth_interface::region::melyth_region_physics_commands::{
        physics_cache_request, physics_tab_operator_request,
    };
    use melyth_actions::operator_ids::Action;
    use melyth_actions::actions_physics::dynamic_paint_action::{DynamicPaintAction, DynamicPaintOutput};
    use melyth_actions::actions_physics::force_field_action::ForceFieldAction;
    use melyth_actions::actions_physics::point_cache_action::PointCacheKind;
    use melyth_actions::actions_physics::point_cache_action::{PointCacheAction, PointCacheTarget};
    use melyth_actions::actions_physics::rigid_body_action::RigidBodyAction;

    fn content_with(cards: Vec<PhysicsCard>) -> PropertiesContent {
        PropertiesContent { physics: cards, ..PropertiesContent::default() }
    }

    fn card(kind: &str, cache_slot: u32) -> PhysicsCard {
        PhysicsCard {
            kind: kind.to_owned(),
            tab: "physics".to_owned(),
            struct_name: kind.to_owned(),
            path: "objects[\"Cube\"].physics".to_owned(),
            object_path: "objects[\"Cube\"]".to_owned(),
            cache_slot,
        }
    }

    #[test]
    fn a_cloth_cache_bakes_its_own_cache() {
        let content = content_with(vec![card("CLOTH", 0)]);
        let id = CacheOperatorSite { card: 0, operator: "bake".to_owned() };

        assert_eq!(
            physics_cache_request(&content, &id),
            Some(Action::PointCache(PointCacheAction::Bake {
                target: PointCacheTarget { part: None, kind: PointCacheKind::Cloth, slot: Some(0) },
                bake: Some(true),
            }))
        );
    }

    #[test]
    fn calculate_to_frame_leaves_the_cache_unbaked() {
        let content = content_with(vec![card("PARTICLES", 2)]);
        let id = CacheOperatorSite { card: 0, operator: "bake_to_frame".to_owned() };

        assert_eq!(
            physics_cache_request(&content, &id),
            Some(Action::PointCache(PointCacheAction::Bake {
                target: PointCacheTarget { part: None, kind: PointCacheKind::Particles, slot: Some(2) },
                bake: Some(false),
            }))
        );
    }

    #[test]
    fn the_whole_scene_rows_need_no_card() {
        let content = PropertiesContent::default();
        let bake_all = CacheOperatorSite { card: 7, operator: "bake_all".to_owned() };
        let to_frame = CacheOperatorSite { card: 7, operator: "bake_all_to_frame".to_owned() };

        assert_eq!(
            physics_cache_request(&content, &bake_all),
            Some(Action::PointCache(PointCacheAction::BakeAll { bake: Some(true) }))
        );
        assert_eq!(
            physics_cache_request(&content, &to_frame),
            Some(Action::PointCache(PointCacheAction::BakeAll { bake: Some(false) }))
        );
    }

    #[test]
    fn a_tabs_own_operators_name_their_actions() {
        let forcefield = physics_tab_operator_request(OperatorId::OBJECT_FORCEFIELD_TOGGLE, &OperatorChoice::NONE);
        let body = physics_tab_operator_request(OperatorId::RIGIDBODY_OBJECT_ADD, &OperatorChoice::NONE);
        let bake = physics_tab_operator_request(OperatorId::DPAINT_BAKE, &OperatorChoice::NONE);

        assert_eq!(forcefield, Some(Action::ForceField(ForceFieldAction::ForcefieldToggle { part: None })));
        assert_eq!(body, Some(Action::RigidBody(RigidBodyAction::ObjectAdd { body_type: None })));
        assert_eq!(bake, Some(Action::DynamicPaint(DynamicPaintAction::Bake)));
        assert_eq!(
            physics_tab_operator_request(OperatorId::OBJECT_MODIFIER_ADD, &OperatorChoice::parse_choice("cloth")),
            None
        );
    }

    #[test]
    fn a_chosen_operator_carries_its_choice() {
        let canvas =
            physics_tab_operator_request(OperatorId::DPAINT_TYPE_TOGGLE, &OperatorChoice::parse_choice("canvas"));
        let wetmap = physics_tab_operator_request(OperatorId::DPAINT_OUTPUT_TOGGLE, &OperatorChoice::parse_choice("b"));

        assert_eq!(
            canvas,
            Some(Action::DynamicPaint(DynamicPaintAction::TypeToggle {
                paint_type: DynamicPaintType::from_identifier("CANVAS"),
            }))
        );
        assert_eq!(
            wetmap,
            Some(Action::DynamicPaint(DynamicPaintAction::OutputToggle { output: Some(DynamicPaintOutput::B) }))
        );
    }

    #[test]
    fn a_card_without_a_cache_answers_nothing() {
        let content = content_with(vec![card("FORCE_FIELD", 0)]);
        let id = CacheOperatorSite { card: 0, operator: "bake".to_owned() };

        assert_eq!(physics_cache_request(&content, &id), None);
    }
}
