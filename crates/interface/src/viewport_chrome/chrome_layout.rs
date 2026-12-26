use crate::glyph_atlas::text_measure::TextMeasure;
use crate::layout::header_side::HeaderSide;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_frame::RegionType;
use crate::layout::region_view::RegionView;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;

use melyth_interface_draw::point_rect::PointRect;

use crate::hit_path::hit_list::WidgetKind;

use crate::layout::header_strip::HeaderStrip;
use crate::tree::section_cuts::{DrawnSection, SectionCuts};
use crate::viewport_chrome::camera_frame_layout::lay_out_camera_frame;
use crate::viewport_chrome::chrome_canvas::{ButtonSpec, ChromeCanvas};
use crate::viewport_chrome::chrome_command::{ChromeCommand, ChromeDragKind};
use crate::viewport_chrome::chrome_panels::{
    ChromePanels, SIDEBAR_OPENER_POINTS, lay_out_last_operation, lay_out_sidebar,
};
use crate::viewport_chrome::chrome_press::ChromeWidgetStates;
use crate::viewport_chrome::header_layout::{
    ChromeHeaderCuts, ChromeHeaderShown, HEADER_HEIGHT_POINTS, lay_out_header,
};
use crate::viewport_chrome::kept_tool_column::ToolColumnShown;
use crate::viewport_chrome::l16_tool_layout::lay_out_l16_tools;
use crate::viewport_chrome::navigation_axes_layout::{axes_ball_rect, lay_out_axes_ball, lay_out_simple_axes};
use crate::viewport_chrome::suggestion_strip::lay_out_suggestion_strip;
use crate::viewport_chrome::tool_column_layout::{RememberedMember, ToolColumn, ToolColumnBand};
use crate::viewport_chrome::tool_settings_strip::{ToolSettingsBand, lay_out_tool_settings};
use crate::viewport_chrome::view_guides_layout::{
    QUAD_HANDLE_CONTROL_ID, lay_out_cursor, lay_out_first_person, lay_out_helpline, lay_out_ndof_guide,
    lay_out_proportional_circle, lay_out_quad_separators, quad_handle_rect,
};
use crate::viewport_chrome::view_labels_layout::{lay_out_auto_keying_warning, lay_out_view_labels};
use crate::viewport_chrome::view_overlay_layout::{lay_out_navigation, lay_out_view_info};
use crate::viewport_chrome::view_paths_layout::lay_out_view_paths;
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use crate::viewport_chrome::viewport_guides_snapshot::QuadFacts;

const QUAD_HANDLE_TOOLTIP: &str = "Resize Quad View areas: drag, Ctrl to snap";
const SURFACE_REGIONS: [RegionType; 3] = [RegionType::ToolHeader, RegionType::Ui, RegionType::Hud];

#[derive(Clone)]
pub struct ChromeLayout {
    pub laid_out: LaidOutRegion,
    pub axes_rect: Option<PointRect>,
    pub quad_area: Option<PointRect>,
    pub tool_band: PointRect,
    pub owned_bands: Vec<PointRect>,
    pub tool_settings_band: PointRect,
    pub sections: Vec<DrawnSection>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChromeStrips {
    pub header: HeaderStrip,
    pub tool: HeaderStrip,
    pub tool_settings: HeaderStrip,
}

pub struct ChromeLayoutInputs<'inputs> {
    pub snapshot: &'inputs ViewportChromeSnapshot,
    pub snapshot_generation: u64,
    pub states: ChromeWidgetStates,
    pub remembered: &'inputs [RememberedMember<'inputs>],
    pub theme: &'inputs InterfaceTheme,
    pub view: &'inputs RegionView,
}

