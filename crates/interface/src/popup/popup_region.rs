use crate::glyph_atlas::text_measure::TextMeasure;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::popup::asset_shelf_region::AssetShelfRegion;
use crate::popup::colour_picker_region::ColourPickerRegion;
use crate::popup::form_region::FormRegion;
use crate::popup::hosted_region::HostedRegion;
use crate::popup::icon_grid_region::IconGridRegion;
use crate::popup::menu_list_region::MenuListRegion;
use crate::popup::menu_list_spec::ROW_HEIGHT_POINTS;
use crate::popup::menu_search_region::MenuSearchRegion;
use crate::popup::pie_menu_region::PieMenuRegion;
use crate::popup::popup_event::PopupEvent;
use crate::popup::popup_geometry::{PopupPlacement, allowed_area, centre_of, menu_back_corners, place_popup};
use crate::popup::popup_painter::LaidOutPopup;
use crate::popup::popup_reply::{PickedValue, RegionPopupReply};
use crate::popup::popup_spec::PopupContent;
use crate::popup::text_bubble_region::TextBubbleRegion;
use crate::popup::tooltip_region::TooltipRegion;

pub const REPORT_LEAVE_DISTANCE_POINTS: f32 = 80.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DismissRules {
    pub modal: bool,
    pub outside_press_closes: bool,
    pub escape_closes: bool,
    pub any_input_closes: bool,
    pub leave_distance_points: Option<f32>,
}

impl DismissRules {
    const MODAL: Self = Self {
        modal: true,
        outside_press_closes: true,
        escape_closes: true,
        any_input_closes: false,
        leave_distance_points: None,
    };
    const PIE: Self = Self { outside_press_closes: false, ..Self::MODAL };
    const TOOLTIP: Self = Self {
        modal: false,
        outside_press_closes: false,
        escape_closes: false,
        any_input_closes: true,
        leave_distance_points: None,
    };
    const REPORT: Self = Self {
        modal: false,
        outside_press_closes: false,
        escape_closes: false,
        any_input_closes: true,
        leave_distance_points: Some(REPORT_LEAVE_DISTANCE_POINTS),
    };
}

pub enum PopupRegion {
    PieMenu(PieMenuRegion),
    MenuList(MenuListRegion),
    MenuSearch(MenuSearchRegion),
    IconGrid(IconGridRegion),
    Form(FormRegion),
    TextBubble(TextBubbleRegion),
    AssetShelf(AssetShelfRegion),
    ColourPicker(ColourPickerRegion),
    Hosted(HostedRegion),
    Tooltip(TooltipRegion),
}

pub struct OpenedRegion {
    pub region: PopupRegion,
    pub rect: PointRect,
    pub rules: DismissRules,
}

pub struct PopupPlace {
    pub placement: PopupPlacement,
    pub anchor: PointRect,
    pub anchor_shows_text: bool,
    pub confine: PointRect,
    pub opened_seconds: f64,
}

fn placed(place: &PopupPlace, size: (f32, f32), anchor_point: RegionPoint) -> PointRect {
    place_popup(place.placement, place.anchor, size.0, size.1, anchor_point, place.confine)
}

