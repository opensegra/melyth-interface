use crate::data_browsers::file_browser_popover_kind::FileBrowserPopover;
use std::collections::HashMap;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::region_event::{RegionEvent, RegionReply};
use crate::interface_widgets::hit_lookup::find_target_with_widget;
use crate::interface_widgets::widget_behaviour::WidgetBehaviour;
use crate::layout::default_theme::default_theme;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_view::RegionView;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

use crate::data_browsers::asset_browser_settings::{ASSET_FILTER_ROOT, IMPORT_METHOD_PATH, import_method_options};
use crate::data_browsers::browser_colours::panel_back;
use crate::data_browsers::file_browser_commands::{
    ASSETS_ONLY_PATH, DATA_BLOCK_FILTER_PATH, DATA_BLOCK_KIND_ROOT, DISPLAY_MODE_PATH, DISPLAY_SIZE_PATH,
    FILE_BROWSER_ROOT, RECURSION_PATH, REVERSED_PATH, SHOW_HIDDEN_PATH, SHOWS_DATE_PATH, SHOWS_SIZE_PATH, SORT_PATH,
    USE_FILTER_PATH, data_block_kind_path, kind_filter_path,
};
use crate::data_browsers::file_browser_snapshot::{BrowserKind, BrowserSortColumn, FileBrowserSnapshot};
use crate::layout::interface_metrics::InterfaceMetrics;
use crate::layout::node_size_estimate::estimate_stacked_height;
use crate::layout::panel_reordering::PanelReordering;
use crate::layout::region_layout::lay_out_region;
use crate::panels::panel_definition::PanelDefinition;
use crate::panels::panel_row::RegionLayout;
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::panel_tables::tab_of_panel;
use crate::panels::properties_content::PropertiesContent;
use crate::region::live_property::LiveProperty;
use crate::region::tab_layout::{panels_of_tab, region_layout_of};
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;

const RECORDED_OWNER: &str = "header:FileSelectParams";
const RECORDED_FILTER_OWNER: &str = "header:FileSelectIDFilter";
const RECORDED_ASSET_OWNER: &str = "header:FileAssetSelectParams";
const RECORDED_ASSET_FILTER_OWNER: &str = "header:FileAssetSelectIDFilter";
const FILTER_GLOB_PATH: &str = "file_browser.filter_glob";
const LIBRARY_BROWSING_PATH: &str = "file_browser.use_library_browsing";
const BROWSE_MODE_READ: &str = "SpaceFileBrowser.browse_mode";
const PARAMS_READ: &str = "SpaceFileBrowser.params";

fn popover_content() -> PropertiesContent {
    PropertiesContent {
        owner_roots: vec![
            (RECORDED_OWNER.to_owned(), FILE_BROWSER_ROOT.to_owned()),
            (RECORDED_FILTER_OWNER.to_owned(), DATA_BLOCK_KIND_ROOT.to_owned()),
            (RECORDED_ASSET_OWNER.to_owned(), FILE_BROWSER_ROOT.to_owned()),
            (RECORDED_ASSET_FILTER_OWNER.to_owned(), ASSET_FILTER_ROOT.to_owned()),
        ],
        ..PropertiesContent::default()
    }
}

fn popover_values(snapshot: &FileBrowserSnapshot) -> HashMap<String, ShownValue> {
    let mut values = HashMap::from([
        (DISPLAY_MODE_PATH.to_owned(), ShownValue::Choice(snapshot.display_mode.identifier().to_owned())),
        (DISPLAY_SIZE_PATH.to_owned(), ShownValue::Whole(snapshot.thumbnail_points.round() as i64)),
        (SHOWS_SIZE_PATH.to_owned(), ShownValue::Flag(snapshot.shows_size)),
        (SHOWS_DATE_PATH.to_owned(), ShownValue::Flag(snapshot.shows_date)),
        (RECURSION_PATH.to_owned(), ShownValue::Choice(snapshot.recursion.clone())),
        (SORT_PATH.to_owned(), ShownValue::Choice(snapshot.sort.identifier().to_owned())),
        (REVERSED_PATH.to_owned(), ShownValue::Flag(snapshot.reversed)),
        (USE_FILTER_PATH.to_owned(), ShownValue::Flag(snapshot.filters_files)),
        (FILTER_GLOB_PATH.to_owned(), ShownValue::Text(String::new())),
        (LIBRARY_BROWSING_PATH.to_owned(), ShownValue::Flag(snapshot.browses_library)),
        (
            DATA_BLOCK_FILTER_PATH.to_owned(),
            ShownValue::Flag(snapshot.filters_data_blocks || snapshot.kind == BrowserKind::Assets),
        ),
        (ASSETS_ONLY_PATH.to_owned(), ShownValue::Flag(snapshot.shows_assets_only)),
        (SHOW_HIDDEN_PATH.to_owned(), ShownValue::Flag(snapshot.shows_hidden)),
        (BROWSE_MODE_READ.to_owned(), ShownValue::Choice(snapshot.kind.browse_mode().to_owned())),
        (PARAMS_READ.to_owned(), ShownValue::Flag(true)),
    ]);

    values.extend(
        snapshot
            .kind_filters
            .iter()
            .map(|filter| (kind_filter_path(&filter.identifier), ShownValue::Flag(filter.shown))),
    );
    values.extend(
        snapshot
            .data_block_filters
            .iter()
            .map(|filter| (data_block_kind_path(&filter.identifier), ShownValue::Flag(filter.shown))),
    );

    if snapshot.kind == BrowserKind::Assets {
        values.extend(snapshot.asset_settings.shown_values());
    }

    values
}

