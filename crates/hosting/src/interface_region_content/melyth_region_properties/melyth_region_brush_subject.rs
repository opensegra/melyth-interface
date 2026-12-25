use melyth_engine_session::snapshot_reads::SnapshotReads;
use crate::interface_region_content::unified_paint_owner::is_unified_owned;
use melyth_interface::panels::panel_subject::PanelSubject;
use melyth_interface::panels::properties_content::PropertiesContent;
use melyth_interface::panels::subject_condition::subject_field_names;
use melyth_interface::panels::template_widgets::brush_card_key;
use melyth_interface::region::melyth_region_brush_subject::{
    BrushSubjectSource, FIELD_IDENTIFIERS, read_word, source_of,
};
use melyth_interface::region::melyth_region_widgets::paint_mode_of;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_render_core::interface_icons::brush_previews::brush_preview_picture;
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;

fn subject_of(engine: &EngineSnapshot, source: &BrushSubjectSource) -> Option<PanelSubject> {
    let paint = format!("scene.tool_settings.{}", source.paint_settings);
    let unified = format!("{paint}.unified_paint_settings");
    let owners = [format!("{paint}.brush"), paint.clone(), unified.clone()];
    let subject_type = read_word(engine, &format!("{paint}.brush.{}", source.brush_type))?;
    let mut fields = Vec::new();

    for field in subject_field_names(source.subject_mode) {
        let identifier =
            FIELD_IDENTIFIERS.iter().find(|(name, _)| *name == field).map_or(field.as_str(), |(_, renamed)| renamed);
        let word = if is_unified_owned(engine, &paint, identifier) {
            read_word(engine, &format!("{unified}.{identifier}"))
        } else {
            owners.iter().find_map(|owner| read_word(engine, &format!("{owner}.{identifier}")))
        };

        if let Some(word) = word {
            fields.push((field, word));
        }
    }

    Some(PanelSubject { mode: source.subject_mode.to_owned(), subject_type, fields })
}

pub fn add_brush_card(
    engine: &EngineSnapshot,
    mode: ViewportMode,
    content: &mut PropertiesContent,
) -> Option<PanelSubject> {
    let paint_mode = paint_mode_of(mode)?;

    let source = source_of(paint_mode);

    if let Some(brush) = engine.active_brush(paint_mode) {
        if let Some(picture) = brush_preview_picture(source.shelf, &brush.name) {
            content.pictures.push((brush_card_key().to_owned(), picture));
        }

        content.computed_texts.push((brush_card_key().to_owned(), brush.name));
    }

    subject_of(engine, &source)
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::io::export::property::PropertyValue;
    use melyth_action_values::sculpt_paint::modes::PaintMode;
    use melyth_interface::region::melyth_region_brush_subject::word_of;

    #[test]
    fn subject_words_are_lowercase_like_the_recorded_conditions() {
        assert_eq!(word_of(PropertyValue::Choice("SCENE".to_owned())), Some("scene".to_owned()));
        assert_eq!(word_of(PropertyValue::Boolean(true)), Some("true".to_owned()));
        assert_eq!(word_of(PropertyValue::Float(1.0)), None);
    }

    #[test]
    fn every_paint_mode_names_its_shelf_and_settings() {
        for mode in PaintMode::ALL {
            let source = source_of(mode);

            assert!(source.brush_type.ends_with("_brush_type"));
            assert!(source.shelf.starts_with("brush_"));
        }
    }
}
