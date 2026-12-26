use crate::glyph_atlas::GlyphAtlas;
use crate::hit_path::pressed_operation::OperationChoice;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_view::RegionView;
use crate::popup::hosted_key::HostedKey;
use crate::popup::hosted_region_spec::HostedRegionSpec;
use crate::popup::icon_grid_spec::IconGridCell;
use crate::popup::popup_geometry::PopupPlacement;
use crate::popup::popup_geometry::SpecRect;
use crate::popup::popup_painter::LaidOutPopup;
use crate::popup::popup_reply::PopupId;
use crate::popup::popup_spec::PopupContent;
use crate::popup::popup_spec::PopupSpec;
use crate::popup::popup_stack::PopupStack;
use crate::view_state::hosted_popover::HostedPopover;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_interface_draw::point_rect::PointRect;

pub const UNSIZED_SIDE_POINTS: f32 = 1.0;

pub const POPOVER_SAMPLE_COUNT: u32 = 2;

pub enum PickerRequest {
    Choices { owner: PopupId, control_id: String, options: Vec<ChoiceOption>, below: PointRect },
    Operations { owner: PopupId, control_id: String, choices: Vec<OperationChoice>, below: PointRect },
    RecordedMenu { owner: PopupId, control_id: String, menu: String, below: PointRect },
    Close { popup: PopupId },
    IconGrid { owner: PopupId, control_id: String, cells: Vec<IconGridCell>, chosen: Option<String>, below: PointRect },
}

pub fn icon_grid_cells(options: &[ChoiceOption], pictures: &[u64]) -> Vec<IconGridCell> {
    options
        .iter()
        .zip(pictures)
        .map(|(option, picture)| IconGridCell {
            identifier: option.identifier.clone(),
            label: option.label.clone(),
            picture: *picture,
            arrives: option.arrives.clone(),
        })
        .collect()
}

pub fn hosted_popover_spec(host: HostedKey, anchor: PointRect, confine: PointRect) -> PopupSpec {
    PopupSpec {
        anchor: spec_rect(anchor),
        confine: spec_rect(confine),
        placement: PopupPlacement::CentredBelowAnchor,
        opened_seconds: 0.0,
        closes_on_leave: false,
        anchor_shows_text: false,
        content: PopupContent::Hosted(HostedRegionSpec {
            host: Some(host),
            width_points: UNSIZED_SIDE_POINTS,
            height_points: UNSIZED_SIDE_POINTS,
        }),
    }
}

pub fn spec_rect(rect: PointRect) -> SpecRect {
    SpecRect { x: rect.x, y: rect.y, width: rect.width, height: rect.height }
}

pub fn hosted_size(popover: &HostedPopover, atlas: &mut GlyphAtlas) -> (f32, f32) {
    match popover {
        HostedPopover::Viewport(host) => host.region.preferred_size(atlas),
        HostedPopover::Animation(host) => host.region.preferred_size_points(),
        HostedPopover::Media(host) => host.region.preferred_size(atlas),
        HostedPopover::Browser(host) => host.region.preferred_size_points(),
        HostedPopover::Panel(host) => host.region.preferred_size(atlas),
    }
}

pub fn laid_out_hosted<'host>(
    popover: &'host mut HostedPopover,
    size: (f32, f32),
    atlas: &mut GlyphAtlas,
) -> &'host LaidOutRegion {
    let view = RegionView { width_points: size.0, height_points: size.1, scroll_y_points: 0.0 };

    match popover {
        HostedPopover::Viewport(host) => host.region.laid_out(&view, atlas),
        HostedPopover::Animation(host) => host.region.laid_out(&view, atlas),
        HostedPopover::Media(host) => host.region.laid_out(&view, atlas),
        HostedPopover::Browser(host) => host.region.laid_out(&view, atlas),
        HostedPopover::Panel(host) => host.region.laid_out(&view, atlas),
    }
}

pub fn supply_hosted(stack: &mut PopupStack, id: PopupId, popover: &mut HostedPopover, atlas: &mut GlyphAtlas) {
    let size = hosted_size(popover, atlas);
    let laid = laid_out_hosted(popover, size, atlas);

    stack.supply_hosted(id, LaidOutPopup { draw: laid.draw.clone(), hits: laid.hits.clone() }, size);
}
