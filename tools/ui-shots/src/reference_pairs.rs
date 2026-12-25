use melyth_foundation::interface_theme::interface_scale::{REFERENCE_DEFAULT_TEXT_POINTS, reference_scale_roots};

use crate::interface_shot::{
    BAR_HEIGHT, BLOCK_WIDTH, CHOICE_OPTIONS, HEADER_HEIGHT, InterfaceShot, OPENED_SURFACE, PANEL_TITLE, TIP_HEIGHT,
    TIP_PADDING_ACROSS, TOGGLE_CONTROLS, WIDGET_UNIT,
};
use crate::pair_reading::{PairVerdict, Reading};
use crate::reference_probe::ReferenceReadings;
use crate::viewport_chrome_shots::{HEADER_TOOLTIP, VIEWPORT_HEADER};
use crate::viewport_popover_shots::{OBJECT_TYPES_VISIBILITY, TRANSFORM_ORIENTATIONS, TRANSFORM_PIVOT_POINT};
use crate::window_bar_shots::{STATUS_BAR, WORKSPACE_SIDEBAR};

pub const NUMBERS_AGAINST_NUMBERS: &str = "With no picture of the reference, this pair is the reference's own numbers - read from its source and from a live probe of the installed application - against Melyth's measured numbers. It proves only what the numbers below say, and it is not picture against picture.";

const WIDGET_UNIT_SCALED_POINTS: f32 = 18.0;
const WIDGET_UNIT_BORDER_POINTS: f32 = 2.0;
const DEFAULT_POPOVER_WIDTH_UNITS: f32 = 10.0;
const STATUS_BAR_SHARE_OF_HEADER: f32 = 0.85;
const TIP_PADDING_HALVES: f32 = 2.0;
const ONE_TIP_LINE: f32 = 1.0;

const HEADER_HEIGHT_SOURCE: &str = "probe region.view3d.header.height, with blender/source/blender/makesdna/DNA_screen_types.h:601-602 (HEADERY = 20 + HEADER_PADDING_Y)";
const WIDGET_UNIT_SOURCE: &str = "probe ui_scale, with blender/source/blender/windowmanager/intern/wm_window.cc:779 (U.widget_unit = round(18 * scale_factor) + 2 * pixelsize)";
const POPOVER_WIDTH_SOURCE: &str = "probe panel ui_units_x and style.widget.points, with blender/source/blender/editors/interface/regions/interface_region_popover.cc:276-280 (ui_units_x * U.widget_unit * widget points / 11)";
const DEFAULT_POPOVER_SOURCE: &str = "blender/source/blender/editors/interface/interface_intern.hh:79 (UI_POPOVER_WIDTH_UNITS = 10), the width the reference gives a popover whose panel declares none";
const PANEL_TITLE_SOURCE: &str = "probe panel bl_label, the label the reference's panel draws as its first row";
const PIVOT_SURFACE_SOURCE: &str = "blender/scripts/startup/bl_ui/space_view3d.py:733-734 (layout.prop(tool_settings, \"transform_pivot_point\", text=\"\", icon_only=True)), with probe panel.VIEW3D_PT_pivot_point.present = 0";
const OBJECT_TYPE_SOURCE: &str = "probe property.object_type_viewport.count and property.object_type_selectable.count, the SpaceView3D properties the reference's panel draws one row each from (blender/scripts/startup/bl_ui/space_view3d.py:6570-6608)";
const ORIENTATION_OPTIONS_SOURCE: &str = "probe enum.transform_orientation.count, the TransformOrientationSlot type enum the reference expands in the popover (blender/scripts/startup/bl_ui/space_view3d.py:7922-7925)";
const PIVOT_OPTIONS_SOURCE: &str = "probe enum.transform_pivot_point.count, the ToolSettings transform_pivot_point enum the reference's header menu lists";
const TIP_PADDING_SOURCE: &str = "blender/source/blender/editors/interface/regions/interface_region_tooltip.cc:92-93 (TIP_PADDING_X 1.95, TIP_PADDING_Y 1.28) applied as halves at :1652, recorded as tip_padding_x and tip_padding_y in packages/interface-theme/src/interface_scale.rs";
const STATUS_BAR_SOURCE: &str = "blender/source/blender/editors/screen/screen_edit.cc:1291-1294 (the status bar is 0.85 of the header size), over probe region.view3d.header.height";

