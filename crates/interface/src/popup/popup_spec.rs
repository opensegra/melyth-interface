use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::popup::asset_shelf_spec::AssetShelfSpec;
use crate::popup::colour_picker_spec::ColourPickerSpec;
use crate::popup::form_rows::FormSpec;
use crate::popup::hosted_region_spec::HostedRegionSpec;
use crate::popup::icon_grid_spec::IconGridSpec;
use crate::popup::menu_list_spec::MenuListSpec;
use crate::popup::menu_search_spec::MenuSearchSpec;
use crate::popup::pie_menu_spec::PieMenuSpec;
use crate::popup::popup_error::PopupError;
use crate::popup::popup_geometry::{PopupPlacement, SpecRect};
use crate::popup::text_bubble_region::TextBubbleSpec;
use crate::popup::tooltip_spec::TooltipSpec;
use melyth_io_core::embedded_data::decoded_document;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PopupContent {
    PieMenu(PieMenuSpec),
    MenuList(MenuListSpec),
    MenuSearch(MenuSearchSpec),
    IconGrid(IconGridSpec),
    Form(FormSpec),
    Report(TextBubbleSpec),
    AssetShelf(AssetShelfSpec),
    ColourPicker(ColourPickerSpec),
    Hosted(HostedRegionSpec),
    Tooltip(TooltipSpec),
}

impl PopupContent {
    pub fn kind_name(&self) -> &'static str {
        match self {
            Self::PieMenu(_) => "pie_menu",
            Self::MenuList(_) => "menu_list",
            Self::MenuSearch(_) => "menu_search",
            Self::IconGrid(_) => "icon_grid",
            Self::Form(_) => "form",
            Self::Report(_) => "report",
            Self::AssetShelf(_) => "asset_shelf",
            Self::ColourPicker(_) => "colour_picker",
            Self::Hosted(_) => "hosted",
            Self::Tooltip(_) => "tooltip",
        }
    }

    fn has_something_to_show(&self) -> bool {
        match self {
            Self::PieMenu(spec) => !spec.items.is_empty(),
            Self::MenuList(spec) => !spec.rows.is_empty(),
            Self::MenuSearch(spec) => !spec.rows.is_empty(),
            Self::IconGrid(spec) => !spec.cells.is_empty() && spec.icon_scale > 0.0,
            Self::Form(spec) => !spec.rows.is_empty(),
            Self::Report(spec) => spec.lines.iter().any(|line| !line.trim().is_empty()),
            Self::AssetShelf(spec) => spec.width_points > 0.0 && spec.height_points > 0.0,
            Self::ColourPicker(_) => true,
            Self::Hosted(spec) => spec.width_points > 0.0 && spec.height_points > 0.0,
            Self::Tooltip(spec) => spec.has_something_to_say(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct PopupSpec {
    pub anchor: SpecRect,
    pub confine: SpecRect,
    #[serde(default)]
    pub placement: PopupPlacement,
    #[serde(default)]
    pub opened_seconds: f64,
    #[serde(default)]
    pub closes_on_leave: bool,
    #[serde(default)]
    pub anchor_shows_text: bool,
    pub content: PopupContent,
}

impl PopupSpec {
    pub fn from_json(text: &str) -> Result<Self, PopupError> {
        let spec: Self = decoded_document(text)?;

        spec.validated()
    }

    pub fn validated(self) -> Result<Self, PopupError> {
        let anchor_finite = [self.anchor.x, self.anchor.y, self.anchor.width, self.anchor.height]
            .iter()
            .all(|number| number.is_finite());
        if !self.confine.is_valid_area() || !anchor_finite || self.anchor.width < 0.0 || self.anchor.height < 0.0 {
            return Err(PopupError::InvalidArea);
        }
        if !self.content.has_something_to_show() {
            return Err(PopupError::NothingToShow);
        }

        Ok(self)
    }
}
