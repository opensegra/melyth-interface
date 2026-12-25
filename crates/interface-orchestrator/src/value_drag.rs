use melyth_action_values::document::property_scope::PropertyScope;
use melyth_action_values::io::export::property::{PropertyPath, PropertyValue};
use melyth_actions::data::DataAction;
use melyth_actions::operator_ids::Action;

const DEFAULT_SCALE: f64 = 0.01;
const PRECISION_FACTOR: f64 = 0.05;
const SELECTED_OBJECTS: &str = "selected_editable_objects";
const SCALE_WORD: &str = "input_scale_";

#[derive(Debug, PartialEq)]
pub struct DraggedSetting {
    pub attribute: &'static str,
    pub label: &'static str,
    pub decimals: usize,
    pub unit: &'static str,
}

const fn setting(attribute: &'static str, label: &'static str, decimals: usize) -> DraggedSetting {
    DraggedSetting { attribute, label, decimals, unit: "" }
}

static DRAGGED_SETTINGS: [DraggedSetting; 13] = [
    DraggedSetting { attribute: "data.lens", label: "Camera Focal Length", decimals: 1, unit: "mm" },
    setting("data.ortho_scale", "Camera Lens Scale", 3),
    setting("data.dof.focus_distance", "Focus Distance", 3),
    setting("data.extrude", "Extrude", 3),
    setting("data.offset", "Offset", 3),
    setting("empty_display_size", "Empty Display Size", 3),
    setting("data.energy", "Light Power", 3),
    setting("data.size", "Light Size", 3),
    setting("data.size_y", "Light Size Y", 3),
    setting("data.shadow_soft_size", "Light Radius", 3),
    setting("data.angle", "Light Angle", 3),
    setting("data.spot_size", "Beam Angle", 2),
    setting("data.spot_blend", "Spot Blend", 2),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragRequest {
    pub setting: &'static DraggedSetting,
    pub change_per_pixel: f64,
}

impl DragRequest {
    pub fn of_row(row: &str) -> Option<DragRequest> {
        let (attribute, options) = row.split_once(SELECTED_OBJECTS)?;
        let attribute = attribute.strip_suffix('.')?;
        let setting = DRAGGED_SETTINGS.iter().find(|setting| setting.attribute == attribute)?;
        let change_per_pixel = match options.strip_prefix('.') {
            Some(scale) => scale.strip_prefix(SCALE_WORD)?.parse().ok()?,
            None => DEFAULT_SCALE,
        };

        Some(DragRequest { setting, change_per_pixel })
    }

    pub fn nothing_to_drag(&self) -> String {
        format!("Nothing to operate on: {SELECTED_OBJECTS}[ ].{}", self.setting.attribute)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct PointerTravel {
    start_pixels: f64,
    previous_pixels: f64,
    slowed_pixels: f64,
}

impl PointerTravel {
    fn starting_at(x_pixels: f64) -> Self {
        Self { start_pixels: x_pixels, previous_pixels: x_pixels, slowed_pixels: 0.0 }
    }

    fn moved_to(&mut self, x_pixels: f64, precise: bool) -> f64 {
        if precise {
            self.slowed_pixels += x_pixels - self.previous_pixels;
        }

        self.previous_pixels = x_pixels;

        x_pixels - self.start_pixels - self.slowed_pixels * (1.0 - PRECISION_FACTOR)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ValueDrag {
    request: DragRequest,
    path: PropertyPath,
    start: f64,
    shown: f64,
    reaches_others: bool,
    gesture: u64,
    travel: Option<PointerTravel>,
}

impl ValueDrag {
    pub fn started(
        request: DragRequest,
        (path, start): (PropertyPath, f64),
        reaches_others: bool,
        gesture: u64,
        pointer_x_pixels: Option<f64>,
    ) -> Self {
        let travel = pointer_x_pixels.map(PointerTravel::starting_at);

        Self { request, path, start, shown: start, reaches_others, gesture, travel }
    }

    pub fn path(&self) -> &PropertyPath {
        &self.path
    }

    pub fn gesture(&self) -> u64 {
        self.gesture
    }

    pub fn moved_to(&mut self, x_pixels: f64, precise: bool) -> Action {
        let travel = self.travel.get_or_insert_with(|| PointerTravel::starting_at(x_pixels));
        let dragged = self.start + travel.moved_to(x_pixels, precise) * self.request.change_per_pixel;

        Action::Data(DataAction::SetProperty {
            path: self.path.clone(),
            value: PropertyValue::Float(dragged),
            scope: PropertyScope::SelectedOffset,
            gesture: Some(self.gesture),
        })
    }

    pub fn note_shown(&mut self, shown: f64) {
        self.shown = shown;
    }

    pub fn status_text(&self) -> String {
        let DraggedSetting { label, unit, .. } = self.request.setting;
        let decimals = self.request.setting.decimals;

        if self.reaches_others {
            return format!("{label}: {:.decimals$}{unit} (delta)", self.shown - self.start);
        }

        format!("{label}: {:.decimals$}{unit}", self.shown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn started_drag(row: &str, start: f64, reaches_others: bool) -> ValueDrag {
        let request = DragRequest::of_row(row).unwrap_or_else(|| panic!("{row}"));
        let path = PropertyPath::parse("objects[\"Camera\"].data.lens").unwrap_or_else(|error| panic!("{error}"));

        ValueDrag::started(request, (path, start), reaches_others, 7, Some(100.0))
    }

    fn dragged_number(action: Action) -> f64 {
        match action {
            Action::Data(DataAction::SetProperty {
                value: PropertyValue::Float(number),
                scope: PropertyScope::SelectedOffset,
                gesture: Some(7),
                ..
            }) => number,
            other => panic!("{other:?}"),
        }
    }

    fn close(left: f64, right: f64) -> bool {
        (left - right).abs() < 1e-9
    }

    #[test]
    fn a_row_names_its_setting_and_its_scale() {
        let scale_of = |row: &str| DragRequest::of_row(row).map(|request| request.change_per_pixel);

        assert_eq!(scale_of("data.lens.selected_editable_objects.input_scale_0.1"), Some(0.1));
        assert_eq!(scale_of("data.spot_blend.selected_editable_objects.input_scale_-0.01"), Some(-0.01));
        assert_eq!(scale_of("data.size_y.selected_editable_objects"), Some(0.01));
        assert_eq!(scale_of("data.unknown.selected_editable_objects"), None);
        assert_eq!(scale_of("data.lens.selected_editable_objects.input_scale_wide"), None);
    }

    #[test]
    fn the_pointer_moves_the_setting_from_its_start_by_the_scale() {
        let mut drag = started_drag("data.lens.selected_editable_objects.input_scale_0.1", 50.0, false);

        assert!(close(dragged_number(drag.moved_to(200.0, false)), 60.0));
        assert!(close(dragged_number(drag.moved_to(50.0, false)), 45.0));
        assert!(close(dragged_number(drag.moved_to(100.0, false)), 50.0));
    }

    #[test]
    fn shift_slows_the_drag_without_a_jump_when_it_is_released() {
        let mut drag = started_drag("data.lens.selected_editable_objects.input_scale_0.1", 50.0, false);

        assert!(close(dragged_number(drag.moved_to(200.0, false)), 60.0));
        assert!(close(dragged_number(drag.moved_to(300.0, true)), 60.5));
        assert!(close(dragged_number(drag.moved_to(300.0, false)), 60.5));
        assert!(close(dragged_number(drag.moved_to(310.0, false)), 61.5));
    }

    #[test]
    fn one_object_shows_its_setting_and_several_show_the_change() {
        let mut alone = started_drag("data.lens.selected_editable_objects.input_scale_0.1", 50.0, false);
        let mut together = started_drag("data.lens.selected_editable_objects.input_scale_0.1", 50.0, true);

        alone.note_shown(62.5);
        together.note_shown(62.5);

        assert_eq!(alone.status_text(), "Camera Focal Length: 62.5mm");
        assert_eq!(together.status_text(), "Camera Focal Length: 12.5mm (delta)");
    }
}
