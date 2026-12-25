use crate::image_editor::image_editor_region::ImageEditorRegion;
use crate::image_editor::image_view_actions::navigates;
use crate::image_editor::uv_editor_tools::{BoxPurpose, OneShotSelect};
use melyth_action_values::operator_connection::OperatorId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArmedImageBox {
    Zoom,
    CustomRegion,
}

impl ArmedImageBox {
    pub fn of_operator(operator: OperatorId) -> Option<Self> {
        match operator {
            OperatorId::IMAGE_VIEW_ZOOM_BORDER => Some(Self::Zoom),
            OperatorId::UV_CUSTOM_REGION_SET => Some(Self::CustomRegion),
            _ => None,
        }
    }
}

impl ImageEditorRegion {
    pub fn arm_box(&mut self, armed: ArmedImageBox) -> bool {
        match armed {
            ArmedImageBox::Zoom if navigates(&self.snapshot) => self.settings.boxing = Some(BoxPurpose::Zoom),
            ArmedImageBox::CustomRegion if self.snapshot.in_edit_mode => {
                self.settings.one_shot_select = OneShotSelect::CustomRegion;
            }
            _ => return false,
        }

        self.forget_layout();

        true
    }
}
