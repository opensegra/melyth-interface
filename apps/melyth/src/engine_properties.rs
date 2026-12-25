use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_hosting::interface_region_content::melyth_region_properties::refresh_properties_values;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::WidgetStates;
use melyth_interface::region::properties_editor::PropertiesEditor;
use melyth_interface::view_state::properties_subject::PropertiesSubject;

use crate::region_properties::RegionProperties;

pub fn properties_subject(tab: &str) -> PropertiesSubject {
    PropertiesSubject::showing(tab)
}

pub struct PropertiesPreparation {
    editor: PropertiesEditor,
    prepared: RegionProperties,
    shown_tab: String,
    read_revision: Option<u64>,
}

impl PropertiesPreparation {
    pub fn sized(width_points: f32, height_points: f32) -> Self {
        Self {
            editor: PropertiesEditor::new(width_points, height_points),
            prepared: RegionProperties::default(),
            shown_tab: String::new(),
            read_revision: None,
        }
    }

    pub fn prepared(&self) -> &RegionProperties {
        &self.prepared
    }

    pub fn refreshed(&mut self, melyth: &mut MelythEngine, tab: &str, atlas: &mut GlyphAtlas) -> bool {
        let revision = melyth.engine.published_snapshot().project_revision();
        let same_tab = self.shown_tab == tab;

        if same_tab && self.read_revision == Some(revision) {
            return false;
        }
        if !refresh_properties_values(&mut self.editor, melyth, tab) {
            return false;
        }

        let Some(panels) = self.editor.active_panels_mut() else {
            return false;
        };

        panels.laid_out(atlas);
        self.prepared = RegionProperties {
            layout: panels.region_layout().clone(),
            values: panels.shown_values().clone(),
            states: WidgetStates::default(),
            scroll_y_points: 0.0,
            kept: std::mem::take(&mut self.prepared.kept),
        };
        self.shown_tab = tab.to_owned();
        self.read_revision = Some(revision);

        true
    }
}

pub fn prepared_properties(
    melyth: &mut MelythEngine,
    tab: &str,
    width_points: f32,
    height_points: f32,
    atlas: &mut GlyphAtlas,
) -> Option<RegionProperties> {
    let mut preparation = PropertiesPreparation::sized(width_points, height_points);

    preparation.refreshed(melyth, tab, atlas).then(|| preparation.prepared().clone())
}
