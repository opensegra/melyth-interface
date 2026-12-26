use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::image_editor::image_menu_item::ImageMenuItem;
use crate::media_editors::media_area_settings::MediaAreaFlag;
use crate::text_editors::view_flag::ViewFlag;
use melyth_action_values::rigging::animation_area::animation_area_settings::GraphPivot;
use melyth_action_values::rigging::animation_area::animation_view_toggles::AnimationViewToggle;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

#[derive(Clone, Debug, PartialEq)]
pub enum MenuSettingTarget {
    AnimationView(AnimationViewToggle),
    GraphCursor { shown: bool },
    AnimationPivot { editor: AnimationEditorKind, pivot: GraphPivot },
    Preference { path: String, shown: ShownValue },
    MediaArea { flag: MediaAreaFlag, shown: bool },
    Document { path: String, shown: ShownValue },
    TextView(ViewFlag),
    TextRegisters { registers: bool },
    Image(ImageMenuItem),
    InternalAttributes { shown: bool },
    StatusBar,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MenuSetting {
    pub key: String,
    pub area: i64,
    pub target: MenuSettingTarget,
}
