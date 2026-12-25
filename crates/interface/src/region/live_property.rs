use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

#[derive(Clone, Debug, PartialEq)]
pub struct LiveProperty {
    pub value: ShownValue,
    pub control: Option<PropertyControl>,
    pub settable: bool,
    pub arrives: Option<String>,
}
