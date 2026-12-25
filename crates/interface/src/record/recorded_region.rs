use melyth_foundation::file_system as fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::record::record_error::RecordError;
use melyth_io_core::embedded_data::decoded_document;

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct RecordedKeymapItem {
    pub operator: String,
    pub event: String,
    pub value: String,
    pub shift: i32,
    pub ctrl: i32,
    pub alt: i32,
    pub oskey: i32,
    pub call: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct RecordedKeymap {
    pub name: String,
    pub items: Vec<RecordedKeymapItem>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct RecordedButton {
    #[serde(rename = "type")]
    pub button_type: u8,
    pub rect: [f32; 4],
    pub label: String,
    pub icon: String,
    pub flag: i64,
    pub drawflag: i64,
    pub emboss: i32,
    pub active: bool,
    pub disabled: bool,
    pub inactive: bool,
    #[serde(default)]
    pub property: Option<String>,
    #[serde(default)]
    pub property_identifier: Option<String>,
    #[serde(default)]
    pub index: Option<i32>,
    #[serde(default)]
    pub limits: Option<[f64; 4]>,
    #[serde(default)]
    pub operator: Option<String>,
    #[serde(default)]
    pub call: Option<String>,
    #[serde(default)]
    pub opens: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct RecordedBlock {
    pub name: String,
    pub panel: String,
    pub open: bool,
    pub rect: [f32; 4],
    pub buttons: Vec<RecordedButton>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct RecordedRegion {
    pub state: String,
    pub window: u32,
    pub area: u32,
    pub editor: String,
    pub region: String,
    pub rect: [i32; 4],
    pub scale: f32,
    pub pixel_size: f32,
    pub pixels: String,
    pub keymaps: Vec<RecordedKeymap>,
    pub area_keymaps: Vec<RecordedKeymap>,
    pub blocks: Vec<RecordedBlock>,
}

impl RecordedRegion {
    pub fn width_pixels(&self) -> i32 {
        self.rect[2] - self.rect[0] + 1
    }

    pub fn height_pixels(&self) -> i32 {
        self.rect[3] - self.rect[1] + 1
    }

    pub fn buttons(&self) -> impl Iterator<Item = &RecordedButton> {
        self.blocks.iter().flat_map(|block| block.buttons.iter())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedPicture {
    pub width: u32,
    pub height: u32,
    pub rgba_top_row_first: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct InterfaceRecord {
    pub directory: PathBuf,
    pub regions: Vec<RecordedRegion>,
}

impl InterfaceRecord {
    pub fn read(directory: &Path) -> Result<Self, RecordError> {
        let path = directory.join("regions.jsonl");
        let text = fs::read_to_string(&path)
            .map_err(|cause| RecordError::Unreadable { path: path.display().to_string(), cause: cause.to_string() })?;
        let mut regions = Vec::new();

        for (line_index, line) in text.lines().enumerate().filter(|(_, line)| !line.trim().is_empty()) {
            let region = decoded_document(line).map_err(|cause| RecordError::Malformed {
                path: path.display().to_string(),
                line: line_index + 1,
                cause: cause.to_string(),
            })?;

            regions.push(region);
        }

        Ok(Self { directory: directory.to_path_buf(), regions })
    }

    pub fn states(&self) -> Vec<&str> {
        let mut states: Vec<&str> = Vec::new();

        for region in &self.regions {
            if !states.contains(&region.state.as_str()) {
                states.push(&region.state);
            }
        }

        states
    }

    pub fn regions_of<'a>(&'a self, state: &'a str, editor: &'a str) -> impl Iterator<Item = &'a RecordedRegion> {
        self.regions.iter().filter(move |region| region.state == state && region.editor == editor)
    }

    pub fn picture(&self, region: &RecordedRegion) -> Result<RecordedPicture, RecordError> {
        let path = self.directory.join("pixels").join(&region.pixels);
        let picture_error = |cause: String| RecordError::Picture { path: path.display().to_string(), cause };
        let bytes = fs::read(&path).map_err(|cause| picture_error(cause.to_string()))?;
        let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
        let mut reader = decoder.read_info().map_err(|cause| picture_error(cause.to_string()))?;
        let size = reader.output_buffer_size().ok_or_else(|| picture_error("no output size".to_owned()))?;
        let mut rgba = vec![0_u8; size];
        let frame = reader.next_frame(&mut rgba).map_err(|cause| picture_error(cause.to_string()))?;

        rgba.truncate(frame.buffer_size());

        Ok(RecordedPicture { width: frame.width, height: frame.height, rgba_top_row_first: rgba })
    }
}