impl PopupRegion {
    pub fn open(content: PopupContent, place: &PopupPlace, atlas: &mut TextMeasure) -> OpenedRegion {
        let origin = RegionPoint::default();

        match content {
            PopupContent::PieMenu(mut spec) => {
                spec.opened_seconds = place.opened_seconds;

                let region = PieMenuRegion::new(spec, centre_of(place.anchor), place.confine, atlas);
                let rect = region.rect();

                OpenedRegion { region: Self::PieMenu(region), rect, rules: DismissRules::PIE }
            }
            PopupContent::MenuList(mut spec) => {
                spec.opened_seconds = place.opened_seconds;

                let tallest = allowed_area(place.confine).height.max(ROW_HEIGHT_POINTS);
                let opened_as_submenu = spec.opened_as_submenu;
                let mut region = MenuListRegion::new(spec.clone(), atlas, tallest);
                let mut rect = placed(place, region.size_points(), region.anchor_row_centre());

                if rect.height < region.size_points().1 {
                    region = MenuListRegion::new(spec, atlas, rect.height.max(ROW_HEIGHT_POINTS));
                    rect = placed(place, region.size_points(), region.anchor_row_centre());
                }

                region.round_panel_corners(menu_back_corners(place.placement, place.anchor, rect, opened_as_submenu));

                OpenedRegion { region: Self::MenuList(region), rect, rules: DismissRules::MODAL }
            }
            PopupContent::MenuSearch(spec) => {
                let region = MenuSearchRegion::new(spec);
                let rect = placed(place, region.size_points(), region.field_centre());

                OpenedRegion { region: Self::MenuSearch(region), rect, rules: DismissRules::MODAL }
            }
            PopupContent::IconGrid(spec) => {
                let region = IconGridRegion::new(spec);
                let rect = placed(place, region.size_points(), origin);

                OpenedRegion { region: Self::IconGrid(region), rect, rules: DismissRules::MODAL }
            }
            PopupContent::Form(spec) => {
                let region = FormRegion::new(spec, atlas);
                let rect = placed(place, region.size_points(), origin);

                OpenedRegion { region: Self::Form(region), rect, rules: DismissRules::MODAL }
            }
            PopupContent::Report(spec) => {
                let region = TextBubbleRegion::new(spec, atlas);
                let rect = placed(place, region.size_points(), origin);

                OpenedRegion { region: Self::TextBubble(region), rect, rules: DismissRules::REPORT }
            }
            PopupContent::AssetShelf(spec) => {
                let region = AssetShelfRegion::new(spec);
                let rect = placed(place, region.size_points(), origin);

                OpenedRegion { region: Self::AssetShelf(region), rect, rules: DismissRules::MODAL }
            }
            PopupContent::ColourPicker(spec) => {
                let region = ColourPickerRegion::new(spec);
                let rect = placed(place, region.size_points(), origin);

                OpenedRegion { region: Self::ColourPicker(region), rect, rules: DismissRules::MODAL }
            }
            PopupContent::Hosted(spec) => {
                let region = HostedRegion::new(spec);
                let rect = placed(place, region.size_points(), origin);

                OpenedRegion { region: Self::Hosted(region), rect, rules: DismissRules::MODAL }
            }
            PopupContent::Tooltip(spec) => {
                let region = TooltipRegion::new(&spec, place.confine, atlas);
                let rect = region.placed_at(&spec, place.anchor, place.confine);

                OpenedRegion { region: Self::Tooltip(region), rect, rules: DismissRules::TOOLTIP }
            }
        }
    }

    pub fn laid_out(&mut self, atlas: &mut TextMeasure) -> &LaidOutPopup {
        match self {
            Self::PieMenu(region) => region.laid_out(atlas),
            Self::MenuList(region) => region.laid_out(atlas),
            Self::MenuSearch(region) => region.laid_out(atlas),
            Self::IconGrid(region) => region.laid_out(atlas),
            Self::Form(region) => region.laid_out(atlas),
            Self::TextBubble(region) => region.laid_out(atlas),
            Self::AssetShelf(region) => region.laid_out(atlas),
            Self::ColourPicker(region) => region.laid_out(atlas),
            Self::Hosted(region) => region.laid_out(),
            Self::Tooltip(region) => region.laid_out(atlas),
        }
    }

    pub fn respond(&mut self, event: &PopupEvent, now_seconds: f64) -> RegionPopupReply {
        match self {
            Self::PieMenu(region) => region.respond(event, now_seconds),
            Self::MenuList(region) => region.respond(event, now_seconds),
            Self::MenuSearch(region) => region.respond(event),
            Self::IconGrid(region) => region.respond(event),
            Self::Form(region) => region.respond(event),
            Self::TextBubble(_) => RegionPopupReply::default(),
            Self::AssetShelf(region) => region.respond(event),
            Self::ColourPicker(region) => region.respond(event),
            Self::Hosted(region) => region.respond(event),
            Self::Tooltip(_) => RegionPopupReply::default(),
        }
    }

    pub fn is_editing_text(&self) -> bool {
        matches!(self, Self::Form(region) if region.is_editing_text())
    }

    pub fn take_pending_text(&mut self) -> RegionPopupReply {
        match self {
            Self::Form(region) if region.is_editing_text() => region.take_pending_text(),
            _ => RegionPopupReply::default(),
        }
    }

    pub fn is_animating(&self) -> bool {
        match self {
            Self::PieMenu(region) => region.is_unfolding(),
            Self::MenuList(region) => region.is_timing(),
            _ => false,
        }
    }

    pub fn keeps_open_at(&self, now_seconds: f64) -> bool {
        matches!(self, Self::MenuList(region) if region.keeps_open_at(now_seconds))
    }

    pub fn adopt_pick(&mut self, control_id: &str, picked: &PickedValue) -> bool {
        match self {
            Self::Form(region) => region.adopt_pick(control_id, picked),
            Self::AssetShelf(region) => region.adopt_pick(picked),
            Self::Hosted(region) => region.adopt_pick(control_id, picked),
            _ => false,
        }
    }
}
