use std::collections::HashMap;

use melyth_action_values::mask::data_block::MaskData;
use melyth_action_values::mask::spline::MaskSplinePoint;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

use crate::panels::properties_content::{ListContent, PropertiesContent};
use crate::region::live_property::LiveProperty;
use crate::region::live_property_reading::live_property_of;
use crate::region::path_key_quoting::quoted;

pub const MASK_LAYERS_LIST: &str = "mask_layers";
pub const MASK_PATH_PREFIX: &str = "masks[";

const MASK_OWNERS: [(&str, &str); 4] = [
    ("Mask", ""),
    ("MaskLayer", ".layers.active"),
    ("MaskSpline", ".layers.active.splines.active"),
    ("MaskParent", ".layers.active.splines.active_point.parent"),
];
const PARENT_CLIP_FIELD: &str = "MaskParent.id";
const PANEL_FIELDS: [&str; 14] = [
    "MaskLayer.blend",
    "MaskLayer.falloff",
    "MaskLayer.fill_solver",
    "MaskLayer.use_fill_overlap",
    "MaskLayer.use_fill_holes",
    "MaskSpline.offset_mode",
    "MaskSpline.weight_interpolation",
    "MaskSpline.use_cyclic",
    "MaskSpline.use_fill",
    "MaskSpline.use_self_intersection_check",
    PARENT_CLIP_FIELD,
    "MaskParent.type",
    "MaskParent.parent",
    "MaskParent.sub_parent",
];

fn mask_root(name: &str, suffix: &str) -> String {
    format!("{MASK_PATH_PREFIX}\"{}\"]{suffix}", quoted(name))
}

pub fn active_mask_layer_path(name: &str) -> String {
    mask_root(name, ".active_layer_index")
}

pub fn mask_field_path(name: &str, field: &str) -> Option<String> {
    let (owner, identifier) = field.split_once('.')?;
    let (_, suffix) = MASK_OWNERS.iter().find(|(listed, _)| *listed == owner)?;

    Some(format!("{}.{identifier}", mask_root(name, suffix)))
}

fn active_point(mask: &MaskData) -> Option<&MaskSplinePoint> {
    let layer = mask.layers.get(mask.active_layer_index?)?;
    let (spline, point) = layer.active_point?;

    layer.splines.get(spline)?.points.get(point)
}

pub fn add_mask_panel_content(mask: &MaskData, content: &mut PropertiesContent) {
    let rows: Vec<String> = mask.layers.iter().map(|layer| layer.name.clone()).collect();
    let active = mask.active_layer_index.filter(|index| *index < rows.len());

    content.owner_roots.extend(MASK_OWNERS.map(|(owner, suffix)| (owner.to_owned(), mask_root(&mask.name, suffix))));
    content.add_list((
        MASK_LAYERS_LIST.to_owned(),
        ListContent { active, rows, arrival: None, checks: Vec::new(), icons: Vec::new() },
    ));
}

pub fn mask_panel_reads(mask: &MaskData) -> [(&'static str, ShownValue); 3] {
    let layer = mask.active_layer_index.and_then(|index| mask.layers.get(index));
    let spline = layer.and_then(|found| found.splines.get(found.active_spline?));

    [
        ("MaskLayers.active", ShownValue::Flag(layer.is_some())),
        ("MaskSplines.active", ShownValue::Flag(spline.is_some())),
        ("MaskSplines.active_point", ShownValue::Flag(active_point(mask).is_some())),
    ]
}

fn parent_clip_row(engine: &dyn SnapshotReads, mask: &MaskData) -> LiveProperty {
    let parent = active_point(mask).map(|point| &point.parent);
    let named = parent.and_then(|parent| parent.clip.clone()).unwrap_or_default();
    let options = engine
        .movie_clip_names()
        .into_iter()
        .map(|name| ChoiceOption { identifier: name.clone(), label: name, icon: None, tooltip: None, arrives: None })
        .collect();

    LiveProperty {
        value: ShownValue::Text(named),
        control: Some(PropertyControl::Search { options }),
        settable: parent.is_some(),
        arrives: None,
    }
}

pub fn parent_clip_property(engine: &dyn SnapshotReads, mask: &MaskData) -> Option<(String, LiveProperty)> {
    Some((mask_field_path(&mask.name, PARENT_CLIP_FIELD)?, parent_clip_row(engine, mask)))
}

pub fn mask_panel_properties(engine: &dyn SnapshotReads, mask: &MaskData) -> HashMap<String, LiveProperty> {
    let rows = PANEL_FIELDS.iter().filter_map(|field| {
        let path = mask_field_path(&mask.name, field)?;
        let shown = live_property_of(engine, &path);

        Some((path, shown))
    });

    rows.chain(parent_clip_property(engine, mask)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::mask::layer::MaskLayer;
    use melyth_action_values::mask::spline::MaskSpline;

    fn shown_mask() -> MaskData {
        let spline = MaskSpline { points: vec![MaskSplinePoint::default()], ..MaskSpline::default() };
        let layer = MaskLayer {
            splines: vec![spline],
            active_spline: Some(0),
            active_point: Some((0, 0)),
            ..MaskLayer::default()
        };

        MaskData {
            name: "Roto \"A\"".to_owned(),
            layers: vec![layer],
            active_layer_index: Some(0),
            ..MaskData::default()
        }
    }

    #[test]
    fn every_mask_row_edits_the_active_part_of_the_shown_mask() {
        let paths: Vec<_> = PANEL_FIELDS.iter().filter_map(|field| mask_field_path("Roto", field)).collect();

        assert_eq!(paths.len(), PANEL_FIELDS.len());
        assert_eq!(paths[0], r#"masks["Roto"].layers.active.blend"#);
        assert_eq!(paths[5], r#"masks["Roto"].layers.active.splines.active.offset_mode"#);
        assert_eq!(paths[13], r#"masks["Roto"].layers.active.splines.active_point.parent.sub_parent"#);
        assert_eq!(mask_field_path("Roto", "MovieClip.name"), None);
    }

    #[test]
    fn the_clip_editors_mask_panels_show_the_mask_and_its_layers() {
        let mut content = PropertiesContent::default();

        add_mask_panel_content(&shown_mask(), &mut content);

        assert_eq!(content.root_of("sidebar", "MaskLayer"), Some(r#"masks["Roto \"A\""].layers.active"#));
        assert_eq!(content.lists[MASK_LAYERS_LIST].rows, ["MaskLayer"]);
        assert_eq!(content.lists[MASK_LAYERS_LIST].active, Some(0));
    }

    #[test]
    fn the_spline_and_point_panels_follow_what_is_active() {
        let mut mask = shown_mask();

        assert!(mask_panel_reads(&mask).iter().all(|(_, shown)| *shown == ShownValue::Flag(true)));

        mask.layers[0].active_point = None;

        assert_eq!(mask_panel_reads(&mask)[1].1, ShownValue::Flag(true));
        assert_eq!(mask_panel_reads(&mask)[2].1, ShownValue::Flag(false));
    }
}
