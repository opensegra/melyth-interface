use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::operations::shelf_pick::ShelfPick;
use crate::popup::shelf_view::ShelfView;

pub const PREVIEW_SIZE_FIELD: &str = "AssetShelf.preview_size";
pub const SHOW_NAMES_FIELD: &str = "AssetShelf.show_names";
pub const SHELF_PREFERENCES: [&str; 2] = ["PreferencesView.asset_access", "PreferencesView.use_filter_brushes_by_tool"];
const SMALLEST_PREVIEW_POINTS: f64 = 24.0;
const LARGEST_PREVIEW_POINTS: f64 = 256.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShelfDisplayShown {
    pub view: Option<ShelfView>,
    pub preferences: HashMap<String, ShownValue>,
}

impl ShelfDisplayShown {
    pub fn reads(&self) -> Vec<(String, ShownValue)> {
        let own = self.view.iter().flat_map(|view| {
            [
                (PREVIEW_SIZE_FIELD.to_owned(), ShownValue::Real(f64::from(view.preview_points))),
                (SHOW_NAMES_FIELD.to_owned(), ShownValue::Flag(view.shows_names)),
                ("context.asset_shelf".to_owned(), ShownValue::Flag(true)),
            ]
        });

        own.chain(self.preferences.clone()).collect()
    }
}

pub fn shelf_display_control(path: &str) -> Option<PropertyControl> {
    match path {
        PREVIEW_SIZE_FIELD => Some(preview_size_control()),
        SHOW_NAMES_FIELD => Some(PropertyControl::Toggle),
        _ => None,
    }
}

fn preview_size_control() -> PropertyControl {
    PropertyControl::Number {
        minimum: SMALLEST_PREVIEW_POINTS,
        maximum: LARGEST_PREVIEW_POINTS,
        step: 1.0,
        precision: 0,
        unit: None,
        soft_range: None,
    }
}

pub fn shelf_display_pick(view: &ShelfView, path: &str, shown: &ShownValue) -> Option<ShelfPick> {
    let sized = |points: f64| ShelfPick::PreviewSize {
        points: points.clamp(SMALLEST_PREVIEW_POINTS, LARGEST_PREVIEW_POINTS).round() as f32,
    };

    match (path, shown) {
        (PREVIEW_SIZE_FIELD, ShownValue::Real(points)) => Some(sized(*points)),
        (PREVIEW_SIZE_FIELD, ShownValue::Whole(points)) => Some(sized(*points as f64)),
        (SHOW_NAMES_FIELD, ShownValue::Flag(shows)) if *shows != view.shows_names => Some(ShelfPick::Names),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_of_the_shelf_s_display_settings_becomes_a_pick() {
        let view = ShelfView::starting(48.0, true);
        let larger = shelf_display_pick(&view, PREVIEW_SIZE_FIELD, &ShownValue::Real(400.0));

        assert_eq!(larger, Some(ShelfPick::PreviewSize { points: 256.0 }));
        assert_eq!(shelf_display_pick(&view, SHOW_NAMES_FIELD, &ShownValue::Flag(true)), None);
        assert_eq!(shelf_display_pick(&view, SHOW_NAMES_FIELD, &ShownValue::Flag(false)), Some(ShelfPick::Names));
        assert_eq!(shelf_display_pick(&view, SHELF_PREFERENCES[1], &ShownValue::Flag(true)), None);
    }
}
