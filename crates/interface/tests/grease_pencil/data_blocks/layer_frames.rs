use melyth_action_values::document::grease_pencil_id::GreasePencilId;
use melyth_grease_pencil::data::frame::GreasePencilFrame;
use melyth_grease_pencil::data::grease_pencil::{GreasePencil, NodePlacement};
use melyth_grease_pencil::data::layer::Layer;
use melyth_grease_pencil::data::layer_tree::LayerTreeNode;
use melyth_action_values::grease_pencil::grease_pencil_choices::FrameKeyType;

#[test]
fn a_fixed_duration_frame_gets_an_end_frame_and_a_zero_duration_frame_holds() {
    let mut layer = Layer::new("Layer");

    layer.add_frame(1, 5);
    layer.add_frame(20, 0);

    assert_eq!(layer.sorted_keys(), vec![1, 6, 20]);
    assert!(layer.frames[&6].is_end());
    assert!(layer.frames[&20].implicit_hold);
    assert_eq!(layer.frame_duration_at(3), Some(5));
    assert_eq!(layer.frame_duration_at(25), None);
    assert!(layer.frame_at(7).is_none(), "an end frame shows nothing");
    assert_eq!(layer.start_frame_at(25), Some(20));
}

#[test]
fn inserting_inside_a_held_range_drops_the_trailing_end_frame() {
    let mut layer = Layer::new("Layer");

    layer.add_frame(1, 10);
    layer.add_frame(5, 0);

    assert_eq!(layer.sorted_keys(), vec![1, 5]);
    assert!(layer.frames[&5].implicit_hold);
}

#[test]
fn removing_a_frame_after_a_fixed_frame_leaves_an_end_frame() {
    let mut layer = Layer::new("Layer");

    layer.add_frame(1, 4);
    layer.add_frame(5, 0);

    assert!(layer.remove_frame(5));
    assert!(layer.frames[&5].is_end(), "the fixed frame before still ends at 5");
    assert!(!layer.remove_frame(42));
}

#[test]
fn a_new_layer_takes_the_reference_defaults() {
    let layer = Layer::new("Layer");

    assert!(layer.node.use_lights);
    assert!(!layer.node.use_masks);
    assert_eq!(layer.opacity, 1.0);
    assert_eq!(layer.scale, glam::Vec3::ONE);
}

#[test]
fn layer_names_are_unique_and_groups_nest() {
    let mut grease_pencil = GreasePencil::new(GreasePencilId(1), "Stroke");
    let first = grease_pencil.add_layer(None, "Layer");
    let second = grease_pencil.add_layer(None, "Layer");
    let group = grease_pencil.add_layer_group(None, "");
    let inner = grease_pencil.add_layer(Some(&group), "Ink");

    assert_eq!((first.as_str(), second.as_str(), group.as_str()), ("Layer", "Layer.001", "Group"));
    assert_eq!(grease_pencil.layer_names(), vec!["Layer", "Layer.001", "Ink"]);
    assert!(grease_pencil.descends_from(&inner, &group));
    assert!(grease_pencil.move_node(&first, NodePlacement::Top));
    assert_eq!(grease_pencil.root.children.last().map(LayerTreeNode::name), Some("Layer"));
}

#[test]
fn removing_the_active_layer_activates_the_one_below() {
    let mut grease_pencil = GreasePencil::new(GreasePencilId(1), "Stroke");
    let bottom = grease_pencil.add_layer(None, "Bottom");
    let top = grease_pencil.add_layer(None, "Top");

    grease_pencil.set_active_node(Some(&top));
    grease_pencil.remove_node(&top, false);

    assert_eq!(grease_pencil.active_node.as_deref(), Some(bottom.as_str()));
}

#[test]
fn removing_frames_drops_their_unused_drawings_and_remaps_the_rest() {
    let mut grease_pencil = GreasePencil::new(GreasePencilId(1), "Stroke");
    let layer = grease_pencil.add_layer(None, "Layer");

    grease_pencil.insert_frame(&layer, 1, 0, FrameKeyType::Keyframe);
    grease_pencil.insert_frame(&layer, 10, 0, FrameKeyType::Breakdown);
    grease_pencil.remove_frames(&layer, &[1]);

    assert_eq!(grease_pencil.drawings.len(), 1);
    assert_eq!(grease_pencil.layer(&layer).and_then(|found| found.drawing_index_at(10)), Some(0));
    assert_eq!(
        grease_pencil.layer(&layer).map(|found| found.frames[&10]),
        Some(GreasePencilFrame {
            key_type: FrameKeyType::Breakdown,
            implicit_hold: true,
            ..GreasePencilFrame::with_drawing(0)
        })
    );
}

#[test]
fn an_instanced_duplicate_shares_the_drawing() {
    let mut grease_pencil = GreasePencil::new(GreasePencilId(1), "Stroke");
    let layer = grease_pencil.add_layer(None, "Layer");

    grease_pencil.insert_frame(&layer, 1, 0, FrameKeyType::Keyframe);

    assert!(grease_pencil.insert_duplicate_frame(&layer, 1, 5, true));
    assert!(grease_pencil.insert_duplicate_frame(&layer, 1, 9, false));
    assert_eq!(grease_pencil.frame_user_counts(), vec![2, 1]);
}