pub fn lay_out_chrome(
    inputs: &ChromeLayoutInputs<'_>,
    panels: &mut ChromePanels,
    strips: &mut ChromeStrips,
    atlas: &mut TextMeasure,
) -> ChromeLayout {
    let mut canvas = ChromeCanvas::new(inputs.states, inputs.theme, atlas);
    let width = inputs.view.width_points;
    let height = inputs.view.height_points;
    let snapshot = inputs.snapshot;
    let mut cuts = SectionCuts::default();

    let side = panels.regions.header_side;
    let (bar, _) = side.split(PointRect::new(0.0, 0.0, width.max(0.0), height.max(0.0)), HEADER_HEIGHT_POINTS);
    let tool_top = if side == HeaderSide::Top { bar.max_y() } else { 0.0 };
    let bottom = if side == HeaderSide::Bottom { bar.y } else { height };
    let header_shown = ChromeHeaderShown { snapshot, snapshot_generation: inputs.snapshot_generation, bar };

    let header_cuts = lay_out_header(&mut canvas, &mut panels.header, &header_shown, &mut strips.header);

    cut_header(&mut cuts, &canvas, header_cuts);

    let field_states = panels.tool_fields.states().clone();
    let (top, field_targets) = if panels.regions.tool_header {
        let band = ToolSettingsBand {
            snapshot,
            snapshot_generation: inputs.snapshot_generation,
            top: tool_top,
            width_points: width,
            field_states,
        };
        let strip = lay_out_tool_settings(&mut canvas, &mut panels.tool_settings, &band, &mut strips.tool_settings);

        (strip.bottom, strip.field_targets)
    } else {
        (tool_top, Vec::new())
    };

    cut_at(&mut cuts, &canvas, RegionType::ToolHeader);
    panels.tool_fields.adopt_targets(field_targets);

    let guides = &snapshot.panels.guides;
    let scene_area = PointRect::new(0.0, top, width, (bottom - top).max(0.0));

    if let Some(camera_frame) = &guides.camera_frame {
        lay_out_camera_frame(&mut canvas, camera_frame, PointRect::new(0.0, top, width, (height - top).max(0.0)));
    }

    if let Some(cursor) = &guides.cursor {
        lay_out_cursor(&mut canvas, cursor);
    }

    let quad_area = guides.quad.map(|quad| {
        lay_out_quad_separators(&mut canvas, &quad, scene_area);
        scene_area
    });

    lay_out_view_paths(&mut canvas, &snapshot.panels);
    lay_out_view_labels(&mut canvas, &snapshot.panels, PointRect::new(0.0, top, width, height - top));

    cut_at(&mut cuts, &canvas, RegionType::Window);

    let tools = match panels.regions.toolbar_width_points {
        Some(width_points) => {
            let shown = ToolColumnShown {
                snapshot,
                snapshot_generation: inputs.snapshot_generation,
                remembered: inputs.remembered,
                band: ToolColumnBand { top: top + 4.0, bottom: height, width_points },
            };

            panels.tool_column.laid_out(&mut canvas, &shown, &mut strips.tool)
        }
        None => ToolColumn { right_x: 0.0, band: PointRect::default() },
    };
    let tools_right = tools.right_x;

    cut_at(&mut cuts, &canvas, RegionType::Tools);

    lay_out_view_info(&mut canvas, snapshot, tools_right, top);

    cut_at(&mut cuts, &canvas, RegionType::Window);

    let scene_right = lay_out_sidebar(&mut canvas, panels, snapshot, PointRect::new(0.0, top, width, height - top));

    cut_at(&mut cuts, &canvas, RegionType::Ui);

    let axes_top = if panels.sidebar_shown() { top } else { top + SIDEBAR_OPENER_POINTS };
    let axes_rect = axes_ball_rect(&snapshot.panels, scene_right, axes_top);
    let mut owned_bands = vec![PointRect::new(0.0, 0.0, width, top), tools.band];

    if scene_right < width {
        owned_bands.push(PointRect::new(scene_right, top, width - scene_right, height - top));
    }

    if let Some(rect) = axes_rect {
        lay_out_axes_ball(&mut canvas, &snapshot.panels, rect);
    }

    lay_out_simple_axes(&mut canvas, &snapshot.panels, height, tools_right);
    lay_out_navigation(&mut canvas, snapshot, scene_right, axes_top, height);
    lay_out_auto_keying_warning(&mut canvas, &snapshot.panels, scene_right, top);
    cut_at(&mut cuts, &canvas, RegionType::Window);
    lay_out_last_operation(&mut canvas, panels, snapshot, PointRect::new(0.0, top, scene_right, height - top));

    let l16_area = PointRect::new(0.0, top, scene_right, height - top);

    lay_out_l16_tools(&mut canvas, &snapshot.panels, l16_area);
    panels.l16_strip.laid_out(&mut canvas, &snapshot.panels, l16_area);
    cut_at(&mut cuts, &canvas, RegionType::Hud);

    let suggestion_band = lay_out_suggestion_strip(
        &mut canvas,
        &mut panels.suggestions,
        &snapshot.next_steps,
        PointRect::new(0.0, top, scene_right, height - top),
    );

    if let Some(band) = suggestion_band {
        owned_bands.push(band);
    }

    if let (Some(quad), Some(area)) = (guides.quad, quad_area) {
        push_quad_handle(&mut canvas, &quad, area);
    }
    if let Some(first_person) = &guides.first_person {
        lay_out_first_person(&mut canvas, first_person, guides.pixels_per_point);
    }
    if let Some(ndof) = &guides.ndof {
        lay_out_ndof_guide(&mut canvas, ndof, guides.pixels_per_point);
    }
    if let Some((centre, radius_points)) = guides.proportional_circle {
        lay_out_proportional_circle(&mut canvas, centre, radius_points);
    }
    if let Some(helpline) = &guides.helpline {
        lay_out_helpline(&mut canvas, helpline);
    }

    cut_at(&mut cuts, &canvas, RegionType::Window);

    let mut hits = canvas.hits;

    for (region, surface) in SURFACE_REGIONS.into_iter().zip(panels.surfaces_mut()) {
        let start = hits.targets.len();

        hits.targets.extend(surface.hits().targets.iter().cloned());
        cuts.attach_hits(region, start..hits.targets.len());
    }

    ChromeLayout {
        laid_out: LaidOutRegion { draw: canvas.draw, hits, content_height_points: height },
        axes_rect,
        quad_area,
        tool_band: tools.band,
        owned_bands,
        tool_settings_band: PointRect::new(0.0, tool_top, width, top - tool_top),
        sections: cuts.into_sections(),
    }
}

