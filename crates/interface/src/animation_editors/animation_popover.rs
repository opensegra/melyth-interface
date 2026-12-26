use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::region_event::{RegionEvent, RegionReply};
use crate::interface_widgets::hit_lookup::find_target_with_widget;
use crate::interface_widgets::widget_behaviour::WidgetBehaviour;
use crate::layout::default_theme::default_theme;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_view::RegionView;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::PointRect;

use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::animation_editor_paths::{
    AREA_ONLY_ERRORS, AREA_ONLY_SELECTED, AREA_SEARCH, AREA_SHOW_HIDDEN, AREA_SHOW_MISSING_NLA,
    AREA_SHOWS_SCENE_STRIP_RANGE, PROPORTIONAL_ACTION, PROPORTIONAL_CURVES, SNAP_DRIVER_KEYS, SNAP_KEYS,
};
use crate::animation_editors::animation_popover_kind::AnimationPopover;
use crate::animation_editors::animation_snapshot::{AnimationEditorsSnapshot, HeaderFacts};
use crate::animation_editors::canvas_controls::{POPOVER_TOGGLE, TEXT_FIELD};
use crate::animation_editors::editor_colours::header_back;
use crate::animation_editors::editor_painter::EditorPainter;
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;

const MARGIN_POINTS: f32 = 8.0;
const SPACING_POINTS: f32 = 4.0;
const SHOWN_TEXT: &str = "1";
const SEARCH_TOOLTIP: &str = "Only include channels whose name holds this text";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PopoverRow {
    pub path: &'static str,
    pub label: &'static str,
    pub tooltip: &'static str,
    pub on: bool,
    pub enabled: bool,
}

impl AnimationPopover {
    pub fn rows(self, snapshot: &AnimationEditorsSnapshot) -> Vec<PopoverRow> {
        let header = &snapshot.header;

        match self {
            Self::DopeSheetFilters | Self::GraphFilters | Self::NonlinearFilters => filter_rows(self.editor(), header),
            Self::DopeSheetSnapping | Self::GraphSnapping | Self::NonlinearSnapping => vec![PopoverRow {
                path: SNAP_KEYS,
                label: "Snap Keys",
                tooltip: "Enable snapping when transforming keyframes",
                on: header.snaps,
                enabled: true,
            }],
            Self::DriverSnapping => vec![PopoverRow {
                path: SNAP_DRIVER_KEYS,
                label: "Absolute Time Snap",
                tooltip: "Enable snapping when transforming keys in the Driver Editor",
                on: header.snaps,
                enabled: true,
            }],
            Self::DopeSheetProportional => vec![PopoverRow {
                path: PROPORTIONAL_ACTION,
                label: "Proportional Editing",
                tooltip: "Proportional editing in action editor",
                on: header.proportional,
                enabled: true,
            }],
            Self::GraphProportional => vec![PopoverRow {
                path: PROPORTIONAL_CURVES,
                label: "Proportional Editing",
                tooltip: "Proportional editing in F-Curve editor",
                on: header.proportional,
                enabled: true,
            }],
            Self::DopeSheetOverlays => vec![PopoverRow {
                path: AREA_SHOWS_SCENE_STRIP_RANGE,
                label: "Show Scene Strip Range",
                tooltip: "Display the range of the scene strip that scene time synchronization follows",
                on: header.shows_scene_strip_range,
                enabled: true,
            }],
        }
    }
}

fn filter_rows(editor: AnimationEditorKind, header: &HeaderFacts) -> Vec<PopoverRow> {
    let last = if editor == AnimationEditorKind::NonlinearAnimation {
        PopoverRow {
            path: AREA_SHOW_MISSING_NLA,
            label: "Show Missing NLA",
            tooltip: "Include animation data-blocks with no NLA data (NLA editor only)",
            on: header.show_missing_nla,
            enabled: true,
        }
    } else {
        PopoverRow {
            path: AREA_ONLY_ERRORS,
            label: "Only Show Errors",
            tooltip: "Only include F-Curves and drivers that are disabled or have errors",
            on: header.only_errors,
            enabled: true,
        }
    };

    vec![
        PopoverRow {
            path: AREA_ONLY_SELECTED,
            label: "Only Show Selected",
            tooltip: "Only include channels relating to selected objects and data",
            on: header.only_selected,
            enabled: true,
        },
        PopoverRow {
            path: AREA_SHOW_HIDDEN,
            label: "Show Hidden",
            tooltip: "Include channels from objects/bone that are not visible",
            on: header.show_hidden,
            enabled: true,
        },
        last,
    ]
}

pub struct AnimationPopoverRegion {
    popover: AnimationPopover,
    snapshot: AnimationEditorsSnapshot,
    behaviour: WidgetBehaviour,
    theme: DrawnTheme,
    view: RegionView,
    laid_out: LaidOutRegion,
    fresh: bool,
    painted: bool,
    focusing_search: bool,
    opening_reply: Option<RegionReply>,
}