const NO_SIDEBAR_IN_THE_REFERENCE: &str = "The reference has no workspace sidebar: its workspaces are tabs across the top bar (blender/scripts/startup/bl_ui/space_topbar.py). This surface is Melyth's own, so there is no reference picture and no reference number to compare, and this pair is not evidence of a match either way.";

pub struct ReferenceSide {
    pub readings: Vec<Reading>,
    pub verdict: PairVerdict,
}

fn probed_number(probed: &ReferenceReadings, key: &str) -> Result<f32, String> {
    probed.number(key).ok_or_else(|| format!("the reference probe printed no {key}"))
}

fn probed_words(probed: &ReferenceReadings, key: &str) -> Result<String, String> {
    probed.words(key).map(str::to_owned).ok_or_else(|| format!("the reference probe printed no {key}"))
}

fn measured(shot: &InterfaceShot, key: &'static str) -> Result<f32, String> {
    shot.measures.get(key).copied().ok_or_else(|| format!("the {} shot measured no {key}", shot.name))
}

fn said(shot: &InterfaceShot, key: &'static str) -> Result<String, String> {
    shot.words.get(key).cloned().ok_or_else(|| format!("the {} shot said no {key}", shot.name))
}

fn reference_widget_unit_points(probed: &ReferenceReadings) -> Result<f32, String> {
    let ui_scale = probed_number(probed, "ui_scale")?;

    Ok((WIDGET_UNIT_SCALED_POINTS * ui_scale).round() + WIDGET_UNIT_BORDER_POINTS)
}

fn reference_popover_width_points(probed: &ReferenceReadings, panel_id: &str) -> Result<f32, String> {
    let widget_unit = reference_widget_unit_points(probed)?;
    let text_points = probed_number(probed, "style.widget.points")?;
    let declared = probed_number(probed, &format!("panel.{panel_id}.ui_units_x")).unwrap_or(0.0);
    let units = if declared > 0.0 { declared } else { DEFAULT_POPOVER_WIDTH_UNITS };

    Ok(units * widget_unit * text_points / REFERENCE_DEFAULT_TEXT_POINTS)
}

fn viewport_header_readings(shot: &InterfaceShot, probed: &ReferenceReadings) -> Result<Vec<Reading>, String> {
    Ok(vec![
        Reading::Points {
            key: HEADER_HEIGHT,
            reference: probed_number(probed, "region.view3d.header.height")?,
            melyth: measured(shot, HEADER_HEIGHT)?,
            source: HEADER_HEIGHT_SOURCE.to_owned(),
        },
        Reading::Points {
            key: WIDGET_UNIT,
            reference: reference_widget_unit_points(probed)?,
            melyth: measured(shot, WIDGET_UNIT)?,
            source: WIDGET_UNIT_SOURCE.to_owned(),
        },
    ])
}

fn orientations_readings(shot: &InterfaceShot, probed: &ReferenceReadings) -> Result<Vec<Reading>, String> {
    Ok(vec![
        Reading::Points {
            key: BLOCK_WIDTH,
            reference: reference_popover_width_points(probed, "VIEW3D_PT_transform_orientations")?,
            melyth: measured(shot, BLOCK_WIDTH)?,
            source: POPOVER_WIDTH_SOURCE.to_owned(),
        },
        Reading::Points {
            key: CHOICE_OPTIONS,
            reference: probed_number(probed, "enum.transform_orientation.count")?,
            melyth: measured(shot, CHOICE_OPTIONS)?,
            source: ORIENTATION_OPTIONS_SOURCE.to_owned(),
        },
        Reading::Words {
            key: PANEL_TITLE,
            reference: probed_words(probed, "panel.VIEW3D_PT_transform_orientations.label")?,
            melyth: said(shot, PANEL_TITLE)?,
            source: PANEL_TITLE_SOURCE.to_owned(),
        },
    ])
}

fn pivot_readings(shot: &InterfaceShot, probed: &ReferenceReadings) -> Result<Vec<Reading>, String> {
    let panel_present = probed_number(probed, "panel.VIEW3D_PT_pivot_point.present")?;
    let opens = if panel_present > 0.0 { "a popover panel" } else { "an enum menu, with no popover panel" };

    Ok(vec![
        Reading::Words {
            key: OPENED_SURFACE,
            reference: opens.to_owned(),
            melyth: said(shot, OPENED_SURFACE)?,
            source: PIVOT_SURFACE_SOURCE.to_owned(),
        },
        Reading::Points {
            key: CHOICE_OPTIONS,
            reference: probed_number(probed, "enum.transform_pivot_point.count")?,
            melyth: measured(shot, CHOICE_OPTIONS)?,
            source: PIVOT_OPTIONS_SOURCE.to_owned(),
        },
        Reading::Points {
            key: BLOCK_WIDTH,
            reference: reference_popover_width_points(probed, "VIEW3D_PT_pivot_point")?,
            melyth: measured(shot, BLOCK_WIDTH)?,
            source: DEFAULT_POPOVER_SOURCE.to_owned(),
        },
    ])
}