fn cut_at(cuts: &mut SectionCuts, canvas: &ChromeCanvas<'_>, region: RegionType) {
    cuts.cut(region, canvas.draw.items.len(), canvas.hits.targets.len());
}

fn cut_header(cuts: &mut SectionCuts, canvas: &ChromeCanvas<'_>, header: ChromeHeaderCuts) {
    let (opening_draws, opening_targets) = header.opening_end;

    cuts.cut_apart(RegionType::Header, opening_draws, opening_targets);

    if let Some((fixed_draws, fixed_targets)) = header.fixed_end {
        cuts.cut_apart(RegionType::Header, fixed_draws, fixed_targets);
    }

    cuts.cut_apart(RegionType::Header, canvas.draw.items.len(), canvas.hits.targets.len());
}

fn push_quad_handle(canvas: &mut ChromeCanvas<'_>, quad: &QuadFacts, area: PointRect) {
    canvas.push_bare_target(ButtonSpec {
        rect: quad_handle_rect(quad, area),
        control_id: QUAD_HANDLE_CONTROL_ID.to_owned(),
        kind: WidgetKind::Button,
        tooltip: Some(QUAD_HANDLE_TOOLTIP.to_owned()),
        operation: ChromeCommand::Drag { gesture: ChromeDragKind::QuadCentre }.into(),
    });
}
