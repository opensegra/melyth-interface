use crate::layout::region_frame::RegionType;
use crate::window_bars::status_bar_snapshot::{HintInput, StatusHint};

const LEFT_DRAG_ICON: &str = "MOUSE_LMB_DRAG";
const MIDDLE_DRAG_ICON: &str = "MOUSE_MMB_DRAG";
const RIGHT_CLICK_ICON: &str = "MOUSE_RMB";
const SHIFT_ICON: &str = "EVENT_SHIFT";
const CONTROL_ICON: &str = "EVENT_CTRL";

pub const RESIZE_HINT: &str = "Resize";
pub const OPTIONS_HINT: &str = "Options";
pub const PAN_HINT: &str = "Pan";
pub const SPLIT_DOCK_HINT: &str = "Split/Dock";
pub const DUPLICATE_HINT: &str = "Duplicate into Window";
pub const SWAP_HINT: &str = "Swap Areas";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScreenPlace {
    #[default]
    Nowhere,
    Border,
    AreaCorner,
    Region {
        area: i64,
        region: RegionType,
    },
}

impl ScreenPlace {
    pub fn status_hints(self) -> Option<Vec<StatusHint>> {
        match self {
            ScreenPlace::Nowhere => None,
            ScreenPlace::Border => {
                Some(vec![hint(&[LEFT_DRAG_ICON], RESIZE_HINT), hint(&[RIGHT_CLICK_ICON], OPTIONS_HINT)])
            }
            ScreenPlace::AreaCorner => Some(vec![
                hint(&[LEFT_DRAG_ICON], SPLIT_DOCK_HINT),
                hint(&[SHIFT_ICON, LEFT_DRAG_ICON], DUPLICATE_HINT),
                hint(&[CONTROL_ICON, LEFT_DRAG_ICON], SWAP_HINT),
            ]),
            ScreenPlace::Region { region: RegionType::Header, .. } => {
                Some(vec![hint(&[MIDDLE_DRAG_ICON], PAN_HINT), hint(&[RIGHT_CLICK_ICON], OPTIONS_HINT)])
            }
            ScreenPlace::Region { .. } => None,
        }
    }
}

fn hint(icons: &[&str], label: &str) -> StatusHint {
    StatusHint {
        inputs: icons.iter().map(|icon| HintInput::Icon((*icon).to_owned())).collect(),
        label: label.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(place: ScreenPlace) -> Vec<String> {
        place.status_hints().unwrap_or_default().into_iter().map(|hint| hint.label).collect()
    }

    #[test]
    fn each_place_names_the_hints_the_reference_status_bar_draws_there() {
        assert_eq!(labels(ScreenPlace::Border), [RESIZE_HINT, OPTIONS_HINT], "interface_template_status.cc:193");
        assert_eq!(labels(ScreenPlace::AreaCorner), [SPLIT_DOCK_HINT, DUPLICATE_HINT, SWAP_HINT], ":153");
        assert_eq!(
            labels(ScreenPlace::Region { area: 1, region: RegionType::Header }),
            [PAN_HINT, OPTIONS_HINT],
            ":218"
        );
        assert_eq!(ScreenPlace::Region { area: 1, region: RegionType::ToolHeader }.status_hints(), None);
        assert_eq!(ScreenPlace::Nowhere.status_hints(), None);
    }
}
