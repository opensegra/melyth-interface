use std::borrow::Cow;
use std::collections::HashMap;

use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_theme::drawn_theme::{DrawnTheme, drawn_revision};
use melyth_foundation::interface_theme::space_colours::{SpaceKind, space_colours};
use melyth_interface_draw::draw_list::{DrawItem, RoundBox, RoundedCorners};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitAction, HitList, HitTarget};
use crate::hit_path::region_event::{RegionEvent, RegionReply};
use crate::interface_widgets::widget_behaviour::WidgetBehaviour;
use crate::layout::bar_items::bar_items_of;
use crate::layout::default_theme::default_theme;
use crate::layout::header_strip::{HeaderStrip, apply_widget_states};
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::layout_colours::TRANSPARENT;
use crate::layout::region_frame::{PlacedRegion, RegionFrames, RegionType};
use crate::layout::widget_identity::widget_id_of_element;
use crate::panels::properties_content::PropertiesContent;
use crate::panels::studio_light_rows::InstalledLight;
use crate::preferences_editor::keymap_listing::KeymapListing;
use crate::preferences_editor::preferences_header::preferences_header_rows;
use crate::preferences_editor::preferences_section::{
    ACTIVE_SECTION_PATH, EXECUTE_TAB, NAVIGATION_TAB, PreferencesSection,
};
use crate::preferences_editor::preferences_values::{live_preferences_of, preference_value, preferences_content};
use crate::region::interface_region::InterfaceRegion;
use crate::region::properties_search::has_search_match;
use crate::region::tab_layout::panels_of_tab;
use crate::screen::draw_list_translation::{append_translated, moved_event, pointer_point_of, translated_targets};
use crate::screen::region_frame_tables::preferences_frames;
use crate::tree::blast_radius::BlastRadius;
use crate::tree::node_id::TreePartId;
use crate::tree::read_keys::PREFERENCES_READS;
use crate::tree::section_cuts::{DrawnSection, SectionCuts};
use crate::tree::sectioned_part_tree::{SectionedPartTree, SectionsLaidOut};

const FALLBACK_PIXELS_PER_POINT: f32 = 1.0;
const SEARCH_FILTER_PATH: &str = "SpacePreferences.search_filter";
const DEVELOPER_EXTRAS_PATH: &str = "PreferencesView.show_developer_ui";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PreferencesRegionRects {
    pub header: Option<PointRect>,
    pub navigation: Option<PointRect>,
    pub execute: Option<PointRect>,
    pub window: Option<PointRect>,
}

impl PreferencesRegionRects {
    fn of(self, region: RegionType) -> Option<PointRect> {
        match region {
            RegionType::Header => self.header,
            RegionType::Ui => self.navigation,
            RegionType::Execute => self.execute,
            RegionType::Window => self.window,
            _ => None,
        }
    }

    fn region_at(self, point: RegionPoint) -> Option<RegionType> {
        [RegionType::Header, RegionType::Execute, RegionType::Ui, RegionType::Window]
            .into_iter()
            .find(|region| self.of(*region).is_some_and(|rect| rect.contains(point)))
    }
}

#[derive(Clone)]
pub struct PreferencesArea {
    section: PreferencesSection,
    navigation: InterfaceRegion,
    page: InterfaceRegion,
    execute: InterfaceRegion,
    header: HeaderStrip,
    header_behaviour: WidgetBehaviour,
    header_hits: HitList,
    header_shown: bool,
    shows_menus: bool,
    values: HashMap<String, ShownValue>,
    values_revision: u64,
    theme_revision: u64,
    keymap: KeymapListing,
    installed_lights: Vec<InstalledLight>,
    placed: Vec<PlacedRegion>,
    rects: PreferencesRegionRects,
    pointer_region: Option<RegionType>,
    laid_out: LaidOutRegion,
    part_tree: SectionedPartTree,
    last_radius: BlastRadius,
    theme: DrawnTheme,
    painted: bool,
}

impl Default for PreferencesArea {
    fn default() -> Self {
        Self::new()
    }
}

fn sections_matching(query: &str, content: &PropertiesContent) -> Vec<PreferencesSection> {
    PreferencesSection::ALL
        .into_iter()
        .filter(|section| query.is_empty() || has_search_match(&panels_of_tab(section.tab(), content), query))
        .collect()
}

fn section_with_match(shown: PreferencesSection, matching: &[PreferencesSection]) -> Option<PreferencesSection> {
    if matching.contains(&shown) {
        return None;
    }

    let position = PreferencesSection::ALL.iter().position(|section| *section == shown)?;
    let (before, after) = PreferencesSection::ALL.split_at(position);

    after.iter().chain(before).find(|section| matching.contains(section)).copied()
}