fn recursion_property(snapshot: &FileBrowserSnapshot) -> LiveProperty {
    let options = snapshot
        .recursions
        .iter()
        .map(|choice| ChoiceOption {
            identifier: choice.identifier.clone(),
            label: choice.title.clone(),
            icon: None,
            tooltip: None,
            arrives: choice.arrives.clone(),
        })
        .collect();

    LiveProperty {
        value: ShownValue::Choice(snapshot.recursion.clone()),
        control: Some(PropertyControl::Choice { options, expanded: false }),
        settable: true,
        arrives: None,
    }
}

fn sort_property(snapshot: &FileBrowserSnapshot) -> LiveProperty {
    let options = BrowserSortColumn::listed_for(snapshot.kind)
        .iter()
        .map(|sort| ChoiceOption {
            identifier: sort.identifier().to_owned(),
            label: sort.title().to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect();

    LiveProperty {
        value: ShownValue::Choice(snapshot.sort.identifier().to_owned()),
        control: Some(PropertyControl::Choice { options, expanded: true }),
        settable: true,
        arrives: None,
    }
}

fn import_method_property(snapshot: &FileBrowserSnapshot) -> LiveProperty {
    LiveProperty {
        value: ShownValue::Choice(snapshot.asset_settings.import.identifier().to_owned()),
        control: Some(PropertyControl::Choice {
            options: import_method_options(snapshot.links_assets),
            expanded: false,
        }),
        settable: true,
        arrives: None,
    }
}

fn popover_layout(
    popover: FileBrowserPopover,
    snapshot: &FileBrowserSnapshot,
) -> (RegionLayout, HashMap<String, ShownValue>) {
    let panel_id = popover.panel_id();
    let panels: Vec<PanelDefinition> = tab_of_panel(panel_id)
        .map(|tab| panels_of_tab(tab, &popover_content()))
        .unwrap_or_default()
        .into_iter()
        .filter(|panel| panel.id == panel_id)
        .map(|panel| PanelDefinition { hides_header: true, ..panel })
        .collect();
    let values = popover_values(snapshot);
    let live = HashMap::from([
        (RECURSION_PATH.to_owned(), recursion_property(snapshot)),
        (SORT_PATH.to_owned(), sort_property(snapshot)),
        (IMPORT_METHOD_PATH.to_owned(), import_method_property(snapshot)),
    ]);

    let layout = region_layout_of(&panels, &HashMap::new(), &live, &values, &PanelStateContext::default());
    let property_split = popover.splits_properties();

    (RegionLayout { property_split, ..layout }, values)
}

pub struct FileBrowserPopoverRegion {
    popover: FileBrowserPopover,
    snapshot: FileBrowserSnapshot,
    behaviour: WidgetBehaviour,
    theme: DrawnTheme,
    view: RegionView,
    laid_out: LaidOutRegion,
    fresh: bool,
    painted: bool,
}

impl FileBrowserPopoverRegion {
    pub fn new(popover: FileBrowserPopover) -> Self {
        Self {
            popover,
            snapshot: FileBrowserSnapshot::default(),
            behaviour: WidgetBehaviour::new(),
            theme: default_theme(),
            view: RegionView::default(),
            laid_out: LaidOutRegion::default(),
            fresh: false,
            painted: false,
        }
    }

    pub fn popover(&self) -> FileBrowserPopover {
        self.popover
    }

    pub fn adopt(&mut self, snapshot: FileBrowserSnapshot) {
        if snapshot == self.snapshot {
            return;
        }

        self.snapshot = snapshot;
        self.forget_layout();
    }

    pub fn width_points(&self) -> f32 {
        reference_scale_roots().popover_width_points(self.popover.width_units(), self.theme.text_size_points)
    }

    pub fn preferred_size_points(&self) -> (f32, f32) {
        let (layout, _) = popover_layout(self.popover, &self.snapshot);
        let metrics = InterfaceMetrics::from_theme(&self.theme);
        let body_height: f32 = layout
            .panels
            .iter()
            .map(|panel| estimate_stacked_height(&panel.body, metrics.template_space, layout.property_split, &metrics))
            .sum();

        (self.width_points(), body_height + 2.0 * metrics.panel_space)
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

        let (layout, values) = popover_layout(self.popover, &self.snapshot);
        let mut laid = lay_out_region(
            &layout,
            &values,
            self.behaviour.states(),
            &self.theme,
            &self.view,
            atlas,
            PanelReordering::Fixed,
        );

        laid.draw.background = Some(panel_back());
        self.laid_out = laid;
        self.fresh = true;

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
