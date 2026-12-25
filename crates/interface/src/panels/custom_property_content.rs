use melyth_interface_draw::layout_tree::PropertyControl;

#[derive(Clone, Debug, PartialEq)]
pub enum CustomPropertyShape {
    Single(PropertyControl),
    Flags(Vec<String>),
    EditedText,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CustomPropertyContent {
    pub path: String,
    pub name: String,
    pub shape: CustomPropertyShape,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CustomPropertiesContent {
    pub member: &'static str,
    pub owner: String,
    pub properties: Vec<CustomPropertyContent>,
}