fn tab_region(content: &PropertiesContent, tab: &str) -> InterfaceRegion {
    let mut region = InterfaceRegion::new_for_preferences();

    region.adopt_content(content);
    region.show_tab(tab);

    region
}

fn area_back(content: PointRect) -> DrawItem {
    let back = space_colours(SpaceKind::Preferences).back;

    DrawItem::RoundBox(RoundBox {
        rect: PointRect::new(0.0, 0.0, content.width, content.height),
        radius_points: 0.0,
        corners: RoundedCorners::NONE,
        fill_top: back,
        fill_bottom: back,
        outline: TRANSPARENT,
        emboss: None,
    })
}

fn append_region(laid: &mut LaidOutRegion, region: &mut InterfaceRegion, rect: PointRect, atlas: &mut TextMeasure) {
    if region.size_points() != (rect.width, rect.height) {
        region.resize(rect.width, rect.height);
    }

    let drawn = region.laid_out(atlas);

    append_translated(&mut laid.draw.items, &drawn.draw, rect);
    laid.hits.targets.extend(translated_targets(&drawn.hits.targets, rect));
}

fn reads_of_target(_region: RegionType, target: &HitTarget) -> Vec<FieldKey> {
    match &target.action {
        HitAction::SetProperty { field, .. } => vec![FieldKey::whole(field.key())],
        _ => PREFERENCES_READS.into_iter().map(FieldKey::whole).collect(),
    }
}

fn merged_reply(mut into: RegionReply, from: RegionReply) -> RegionReply {
    into.redraw |= from.redraw;
    into.cursor = from.cursor;
    into.hides_cursor |= from.hides_cursor;
    if from.tooltip.is_some() {
        into.tooltip = from.tooltip;
    }

    into.commands.extend(from.commands);

    into
}

impl PreferencesArea {
    pub fn new() -> Self {
        let content = preferences_content();
        let section = PreferencesSection::default();
        let mut area = Self {
            section,
            navigation: tab_region(&content, NAVIGATION_TAB),
            page: tab_region(&content, section.tab()),
            execute: tab_region(&content, EXECUTE_TAB),
            header: HeaderStrip::default(),
            header_behaviour: WidgetBehaviour::new(),
            header_hits: HitList::default(),
            header_shown: true,
            shows_menus: true,
            values: HashMap::new(),
            values_revision: 0,
            theme_revision: 0,
            keymap: KeymapListing::default(),
            installed_lights: Vec::new(),
            placed: Vec::new(),
            rects: PreferencesRegionRects::default(),
            pointer_region: None,
            laid_out: LaidOutRegion::default(),
            part_tree: SectionedPartTree::new(TreePartId::PREFERENCES),
            last_radius: BlastRadius::default(),
            theme: default_theme(),
            painted: false,
        };

        area.refresh_values();

        area
    }

    pub fn section(&self) -> PreferencesSection {
        self.section
    }

    pub fn shows_header(&self) -> bool {
        self.header_shown
    }

    pub fn region_rects(&self) -> PreferencesRegionRects {
        self.rects
    }

    pub fn sectioned_tree(&self) -> &SectionedPartTree {
        &self.part_tree
    }

    pub fn last_blast_radius(&self) -> BlastRadius {
        self.last_radius
    }

    pub fn page_panel_titles(&self) -> Vec<&str> {
        self.page.panel_titles()
    }

    pub fn holds_preference_values(&self, values: &HashMap<String, ShownValue>) -> bool {
        self.values == *values
    }

    pub fn holds_current_keymap(&self) -> bool {
        self.section != PreferencesSection::Keymap || self.keymap.is_current()
    }

    pub fn adopt_current_keymap(&mut self) {
        if !self.holds_current_keymap() {
            self.refresh_values();
        }
    }

    pub fn shown_installed_lights(&self) -> &[InstalledLight] {
        if self.section == PreferencesSection::Lights { &self.installed_lights } else { &[] }
    }

    pub fn adopt_installed_lights(&mut self, installed: Vec<InstalledLight>) -> bool {
        if self.installed_lights == installed {
            return false;
        }

        self.installed_lights = installed;
        if self.section == PreferencesSection::Lights {
            self.refresh_values();
        }

        true
    }

