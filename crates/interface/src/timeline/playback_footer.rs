use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_foundation::interface_theme::space_colours::{SpaceKind, space_colours};
use melyth_interface_draw::draw_list::{DrawItem, DrawList, LineSegment, RoundBox, RoundedCorners};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::layout::bar_items::bar_items_of;
use crate::layout::default_theme::default_theme;
use crate::layout::header_strip::HeaderShown;
use crate::layout::kept_header::{header_shape_of, lay_out_kept_header};
use crate::timeline::header_rows::{
    FOOTER_REGION, PlaybackBar, SEQUENCER_SPACE, SEQUENCER_SPACE_TYPE, TIMELINE_SPACE, TIMELINE_SPACE_TYPE,
    playback_shape, show_frame_values,
};
use crate::timeline::playback_footer_controls::FooterControls;
use crate::timeline::playback_state::PlaybackState;
use crate::timeline::timeline_snapshot::TimelineSnapshot;

const EDGE_LINE_POINTS: f32 = 1.0;
const DRIVERS_MODE: &str = "DRIVERS";
const CURVES_MODE: &str = "FCURVES";
const DRIVER_PATH_LABEL: &str = "driver.path";
const DRIVER_VARIABLES_LABEL: &str = "driver.variables";
const DRIVER_EXPRESSION_LABEL: &str = "driver.expression";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaybackFrames {
    pub current_frame: f32,
    pub frame_start: i32,
    pub frame_end: i32,
    pub frames_per_second: f32,
    pub use_preview_range: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ShownDriver {
    pub owner_name: String,
    pub path: String,
    pub variable_count: usize,
    pub expression: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum FooterSpace {
    Sequencer,
    DopeSheet { mode: &'static str },
    Curves,
    Drivers { driver: Option<ShownDriver> },
    NonlinearAnimation,
}

impl FooterSpace {
    fn name(&self) -> &'static str {
        match self {
            FooterSpace::Sequencer => SEQUENCER_SPACE,
            FooterSpace::DopeSheet { .. } => TIMELINE_SPACE,
            FooterSpace::Curves | FooterSpace::Drivers { .. } => "graph_editor",
            FooterSpace::NonlinearAnimation => "nla_editor",
        }
    }

    fn space_type(&self) -> &'static str {
        match self {
            FooterSpace::Sequencer => SEQUENCER_SPACE_TYPE,
            FooterSpace::DopeSheet { .. } => TIMELINE_SPACE_TYPE,
            FooterSpace::Curves | FooterSpace::Drivers { .. } => "GRAPH_EDITOR",
            FooterSpace::NonlinearAnimation => "NLA_EDITOR",
        }
    }

    fn colours(&self) -> SpaceKind {
        match self {
            FooterSpace::Sequencer => SpaceKind::Sequencer,
            FooterSpace::DopeSheet { .. } => SpaceKind::DopeSheet,
            FooterSpace::Curves | FooterSpace::Drivers { .. } => SpaceKind::Graph,
            FooterSpace::NonlinearAnimation => SpaceKind::Nla,
        }
    }

    fn mode(&self) -> &'static str {
        match self {
            FooterSpace::Sequencer | FooterSpace::NonlinearAnimation => "",
            FooterSpace::DopeSheet { mode } => mode,
            FooterSpace::Curves => CURVES_MODE,
            FooterSpace::Drivers { .. } => DRIVERS_MODE,
        }
    }

    fn reads(&self) -> Vec<(&'static str, ShownValue)> {
        let mode = ShownValue::Choice(self.mode().to_owned());
        let mut reads = vec![
            ("SpaceDopeSheetEditor.mode", mode.clone()),
            ("SpaceGraphEditor.mode", mode.clone()),
            ("SpaceNLA.mode", mode.clone()),
            ("Space.mode", mode),
        ];

        let FooterSpace::Drivers { driver: Some(driver) } = self else { return reads };

        reads.extend([
            ("context.active_editable_fcurve", ShownValue::Flag(true)),
            ("FCurve.driver", ShownValue::Flag(true)),
            ("Driver.variables", ShownValue::Whole(driver.variable_count as i64)),
            (DRIVER_PATH_LABEL, ShownValue::Text(format!("Driver: {} ({})", driver.owner_name, driver.path))),
            (DRIVER_VARIABLES_LABEL, ShownValue::Text(format!("Variables: {}", driver.variable_count))),
        ]);

        if let Some(expression) = &driver.expression {
            reads.extend([
                ("Driver.type", ShownValue::Choice("SCRIPTED".to_owned())),
                ("Driver.expression", ShownValue::Text(expression.clone())),
                (DRIVER_EXPRESSION_LABEL, ShownValue::Text(format!("Expression: {expression}"))),
            ]);
        }

        reads
    }
}

pub struct FooterCanvas<'frame> {
    pub draw: &'frame mut DrawList,
    pub atlas: &'frame mut TextMeasure,
    pub theme: &'frame InterfaceTheme,
}

