use std::collections::HashMap;
use std::fmt;
use std::ops::Deref;
use std::sync::{OnceLock, PoisonError, RwLock};

use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_owner::LOCAL_OWNERS_START;

pub const FIELD_KEY_OWNER: u64 = LOCAL_OWNERS_START + 1;
pub const REFERENCE_SIDEBAR_FIELD_OWNER: u64 = LOCAL_OWNERS_START + 2;
pub const IMAGE_EDITOR_FIELD_OWNER: u64 = LOCAL_OWNERS_START + 3;
const LOCAL_FIELD_NUMBERS_START: u32 = 1 << 31;

static FIELD_KEYS: OnceLock<RwLock<HashMap<Box<str>, u32>>> = OnceLock::new();

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PanelField {
    path: String,
    key: DataKey,
}

impl PanelField {
    pub fn of(path: impl Into<String>) -> PanelField {
        let path = path.into();
        let key = interned_key_of(&path);

        PanelField { path, key }
    }

    pub fn owned(key: DataKey, path: impl Into<String>) -> PanelField {
        PanelField { path: path.into(), key }
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn key(&self) -> DataKey {
        self.key
    }

    pub fn into_path(self) -> String {
        self.path
    }
}

impl Deref for PanelField {
    type Target = str;

    fn deref(&self) -> &str {
        &self.path
    }
}

impl fmt::Display for PanelField {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.path)
    }
}

impl PartialEq<str> for PanelField {
    fn eq(&self, other: &str) -> bool {
        self.path == other
    }
}

impl PartialEq<&str> for PanelField {
    fn eq(&self, other: &&str) -> bool {
        self.path == *other
    }
}

impl From<String> for PanelField {
    fn from(path: String) -> PanelField {
        PanelField::of(path)
    }
}

impl From<&str> for PanelField {
    fn from(path: &str) -> PanelField {
        PanelField::of(path)
    }
}

impl From<&PanelField> for PanelField {
    fn from(field: &PanelField) -> PanelField {
        field.clone()
    }
}

impl From<&String> for PanelField {
    fn from(path: &String) -> PanelField {
        PanelField::of(path.as_str())
    }
}

impl From<&PanelField> for String {
    fn from(field: &PanelField) -> String {
        field.path.clone()
    }
}

impl From<PanelField> for String {
    fn from(field: PanelField) -> String {
        field.path
    }
}

pub fn local_field_key(owner_id: u64, index: u32) -> DataKey {
    DataKey { owner_id, field: LOCAL_FIELD_NUMBERS_START.saturating_add(index) }
}

pub fn local_field_index(key: DataKey, owner_id: u64) -> Option<usize> {
    if key.owner_id != owner_id {
        return None;
    }

    usize::try_from(key.field.checked_sub(LOCAL_FIELD_NUMBERS_START)?).ok()
}

pub fn known_field_key(path: &str) -> Option<DataKey> {
    let keys = FIELD_KEYS.get()?.read().unwrap_or_else(PoisonError::into_inner);
    let field = keys.get(path).copied()?;

    Some(DataKey { owner_id: FIELD_KEY_OWNER, field })
}

fn interned_key_of(path: &str) -> DataKey {
    if let Some(known) = known_field_key(path) {
        return known;
    }

    let keys = FIELD_KEYS.get_or_init(|| RwLock::new(HashMap::new()));
    let mut written = keys.write().unwrap_or_else(PoisonError::into_inner);
    let interned = u32::try_from(written.len()).unwrap_or(u32::MAX);
    let next_field = LOCAL_FIELD_NUMBERS_START.saturating_add(interned);
    let field = *written.entry(path.into()).or_insert(next_field);

    DataKey { owner_id: FIELD_KEY_OWNER, field }
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::data_keys::data_field::DataField;

    #[test]
    fn a_local_field_number_lies_past_every_data_field_and_reads_back_its_index() {
        let key = local_field_key(REFERENCE_SIDEBAR_FIELD_OWNER, 0);

        assert!(DataField::of_number(key.field).is_none());
        assert!(DataField::of_number(local_field_key(IMAGE_EDITOR_FIELD_OWNER, 7).field).is_none());
        assert!(DataField::of_number(PanelField::of("objects[\"Cube\"].location").key().field).is_none());
        assert_eq!(local_field_index(key, REFERENCE_SIDEBAR_FIELD_OWNER), Some(0));
        assert_eq!(local_field_index(key, IMAGE_EDITOR_FIELD_OWNER), None);

        let numbered_from_zero = DataKey { owner_id: REFERENCE_SIDEBAR_FIELD_OWNER, field: 3 };

        assert_eq!(local_field_index(numbered_from_zero, REFERENCE_SIDEBAR_FIELD_OWNER), None);
    }
}