fn object_types_readings(shot: &InterfaceShot, probed: &ReferenceReadings) -> Result<Vec<Reading>, String> {
    let shown = probed_number(probed, "property.object_type_viewport.count")?;
    let selectable = probed_number(probed, "property.object_type_selectable.count")?;

    Ok(vec![
        Reading::Points {
            key: BLOCK_WIDTH,
            reference: reference_popover_width_points(probed, "VIEW3D_PT_object_type_visibility")?,
            melyth: measured(shot, BLOCK_WIDTH)?,
            source: POPOVER_WIDTH_SOURCE.to_owned(),
        },
        Reading::Points {
            key: TOGGLE_CONTROLS,
            reference: shown + selectable,
            melyth: measured(shot, TOGGLE_CONTROLS)?,
            source: OBJECT_TYPE_SOURCE.to_owned(),
        },
        Reading::Words {
            key: PANEL_TITLE,
            reference: probed_words(probed, "panel.VIEW3D_PT_object_type_visibility.label")?,
            melyth: said(shot, PANEL_TITLE)?,
            source: PANEL_TITLE_SOURCE.to_owned(),
        },
    ])
}

fn tooltip_readings(shot: &InterfaceShot) -> Result<Vec<Reading>, String> {
    let roots = reference_scale_roots();

    Ok(vec![
        Reading::Points {
            key: TIP_PADDING_ACROSS,
            reference: roots.tip_padding_x_factor() / TIP_PADDING_HALVES,
            melyth: measured(shot, TIP_PADDING_ACROSS)?,
            source: TIP_PADDING_SOURCE.to_owned(),
        },
        Reading::Points {
            key: TIP_HEIGHT,
            reference: ONE_TIP_LINE + roots.tip_padding_y_factor(),
            melyth: measured(shot, TIP_HEIGHT)?,
            source: TIP_PADDING_SOURCE.to_owned(),
        },
    ])
}

fn status_bar_readings(shot: &InterfaceShot, probed: &ReferenceReadings) -> Result<Vec<Reading>, String> {
    let header = probed_number(probed, "region.view3d.header.height")?;

    Ok(vec![Reading::Points {
        key: BAR_HEIGHT,
        reference: (STATUS_BAR_SHARE_OF_HEADER * header).floor(),
        melyth: measured(shot, BAR_HEIGHT)?,
        source: STATUS_BAR_SOURCE.to_owned(),
    }])
}

fn readings_of(shot: &InterfaceShot, probed: &ReferenceReadings) -> Result<Vec<Reading>, String> {
    match shot.name {
        VIEWPORT_HEADER => viewport_header_readings(shot, probed),
        TRANSFORM_ORIENTATIONS => orientations_readings(shot, probed),
        TRANSFORM_PIVOT_POINT => pivot_readings(shot, probed),
        OBJECT_TYPES_VISIBILITY => object_types_readings(shot, probed),
        HEADER_TOOLTIP => tooltip_readings(shot),
        STATUS_BAR => status_bar_readings(shot, probed),
        other => Err(format!("no reference reading is written for {other}")),
    }
}

pub fn reference_side(shot: &InterfaceShot, probed: Option<&ReferenceReadings>) -> ReferenceSide {
    if shot.name == WORKSPACE_SIDEBAR {
        return ReferenceSide {
            readings: Vec::new(),
            verdict: PairVerdict::NoReferenceEquivalent { why: NO_SIDEBAR_IN_THE_REFERENCE.to_owned() },
        };
    }

    let Some(probed) = probed else {
        return ReferenceSide {
            readings: Vec::new(),
            verdict: PairVerdict::Unproved {
                why: "the reference application could not be read, so this pair has no reference side".to_owned(),
            },
        };
    };

    match readings_of(shot, probed) {
        Ok(readings) => {
            let verdict = PairVerdict::of_readings(&readings);

            ReferenceSide { readings, verdict }
        }
        Err(why) => ReferenceSide { readings: Vec::new(), verdict: PairVerdict::Unproved { why } },
    }
}