impl FooterCanvas<'_> {
    fn push_back(&mut self, footer: PointRect, space: SpaceKind) {
        let fill = space_colours(space).header;
        let y = footer.y + 0.5 * EDGE_LINE_POINTS;

        self.draw.push(DrawItem::RoundBox(RoundBox {
            rect: footer,
            radius_points: 0.0,
            corners: RoundedCorners::NONE,
            fill_top: fill,
            fill_bottom: fill,
            outline: Rgba::new(0.0, 0.0, 0.0, 0.0),
            emboss: None,
        }));
        self.draw.push(DrawItem::Line(LineSegment {
            from: RegionPoint { x: footer.x, y },
            to: RegionPoint { x: footer.max_x(), y },
            width_points: EDGE_LINE_POINTS,
            colour: default_theme().regular.outline,
        }));
    }
}

fn timeline_of(frames: PlaybackFrames, playback: &PlaybackState) -> TimelineSnapshot {
    TimelineSnapshot {
        current_frame: frames.current_frame,
        frame_start: frames.frame_start,
        frame_end: frames.frame_end,
        frames_per_second: frames.frames_per_second,
        use_preview_range: frames.use_preview_range,
        playing: playback.playing,
        auto_keying: playback.auto_keying,
        snap_playhead: playback.snap_playhead,
        shows_subframe: playback.shows_subframe,
        keyframe_type: playback.keyframe_type,
        keying_set: playback.keying_set.clone(),
        ..TimelineSnapshot::default()
    }
}

pub fn lay_out_footer(
    canvas: &mut FooterCanvas<'_>,
    footer: PointRect,
    space: &FooterSpace,
    (frames, playback): (PlaybackFrames, &PlaybackState),
    controls: &mut FooterControls,
) {
    controls.hits.targets.clear();

    if footer.width <= 0.0 || footer.height <= 0.0 {
        return;
    }

    let snapshot = timeline_of(frames, playback);
    let shape = header_shape_of(&(playback_shape(&snapshot, canvas.theme.widget_unit_points), space));

    if !controls.kept.holds_shape(shape) {
        let bar = PlaybackBar::of(&snapshot, true, space.space_type()).reading(space.reads());
        let rows = bar.rows(space.name(), FOOTER_REGION);

        controls.kept.hold(shape, bar_items_of(&rows, bar.shown(), canvas.theme, canvas.atlas));
    }

    show_frame_values(&mut controls.kept, &snapshot);

    let states = controls.states().clone();
    let hovered = controls.kept.show_states(&states);
    let shown = HeaderShown {
        scrolled_points: controls.strip.offset_points(),
        hovered: hovered.as_deref(),
        space: space.colours(),
    };

    canvas.push_back(footer, space.colours());

    let laid = lay_out_kept_header(footer, &mut controls.kept, shown, canvas.theme, canvas.atlas);

    controls.strip.adopt_laid(&laid);
    canvas.draw.items.extend(laid.draw.items);
    controls.hits.targets.extend(laid.targets);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::panel_row::PanelRow;

    fn labels_of(rows: &[PanelRow]) -> Vec<String> {
        rows.iter()
            .flat_map(|row| match row {
                PanelRow::Label { text, .. } => vec![text.clone()],
                other => labels_of(other.child_rows()),
            })
            .collect()
    }

    fn operations_of(rows: &[PanelRow]) -> Vec<String> {
        rows.iter()
            .flat_map(|row| match row {
                PanelRow::Operator { operation, .. } => vec![operation.control_id()],
                other => operations_of(other.child_rows()),
            })
            .collect()
    }

    fn rows_of(space: &FooterSpace) -> Vec<PanelRow> {
        PlaybackBar::of(&TimelineSnapshot::default(), true, space.space_type())
            .reading(space.reads())
            .rows(space.name(), FOOTER_REGION)
    }

    #[test]
    fn each_animation_editor_offers_the_playback_controls_in_its_footer() {
        for space in [
            FooterSpace::DopeSheet { mode: "DOPESHEET" },
            FooterSpace::Curves,
            FooterSpace::NonlinearAnimation,
            FooterSpace::Sequencer,
        ] {
            let operations = operations_of(&rows_of(&space));

            for wanted in ["popup.TIME_PT_playback", "popup.TIME_PT_keyframing_settings", "screen.animation_play"] {
                assert!(operations.iter().any(|shown| shown == wanted), "{space:?} lacks {wanted}: {operations:?}");
            }
        }
    }

    #[test]
    fn the_drivers_footer_names_the_driver_instead_of_the_playback_controls() {
        let driver = ShownDriver {
            owner_name: "Cube".to_owned(),
            path: "location".to_owned(),
            variable_count: 2,
            expression: Some("var + 1".to_owned()),
        };
        let rows = rows_of(&FooterSpace::Drivers { driver: Some(driver) });

        assert_eq!(labels_of(&rows), ["Driver: Cube (location)", "Variables: 2", "Expression: var + 1"]);
        assert!(operations_of(&rows).is_empty());
    }

    #[test]
    fn a_drivers_footer_without_a_driver_is_empty() {
        let rows = rows_of(&FooterSpace::Drivers { driver: None });

        assert!(labels_of(&rows).is_empty());
        assert!(operations_of(&rows).is_empty());
    }
}