    fn shown_page_content(&mut self) -> PropertiesContent {
        let mut content = preferences_content();
        let shows_developer_extras = preference_value(DEVELOPER_EXTRAS_PATH, &self.values) == ShownValue::Flag(true);

        content.states = content.states.with_developer_extras(shows_developer_extras);
        content.studio_lights = self.shown_installed_lights().to_vec();

        if self.section == PreferencesSection::Keymap {
            if !self.keymap.is_current() {
                self.keymap = KeymapListing::read();
            }

            self.keymap.add_to(&self.values, &mut content);
        } else {
            self.keymap = KeymapListing::default();
        }

        content
    }

    pub fn adopt_preference_values(&mut self, values: &HashMap<String, ShownValue>) -> bool {
        if self.holds_preference_values(values) {
            return false;
        }

        self.values.clone_from(values);
        self.refresh_values();

        true
    }

    pub fn adopt_preference_value(&mut self, path: &str, shown: &ShownValue) -> bool {
        if self.values.get(path) == Some(shown) {
            return false;
        }

        self.values.insert(path.to_owned(), shown.clone());
        self.refresh_values();

        true
    }

    pub fn adopt_placed_regions(&mut self, placed: &[PlacedRegion]) {
        if self.placed.as_slice() == placed {
            return;
        }

        self.placed = placed.to_vec();
        self.painted = false;
    }

    pub fn set_shows_menus(&mut self, shows_menus: bool) {
        self.shows_menus = shows_menus;
        self.painted = false;
    }

    pub fn hide_header(&mut self) {
        self.header_shown = false;
        self.painted = false;
    }

    pub fn laid_out(&mut self, content: PointRect, atlas: &mut TextMeasure) -> &LaidOutRegion {
        let rects = self.local_rects(content);
        let mut laid = LaidOutRegion::default();
        let mut cuts = SectionCuts::default();

        laid.draw.push(area_back(content));

        if let Some(rect) = rects.window {
            append_region(&mut laid, &mut self.page, rect, atlas);
        }

        cuts.cut(RegionType::Window, laid.draw.items.len(), laid.hits.targets.len());
        if let Some(rect) = rects.navigation {
            append_region(&mut laid, &mut self.navigation, rect, atlas);
        }

        cuts.cut(RegionType::Ui, laid.draw.items.len(), laid.hits.targets.len());
        if let Some(rect) = rects.execute {
            append_region(&mut laid, &mut self.execute, rect, atlas);
        }

        cuts.cut(RegionType::Execute, laid.draw.items.len(), laid.hits.targets.len());
        if let Some(rect) = rects.header {
            self.append_header(&mut laid, rect, atlas);
        }

        cuts.cut(RegionType::Header, laid.draw.items.len(), laid.hits.targets.len());
        laid.content_height_points = content.height;
        self.rects = rects;
        self.laid_out = laid;
        self.adopt_part_tree(&cuts.into_sections());

        &self.laid_out
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        match event {
            RegionEvent::Resized { .. } => {
                self.painted = false;

                return RegionReply { redraw: true, ..RegionReply::default() };
            }
            RegionEvent::PointerLeft => {
                let reply = match self.pointer_region {
                    Some(left) => self.respond_in(left, event),
                    None => RegionReply::default(),
                };

                self.pointer_region = None;

                return reply;
            }
            _ => {}
        }

        let pointed = pointer_point_of(event).map(|point| self.rects.region_at(point));
        let mut reply = RegionReply::default();

        if let Some(entered) = pointed
            && entered != self.pointer_region
        {
            if let Some(left) = self.pointer_region {
                reply = self.respond_in(left, &RegionEvent::PointerLeft);
            }

            self.pointer_region = entered;
        }

        let Some(region) = self.pointer_region else { return reply };

        let answered = self.respond_in(region, event);

        merged_reply(reply, answered)
    }

    pub fn needs_paint(&self) -> bool {
        !self.painted || self.navigation.needs_paint() || self.page.needs_paint() || self.execute.needs_paint()
    }

    pub fn forget_painting(&mut self) {
        self.theme.follow_drawn();
        if self.section == PreferencesSection::Themes && self.theme_revision != drawn_revision() {
            self.refresh_values();
        }

        self.painted = false;
        self.navigation.forget_painting();
        self.page.forget_painting();
        self.execute.forget_painting();
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
        self.navigation.note_painted();
        self.page.note_painted();
        self.execute.note_painted();
    }

    pub fn hovered_tooltip(&self) -> Option<String> {
        match self.pointer_region? {
            RegionType::Header => {
                let hovered = self.header_behaviour.states().hovered?;

                self.header_hits.targets.iter().find(|target| target.widget == hovered)?.tooltip.clone()
            }
            RegionType::Ui => self.navigation.hovered_tooltip().map(str::to_owned),
            RegionType::Execute => self.execute.hovered_tooltip().map(str::to_owned),
            _ => self.page.hovered_tooltip().map(str::to_owned),
        }
    }

