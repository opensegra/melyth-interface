use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::key_field::FieldKey;

use crate::layout::region_frame::RegionType;
use crate::text_editors::console_region::ConsoleRegion;
use crate::text_editors::info_region::InfoRegion;
use crate::text_editors::text_editor_region::TextEditorRegion;
use crate::tree::changed_fields::changes_stay_within;
use crate::tree::read_keys::*;

impl TextEditorRegion {
    pub fn reads_of(&self, _region: RegionType) -> Vec<DataKey> {
        reads_of_fields(&TEXT_FIELDS, &EDITOR_CHOICE_READS)
    }
}

impl ConsoleRegion {
    pub fn reads_of(&self, _region: RegionType) -> Vec<DataKey> {
        LOG_READS.to_vec()
    }
}

impl InfoRegion {
    pub fn reads_of(&self, _region: RegionType) -> Vec<DataKey> {
        LOG_READS.to_vec()
    }
}

pub fn changes_patch_shown_text_only(changed: &[FieldKey]) -> bool {
    changes_stay_within(changed, &TEXT_FIELDS)
}

#[cfg(test)]
mod tests {
    use melyth_action_values::data_keys::data_field::DataField;

    use super::*;
    use crate::text_editors::text_editor_snapshot::{ShownText, TextEditorSnapshot};

    fn key_of(owner: u64, field: DataField) -> FieldKey {
        FieldKey::whole(DataKey::of(owner, field))
    }

    #[test]
    fn a_change_to_the_shown_text_patches_only_the_text() {
        assert!(changes_patch_shown_text_only(&[key_of(9, DataField::Contents), key_of(9, DataField::Name)]));
    }

    #[test]
    fn a_change_to_the_editor_choice_rebuilds_the_snapshot() {
        assert!(!changes_patch_shown_text_only(&[key_of(9, DataField::Contents), INTERFACE_STATE.into()]));
        assert!(!changes_patch_shown_text_only(&[]));
    }

    #[test]
    fn adopting_a_shown_text_leaves_the_header_and_flags_alone() {
        let mut region = TextEditorRegion::new();
        let first = TextEditorSnapshot {
            runs_scripts: true,
            shows_footer: true,
            text: Some(ShownText { name: "a.py".to_owned(), body: "one".to_owned(), ..ShownText::default() }),
            ..TextEditorSnapshot::default()
        };

        region.adopt(first);
        region.adopt_shown_text(
            Some(ShownText { name: "a.py".to_owned(), body: "two".to_owned(), revision: 2, ..ShownText::default() }),
            vec![DataKey::of(9, DataField::Contents)],
        );

        let held = region.snapshot();

        assert_eq!(held.text.as_ref().map(|text| text.body.as_str()), Some("two"));
        assert!(held.runs_scripts && held.shows_footer);
        assert_eq!(held.reads, vec![DataKey::of(9, DataField::Contents)]);
        assert_eq!(region.edited_text().as_deref(), Some("two"));
    }
}
