use std::collections::HashMap;

use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::region_event::{RegionEvent, RegionReply};
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_view::RegionView;
use crate::media_editors::clip_panel_content::add_clip_panel_content;
use crate::media_editors::media_area_settings::MediaAreaSettings;
use crate::media_editors::media_editor_kind::MediaEditorKind;
use crate::media_editors::media_popover_kind::MediaPopover;
use crate::media_editors::melyth_media_editors_poll_reads::insert_media_poll_reads;
use crate::media_editors::melyth_media_editors_snapshot::media_poll_facts_of;
use crate::media_editors::sequencer_panel_content::add_sequencer_panel_content;
use crate::panels::panel_definition::PanelDefinition;
use crate::panels::panel_row::RegionLayout;
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::panel_tables::tab_of_panel;
use crate::panels::properties_content::PropertiesContent;
use crate::region::live_property::LiveProperty;
use crate::region::live_property_reading::live_property_of;
use crate::region::tab_layout::{panels_of_tab, property_paths_of, region_layout_of};
use crate::viewport_chrome::popover_block::PopoverBlock;
use melyth_screen_values::screen_layout::other_editor::OtherEditor;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MediaPopoverShown {
    pub layout: RegionLayout,
    pub values: HashMap<String, ShownValue>,
}

fn popover_content_of(engine: &dyn SnapshotReads, editor: MediaEditorKind) -> PropertiesContent {
    let mut content = PropertiesContent::default();

    match editor {
        MediaEditorKind::Clip => {
            if let Some(clip) = engine.editors_movie_clip() {
                add_clip_panel_content(clip, &mut content);
            }
        }
        MediaEditorKind::Sequencer => add_sequencer_panel_content(None, &mut content),
    }

    content
}

fn popover_panels(popover: MediaPopover, content: &PropertiesContent) -> Vec<PanelDefinition> {
    let Some(tab) = tab_of_panel(popover.panel_id()) else { return Vec::new() };

    let mut panels = panels_of_tab(tab, content);

    for panel in &mut panels {
        panel.hides_header |= panel.id == popover.panel_id();
    }

    panels
}

pub fn media_popover_shown(engine: &dyn SnapshotReads, popover: MediaPopover, area: &str) -> MediaPopoverShown {
    let panels = popover_panels(popover, &popover_content_of(engine, popover.editor()));
    let settings = MediaAreaSettings::of(engine, area);
    let editor = match popover.editor() {
        MediaEditorKind::Clip => OtherEditor::Clip,
        MediaEditorKind::Sequencer => OtherEditor::Sequencer,
    };
    let mut live: HashMap<String, LiveProperty> = property_paths_of(&panels)
        .into_iter()
        .map(|path| {
            let row = settings.row_at(&path).unwrap_or_else(|| live_property_of(engine, &path));

            (path, row)
        })
        .collect();

    insert_media_poll_reads(&mut live, &media_poll_facts_of(engine, editor));

    let values: HashMap<String, ShownValue> =
        live.iter().map(|(path, property)| (path.clone(), property.value.clone())).collect();
    let layout = region_layout_of(&panels, &HashMap::new(), &live, &values, &PanelStateContext::default());

    MediaPopoverShown { layout, values }
}

pub struct MediaPopoverRegion {
    shown: MediaPopoverShown,
    block: PopoverBlock,
}

impl MediaPopoverRegion {
    pub fn new(popover: MediaPopover) -> Self {
        Self { shown: MediaPopoverShown::default(), block: PopoverBlock::new(popover.width_units()) }
    }

    pub fn adopt(&mut self, shown: MediaPopoverShown) {
        if shown == self.shown {
            return;
        }

        self.shown = shown;
        self.block.forget_layout();
    }

    pub fn preferred_size(&self, atlas: &mut TextMeasure) -> (f32, f32) {
        self.block.preferred_size(&self.shown.layout, atlas)
    }

    pub fn laid_out(&mut self, view: &RegionView, atlas: &mut TextMeasure) -> &LaidOutRegion {
        self.block.laid_out((&self.shown.layout, &self.shown.values), view, atlas)
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        self.block.respond(event)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_popover_draws_its_recorded_panels_without_the_first_header() {
        for popover in MediaPopover::EVERY {
            let panels = popover_panels(popover, &PropertiesContent::default());
            let first = panels.iter().find(|panel| panel.id == popover.panel_id());

            assert!(first.is_some_and(|panel| panel.hides_header), "{} is recorded", popover.panel_id());
        }
    }
}
