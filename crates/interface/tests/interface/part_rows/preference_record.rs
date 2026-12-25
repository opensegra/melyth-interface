use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::PointRect;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;
use melyth_interface::hit_path::hit_list::HitTarget;
use melyth_interface::screen::preferences_area::PreferencesArea;

const DISPLAY_PANEL: &str = "USERPREF_PT_interface_display";
const RECORD: &str = include_str!("../../../../../../melyth-engine/crates/engine/reference-record/panels/recorded_panels_preferences.tsv");
const AREA: PointRect = PointRect { x: 0.0, y: 0.0, width: 900.0, height: 600.0 };

#[derive(Debug)]
pub struct DisplayToggle {
    pub label: &'static str,
    pub path: String,
    pub initial: bool,
}

pub fn display_toggles() -> Vec<DisplayToggle> {
    let mut inside_display = false;
    let mut toggles = Vec::new();

    for line in RECORD.lines() {
        let columns: Vec<_> = line.split('\t').collect();

        match columns.as_slice() {
            ["panel", _, panel, ..] => inside_display = *panel == DISPLAY_PANEL,
            ["row", "body", "property", control, label, _, _, _, _, "toggle", initial, ..] if inside_display => {
                let Some(identifier) = control.strip_prefix("property.") else {
                    panic!("Invalid recorded Display property {control}");
                };

                let owner = match identifier {
                    "use_recent_searches" | "show_hidden_ids" => "Preferences",
                    _ => "Preferences.view",
                };
                let initial = match *initial {
                    "1" => true,
                    "0" => false,
                    other => panic!("Invalid recorded Display flag {other} for {control}"),
                };

                toggles.push(DisplayToggle { label, path: format!("{owner}.{identifier}"), initial });
            }
            _ => {}
        }
    }

    assert!(!toggles.is_empty(), "the reference Display panel contains no recorded toggle rows");

    toggles
}

pub fn preference_atlas() -> GlyphAtlas {
    GlyphAtlas::new(INTERFACE_FONT_BYTES, 2.0).unwrap_or_else(|error| panic!("Cannot load the interface font: {error}"))
}

pub fn displayed_toggle(area: &mut PreferencesArea, atlas: &mut GlyphAtlas, toggle: &DisplayToggle) -> HitTarget {
    let laid = area.laid_out(AREA, atlas);
    let target = laid
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == toggle.path)
        .unwrap_or_else(|| panic!("Recorded Display control {} is missing", toggle.path));

    assert!(
        laid.draw.items.iter().any(|drawn| matches!(drawn, DrawItem::Text(run) if run.text == toggle.label)),
        "{} does not draw its recorded label {}",
        toggle.path,
        toggle.label
    );

    target.clone()
}
