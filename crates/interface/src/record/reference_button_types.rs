use melyth_foundation::file_system as fs;
use std::path::Path;

use crate::record::record_error::RecordError;

const ENUM_OPENING: &str = "enum class ButtonType : int8_t {";
const FIRST_VALUE: u8 = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReferenceButtonTypes {
    names: Vec<String>,
}

impl ReferenceButtonTypes {
    pub fn read(header: &Path) -> Result<Self, RecordError> {
        let text = fs::read_to_string(header).map_err(|cause| RecordError::Unreadable {
            path: header.display().to_string(),
            cause: cause.to_string(),
        })?;

        Self::parsed(&text).ok_or_else(|| RecordError::NoButtonTypes { path: header.display().to_string() })
    }

    pub fn parsed(header_text: &str) -> Option<Self> {
        let body = header_text.split_once(ENUM_OPENING)?.1.split_once("};")?.0;
        let names: Vec<String> = body
            .lines()
            .map(str::trim)
            .filter(|line| !is_comment_line(line))
            .filter_map(|line| line.split([',', ' ', '=']).next())
            .filter(|name| name.chars().next().is_some_and(char::is_alphabetic))
            .map(str::to_owned)
            .collect();

        (!names.is_empty()).then_some(Self { names })
    }

    pub fn name_of(&self, recorded: u8) -> Option<&str> {
        recorded.checked_sub(FIRST_VALUE).and_then(|index| self.names.get(usize::from(index))).map(String::as_str)
    }

    pub fn number_of(&self, name: &str) -> Option<u8> {
        let index = self.names.iter().position(|known| known == name)?;

        u8::try_from(index).ok().map(|index| index + FIRST_VALUE)
    }

    pub fn len(&self) -> usize {
        self.names.len()
    }

    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }
}

fn is_comment_line(line: &str) -> bool {
    let mut characters = line.chars();

    matches!((characters.next(), characters.next()), (Some('*'), _) | (Some('/'), Some('*' | '/')))
}