    fn refresh_values(&mut self) {
        let chosen = self.values.get(ACTIVE_SECTION_PATH).and_then(PreferencesSection::of_value);

        if let Some(section) = chosen
            && section != self.section
        {
            self.section = section;
            self.page.show_tab(section.tab());
        }

        self.show_search_matches();

        let content = self.shown_page_content();

        self.page.adopt_content(&content);
        self.values_revision += 1;
        self.theme_revision = drawn_revision();

        let mut shown_values = self.values.clone();

        shown_values.insert(ACTIVE_SECTION_PATH.to_owned(), ShownValue::Choice(self.section.identifier().to_owned()));

        for region in [&mut self.navigation, &mut self.page, &mut self.execute] {
            let live = live_preferences_of(region.property_paths(), &shown_values);

            region.adopt_values(self.values_revision, live);
        }

        self.painted = false;
    }

    fn search_query(&self) -> String {
        match self.values.get(SEARCH_FILTER_PATH) {
            Some(ShownValue::Text(query)) => query.trim().to_owned(),
            _ => String::new(),
        }
    }

    fn show_search_matches(&mut self) {
        let query = self.search_query();
        let content = preferences_content();
        let matching = sections_matching(&query, &content);
        let unmatched = PreferencesSection::ALL
            .into_iter()
            .enumerate()
            .filter(|(_, section)| !matching.contains(section))
            .filter_map(|(index, _)| u8::try_from(index).ok())
            .map(|index| widget_id_of_element(ACTIVE_SECTION_PATH, index))
            .collect();

        if let Some(section) = section_with_match(self.section, &matching) {
            self.section = section;
            self.page.show_tab(section.tab());
        }

        self.navigation.adopt_unmatched_choices(unmatched);
        self.page.set_search_query(&query);
    }

    fn local_rects(&self, content: PointRect) -> PreferencesRegionRects {
        let placed = if self.placed.is_empty() {
            let mut frames = RegionFrames::new(preferences_frames(Some(content.width)));

            frames.placed(content, FALLBACK_PIXELS_PER_POINT)
        } else {
            self.placed.clone()
        };
        let local = |region: RegionType| {
            let shown = placed.iter().find(|shown| shown.region == region)?.rect?;

            Some(PointRect::new(shown.x - content.x, shown.y - content.y, shown.width, shown.height))
        };

        PreferencesRegionRects {
            header: local(RegionType::Header).filter(|_| self.header_shown),
            navigation: local(RegionType::Ui),
            execute: local(RegionType::Execute),
            window: local(RegionType::Window),
        }
    }

    fn append_header(&mut self, laid: &mut LaidOutRegion, rect: PointRect, atlas: &mut TextMeasure) {
        let bar = PointRect::new(0.0, 0.0, rect.width, rect.height);
        let rows = preferences_header_rows(&self.values, self.shows_menus);
        let mut items = bar_items_of(&rows, &self.values, &self.theme, atlas);
        let hovered = apply_widget_states(&mut items, self.header_behaviour.states());
        let header = self.header.laid_out(bar, &items, hovered.as_deref(), SpaceKind::Preferences, &self.theme, atlas);

        append_translated(&mut laid.draw.items, &header.draw, rect);
        laid.hits.targets.extend(translated_targets(&header.targets, rect));
        self.header_hits = HitList { targets: header.targets };
    }

    fn respond_in(&mut self, region: RegionType, event: &RegionEvent) -> RegionReply {
        let Some(rect) = self.rects.of(region) else { return RegionReply::default() };

        let local = moved_event(event, RegionPoint { x: -rect.x, y: -rect.y });
        let reply = match region {
            RegionType::Header => self.header_behaviour.respond(&local, &self.header_hits),
            RegionType::Ui => self.navigation.respond(&local),
            RegionType::Execute => self.execute.respond(&local),
            _ => self.page.respond(&local),
        };

        if reply.redraw {
            self.painted = false;
        }

        reply
    }

    fn adopt_part_tree(&mut self, sections: &[DrawnSection]) {
        let laid = SectionsLaidOut { draws: &self.laid_out.draw.items, targets: &self.laid_out.hits.targets, sections };

        self.last_radius =
            self.part_tree.adopt_sections(laid, &|region, target| Cow::Owned(reads_of_target(region, target)));
    }
}