impl AnimationPopoverRegion {
    pub fn new(popover: AnimationPopover) -> Self {
        Self {
            popover,
            snapshot: AnimationEditorsSnapshot::default(),
            behaviour: WidgetBehaviour::new(),
            theme: default_theme(),
            view: RegionView::default(),
            laid_out: LaidOutRegion::default(),
            fresh: false,
            painted: false,
            focusing_search: false,
            opening_reply: None,
        }
    }

    pub fn popover(&self) -> AnimationPopover {
        self.popover
    }

    pub fn rows(&self) -> Vec<PopoverRow> {
        self.popover.rows(&self.snapshot)
    }

    pub fn adopt(&mut self, snapshot: AnimationEditorsSnapshot) {
        if snapshot.header == self.snapshot.header {
            return;
        }

        self.snapshot = snapshot;
        self.forget_layout();
    }

    pub fn focus_search(&mut self) {
        self.focusing_search = self.popover.searched();
    }

    pub fn preferred_size_points(&self) -> (f32, f32) {
        let fields = if self.popover.searched() { 1.0 } else { 0.0 };
        let rows = self.rows().len().max(1) as f32 + fields;
        let height = 2.0 * MARGIN_POINTS + rows * (self.theme.widget_unit_points + SPACING_POINTS) - SPACING_POINTS;
        let width =
            reference_scale_roots().popover_width_points(self.popover.width_units(), self.theme.text_size_points);

        (width, height)
    }

    pub fn needs_paint(&self) -> bool {
        !self.fresh || !self.painted
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
    }

    pub fn hovered_tooltip(&self) -> Option<&str> {
        let hovered = self.behaviour.states().hovered?;

        find_target_with_widget(&self.laid_out.hits, hovered)?.tooltip.as_deref()
    }

    pub fn laid_out(&mut self, view: &RegionView, atlas: &mut TextMeasure) -> &LaidOutRegion {
        if view.width_points != self.view.width_points || view.height_points != self.view.height_points {
            self.view = *view;
            self.forget_layout();
        }
        if self.fresh {
            return &self.laid_out;
        }

        let rows = self.rows();
        let search = self.popover.searched().then(|| self.snapshot.header.search.clone());
        let mut draw = std::mem::take(&mut self.laid_out.draw);
        let mut hits = std::mem::take(&mut self.laid_out.hits);

        draw.items.clear();
        draw.background = Some(header_back());
        hits.targets.clear();

        let mut painter = EditorPainter::new(&mut draw, &mut hits, atlas, &self.theme, self.behaviour.states());

        place_rows(&rows, search, &mut painter, self.view);

        self.laid_out = LaidOutRegion { draw, hits, content_height_points: self.view.height_points };
        self.fresh = true;

        if self.focusing_search {
            self.focusing_search = false;
            self.opening_reply = Some(self.behaviour.edit_named_field(AREA_SEARCH, &self.laid_out.hits));
        }

        &self.laid_out
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        if let RegionEvent::Resized { width_points, height_points, .. } = event {
            self.view.width_points = *width_points;
            self.view.height_points = *height_points;
            self.forget_layout();
        }

        let states_before = self.behaviour.states().clone();
        let mut reply = self.behaviour.respond(event, &self.laid_out.hits);

        if let Some(opening) = self.opening_reply.take() {
            reply.commands.splice(0..0, opening.commands);
            reply.redraw = true;
        }

        if &states_before != self.behaviour.states() || reply.redraw {
            self.forget_layout();
            reply.redraw = true;
        }

        reply
    }

    fn forget_layout(&mut self) {
        self.theme.follow_drawn();
        self.fresh = false;
        self.painted = false;
    }
}

fn place_rows(rows: &[PopoverRow], search: Option<String>, painter: &mut EditorPainter, view: RegionView) {
    let unit = painter.theme.widget_unit_points;
    let width = (view.width_points - 2.0 * MARGIN_POINTS).max(0.0);
    let mut y = MARGIN_POINTS;

    if let Some(search) = search {
        painter.show_value(AREA_SEARCH, ShownValue::Text(search));
        painter.place_table_control(
            TEXT_FIELD,
            &[("path", AREA_SEARCH), ("tooltip", SEARCH_TOOLTIP)],
            None,
            PointRect::new(MARGIN_POINTS, y, width, unit),
        );

        y += unit + SPACING_POINTS;
    }

    for row in rows {
        let enabled = if row.enabled { SHOWN_TEXT } else { "" };
        let texts = [("path", row.path), ("label", row.label), ("tooltip", row.tooltip), ("enabled", enabled)];

        painter.show_value(row.path, ShownValue::Flag(row.on));
        painter.place_table_control(POPOVER_TOGGLE, &texts, None, PointRect::new(MARGIN_POINTS, y, width, unit));

        y += unit + SPACING_POINTS;
    }
}
