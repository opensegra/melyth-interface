use crate::animation_editors::animation_editors_error::AnimationEditorsError;
use crate::animation_editors::animation_snapshot::CurvePart;
use crate::animation_editors::editor_field_path::ModifierOwner;
use melyth_foundation::names::name_words::leads_with;
use melyth_foundation::names::name_words::words_after;

pub const COMMAND_PREFIX: &str = "animation_editors.";
const COMMAND_WORD: &str = "animation_editors";
const FIELD_SEPARATOR: char = '\u{1f}';
const LIST_SEPARATOR: char = '\u{1e}';
const PAIR_SEPARATOR: char = '\u{1d}';

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelToggle {
    Mute,
    Protect,
    Hide,
    Expand,
    Solo,
}

impl ChannelToggle {
    pub fn setting_name(self) -> &'static str {
        match self {
            Self::Mute => "mute",
            Self::Protect => "protect",
            Self::Hide => "hide",
            Self::Expand => "expand",
            Self::Solo => "solo",
        }
    }

    fn of_setting_name(name: &str) -> Option<Self> {
        match name {
            "mute" => Some(Self::Mute),
            "protect" => Some(Self::Protect),
            "hide" => Some(Self::Hide),
            "expand" => Some(Self::Expand),
            "solo" => Some(Self::Solo),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragTarget {
    Keys,
    Strips,
    Markers,
}

impl DragTarget {
    fn word(self) -> &'static str {
        match self {
            Self::Keys => "keys",
            Self::Strips => "strips",
            Self::Markers => "markers",
        }
    }

    fn of_word(word: &str) -> Self {
        match word {
            "strips" => Self::Strips,
            "markers" => Self::Markers,
            _ => Self::Keys,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct KeyPick {
    pub channel: String,
    pub frame: f32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StripPick {
    pub channel: String,
    pub strip: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AnimationEditorCommand {
    ClickChannel { channel: String, extend: bool, extend_range: bool, children_only: bool },
    BoxSelectChannels { channels: Vec<String>, extend: bool, deselect: bool },
    SelectChannelKeys { channel: String, extend: bool },
    FlipChannelSetting { channel: String, setting: ChannelToggle },
    PushDown { channel: String },
    ClickKeys { channel: String, frame: f32, threshold_frames: f32, extend: bool, column: bool },
    SelectSideKeys { before: bool, extend: bool },
    ClickCurvePoint { curve: String, frame: f32, part: CurvePart, extend: bool, column: bool },
    ClickWholeCurve { curve: String, extend: bool },
    ClickInsertKey { frame: f32, channel_value: f32, extend: bool },
    SetGraphCursor { frame: f32, cursor_value: f32 },
    DuplicateStrips { linked: bool },
    DeselectAllKeys,
    BoxSelectKeys { first_channel: String, last_channel: String, frames: [f32; 2], extend: bool, deselect: bool },
    BoxSelectCurvePoints { frames: [f32; 2], values: [f32; 2], extend: bool, deselect: bool },
    ClickStrip { strip: Option<StripPick>, extend: bool },
    BoxSelectStrips { strips: Vec<StripPick>, extend: bool, deselect: bool },
    StartDrag { target: DragTarget },
    UpdateDrag { frames: f32, values: f32, precise: bool },
    FinishDrag { cancelled: bool },
    ApplyKeySlider,
    CancelKeySlider,
    SelectMarker { frame: Option<i32>, extend: bool, camera: bool },
    SelectSideMarkers { before: bool, extend: bool },
    BoxSelectMarkers { frames: [i32; 2], extend: bool, deselect: bool },
    PickKeys { keys: Vec<KeyPick>, extend: bool, deselect: bool },
    UnassignStripSlot,
    RemoveModifier { owner: ModifierOwner, index: usize },
    CopyModifiers { owner: ModifierOwner },
    PasteModifiers { owner: ModifierOwner },
    AddDriverVariable,
    RemoveDriverVariable { index: usize },
}

fn flag_text(flag: bool) -> &'static str {
    if flag { "1" } else { "0" }
}

fn part_text(part: CurvePart) -> &'static str {
    match part {
        CurvePart::Key => "key",
        CurvePart::LeftHandle => "left_handle",
        CurvePart::RightHandle => "right_handle",
    }
}

fn strip_text(pick: &StripPick) -> String {
    format!("{}{PAIR_SEPARATOR}{}", pick.channel, pick.strip)
}

impl AnimationEditorCommand {
    pub fn verb(&self) -> &'static str {
        match self {
            Self::ClickChannel { .. } => "click_channel",
            Self::BoxSelectChannels { .. } => "box_select_channels",
            Self::SelectChannelKeys { .. } => "select_channel_keys",
            Self::FlipChannelSetting { .. } => "flip_channel_setting",
            Self::PushDown { .. } => "push_down",
            Self::ClickKeys { .. } => "click_keys",
            Self::SelectSideKeys { .. } => "select_side_keys",
            Self::ClickCurvePoint { .. } => "click_curve_point",
            Self::ClickWholeCurve { .. } => "click_whole_curve",
            Self::ClickInsertKey { .. } => "click_insert_key",
            Self::SetGraphCursor { .. } => "set_graph_cursor",
            Self::DuplicateStrips { .. } => "duplicate_strips",
            Self::DeselectAllKeys => "deselect_all_keys",
            Self::BoxSelectKeys { .. } => "box_select_keys",
            Self::BoxSelectCurvePoints { .. } => "box_select_curve_points",
            Self::ClickStrip { .. } => "click_strip",
            Self::BoxSelectStrips { .. } => "box_select_strips",
            Self::StartDrag { .. } => "start_drag",
            Self::UpdateDrag { .. } => "update_drag",
            Self::FinishDrag { .. } => "finish_drag",
            Self::ApplyKeySlider => "apply_key_slider",
            Self::SelectMarker { .. } => "select_marker",
            Self::SelectSideMarkers { .. } => "select_side_markers",
            Self::BoxSelectMarkers { .. } => "box_select_markers",
            Self::PickKeys { .. } => "pick_keys",
            Self::UnassignStripSlot => "unassign_strip_slot",
            Self::RemoveModifier { .. } => "remove_modifier",
            Self::CopyModifiers { .. } => "copy_modifiers",
            Self::PasteModifiers { .. } => "paste_modifiers",
            Self::AddDriverVariable => "add_driver_variable",
            Self::RemoveDriverVariable { .. } => "remove_driver_variable",
            Self::CancelKeySlider => "cancel_key_slider",
        }
    }

    fn fields(&self) -> Vec<String> {
        match self {
            Self::ClickChannel { channel, extend, extend_range, children_only } => vec![
                flag_text(*extend).to_owned(),
                flag_text(*extend_range).to_owned(),
                flag_text(*children_only).to_owned(),
                channel.clone(),
            ],
            Self::BoxSelectChannels { channels, extend, deselect } => vec![
                flag_text(*extend).to_owned(),
                flag_text(*deselect).to_owned(),
                channels.join(&LIST_SEPARATOR.to_string()),
            ],
            Self::SelectChannelKeys { channel, extend } | Self::ClickWholeCurve { curve: channel, extend } => {
                vec![flag_text(*extend).to_owned(), channel.clone()]
            }
            Self::FlipChannelSetting { channel, setting } => vec![setting.setting_name().to_owned(), channel.clone()],
            Self::PushDown { channel } => vec![channel.clone()],
            Self::ClickKeys { channel, frame, threshold_frames, extend, column } => vec![
                frame.to_string(),
                threshold_frames.to_string(),
                flag_text(*extend).to_owned(),
                flag_text(*column).to_owned(),
                channel.clone(),
            ],
            Self::SelectSideKeys { before, extend } | Self::SelectSideMarkers { before, extend } => {
                vec![flag_text(*before).to_owned(), flag_text(*extend).to_owned()]
            }
            Self::ClickCurvePoint { curve, frame, part, extend, column } => vec![
                frame.to_string(),
                part_text(*part).to_owned(),
                flag_text(*extend).to_owned(),
                flag_text(*column).to_owned(),
                curve.clone(),
            ],
            Self::ClickInsertKey { frame, channel_value, extend } => {
                vec![frame.to_string(), channel_value.to_string(), flag_text(*extend).to_owned()]
            }
            Self::SetGraphCursor { frame, cursor_value } => vec![frame.to_string(), cursor_value.to_string()],
            Self::DuplicateStrips { linked } => vec![flag_text(*linked).to_owned()],
            Self::DeselectAllKeys
            | Self::ApplyKeySlider
            | Self::CancelKeySlider
            | Self::AddDriverVariable
            | Self::UnassignStripSlot => Vec::new(),
            Self::SelectMarker { frame, extend, camera } => {
                let mut fields = vec![flag_text(*extend).to_owned(), flag_text(*camera).to_owned()];

                fields.extend(frame.map(|frame| frame.to_string()));

                fields
            }
            Self::BoxSelectMarkers { frames, extend, deselect } => vec![
                frames[0].to_string(),
                frames[1].to_string(),
                flag_text(*extend).to_owned(),
                flag_text(*deselect).to_owned(),
            ],
            Self::PickKeys { keys, extend, deselect } => {
                let joined: Vec<String> =
                    keys.iter().map(|pick| format!("{}{PAIR_SEPARATOR}{}", pick.channel, pick.frame)).collect();

                vec![
                    flag_text(*extend).to_owned(),
                    flag_text(*deselect).to_owned(),
                    joined.join(&LIST_SEPARATOR.to_string()),
                ]
            }
            Self::RemoveModifier { owner, index } => vec![owner.word().to_owned(), index.to_string()],
            Self::CopyModifiers { owner } | Self::PasteModifiers { owner } => vec![owner.word().to_owned()],
            Self::RemoveDriverVariable { index } => vec![index.to_string()],
            Self::BoxSelectKeys { first_channel, last_channel, frames, extend, deselect } => vec![
                frames[0].to_string(),
                frames[1].to_string(),
                flag_text(*extend).to_owned(),
                flag_text(*deselect).to_owned(),
                first_channel.clone(),
                last_channel.clone(),
            ],
            Self::BoxSelectCurvePoints { frames, values, extend, deselect } => vec![
                frames[0].to_string(),
                frames[1].to_string(),
                values[0].to_string(),
                values[1].to_string(),
                flag_text(*extend).to_owned(),
                flag_text(*deselect).to_owned(),
            ],
            Self::ClickStrip { strip, extend } => {
                let mut fields = vec![flag_text(*extend).to_owned()];

                if let Some(pick) = strip {
                    fields.push(strip_text(pick));
                }

                fields
            }
            Self::BoxSelectStrips { strips, extend, deselect } => {
                let joined: Vec<String> = strips.iter().map(strip_text).collect();

                vec![
                    flag_text(*extend).to_owned(),
                    flag_text(*deselect).to_owned(),
                    joined.join(&LIST_SEPARATOR.to_string()),
                ]
            }
            Self::StartDrag { target } => vec![target.word().to_owned()],
            Self::UpdateDrag { frames, values, precise } => {
                vec![frames.to_string(), values.to_string(), flag_text(*precise).to_owned()]
            }
            Self::FinishDrag { cancelled } => vec![flag_text(*cancelled).to_owned()],
        }
    }

    pub fn operator_id(&self) -> String {
        let mut id = format!("{COMMAND_PREFIX}{}", self.verb());

        for field in self.fields() {
            id.push(FIELD_SEPARATOR);
            id.push_str(&field);
        }

        id
    }

    pub fn is_command_id(id: &str) -> bool {
        leads_with(id, &[COMMAND_WORD], '.')
    }

    pub fn from_operator_id(id: &str) -> Result<Self, AnimationEditorsError> {
        let Some(rest) = words_after(id, &[COMMAND_WORD], '.') else {
            return Err(AnimationEditorsError::NotAnAnimationEditorCommand { id: id.to_owned() });
        };

        let mut pieces = rest.split(FIELD_SEPARATOR);
        let verb = pieces.next().unwrap_or_default();
        let fields: Vec<&str> = pieces.collect();
        let reader = FieldReader { verb, fields: &fields };

        reader.read_command()
    }
}

struct FieldReader<'id> {
    verb: &'id str,
    fields: &'id [&'id str],
}

impl FieldReader<'_> {
    fn text(&self, position: usize) -> Result<String, AnimationEditorsError> {
        self.fields
            .get(position)
            .map(|field| (*field).to_owned())
            .ok_or_else(|| AnimationEditorsError::MissingField { verb: self.verb.to_owned(), position })
    }

    fn flag(&self, position: usize) -> Result<bool, AnimationEditorsError> {
        Ok(self.text(position)? == "1")
    }

    fn number(&self, position: usize) -> Result<f32, AnimationEditorsError> {
        let text = self.text(position)?;

        text.parse::<f32>().map_err(|_| AnimationEditorsError::BadNumber { verb: self.verb.to_owned(), text })
    }

    fn frame(&self, position: usize) -> Result<i32, AnimationEditorsError> {
        let text = self.text(position)?;

        text.parse::<i32>().map_err(|_| AnimationEditorsError::BadNumber { verb: self.verb.to_owned(), text })
    }

    fn strip(&self, text: &str) -> Result<StripPick, AnimationEditorsError> {
        let Some((channel, index)) = text.rsplit_once(PAIR_SEPARATOR) else {
            return Err(AnimationEditorsError::MissingField { verb: self.verb.to_owned(), position: 1 });
        };

        let strip = index
            .parse::<usize>()
            .map_err(|_| AnimationEditorsError::BadNumber { verb: self.verb.to_owned(), text: index.to_owned() })?;

        Ok(StripPick { channel: channel.to_owned(), strip })
    }

    fn key_pick(&self, text: &str) -> Result<KeyPick, AnimationEditorsError> {
        let Some((channel, frame)) = text.rsplit_once(PAIR_SEPARATOR) else {
            return Err(AnimationEditorsError::MissingField { verb: self.verb.to_owned(), position: 2 });
        };

        let frame = frame
            .parse::<f32>()
            .map_err(|_| AnimationEditorsError::BadNumber { verb: self.verb.to_owned(), text: frame.to_owned() })?;

        Ok(KeyPick { channel: channel.to_owned(), frame })
    }

    fn owner(&self, position: usize) -> Result<ModifierOwner, AnimationEditorsError> {
        let word = self.text(position)?;

        ModifierOwner::of_word(&word)
            .ok_or(AnimationEditorsError::UnknownCommand { verb: format!("{} {word}", self.verb) })
    }

    fn index(&self, position: usize) -> Result<usize, AnimationEditorsError> {
        let text = self.text(position)?;

        text.parse::<usize>().map_err(|_| AnimationEditorsError::BadNumber { verb: self.verb.to_owned(), text })
    }

    fn part(&self, position: usize) -> Result<CurvePart, AnimationEditorsError> {
        match self.text(position)?.as_str() {
            "left_handle" => Ok(CurvePart::LeftHandle),
            "right_handle" => Ok(CurvePart::RightHandle),
            _ => Ok(CurvePart::Key),
        }
    }

    fn read_command(&self) -> Result<AnimationEditorCommand, AnimationEditorsError> {
        use AnimationEditorCommand as Command;

        let command = match self.verb {
            "click_channel" => Command::ClickChannel {
                extend: self.flag(0)?,
                extend_range: self.flag(1)?,
                children_only: self.flag(2)?,
                channel: self.text(3)?,
            },
            "box_select_channels" => {
                let listed = self.text(2)?;
                let channels =
                    listed.split(LIST_SEPARATOR).filter(|text| !text.is_empty()).map(str::to_owned).collect();

                Command::BoxSelectChannels { extend: self.flag(0)?, deselect: self.flag(1)?, channels }
            }
            "select_channel_keys" => Command::SelectChannelKeys { extend: self.flag(0)?, channel: self.text(1)? },
            "flip_channel_setting" => {
                let name = self.text(0)?;
                let setting = ChannelToggle::of_setting_name(&name)
                    .ok_or(AnimationEditorsError::UnknownCommand { verb: format!("{} {name}", self.verb) })?;

                Command::FlipChannelSetting { setting, channel: self.text(1)? }
            }
            "push_down" => Command::PushDown { channel: self.text(0)? },
            "click_keys" => Command::ClickKeys {
                frame: self.number(0)?,
                threshold_frames: self.number(1)?,
                extend: self.flag(2)?,
                column: self.flag(3)?,
                channel: self.text(4)?,
            },
            "select_side_keys" => Command::SelectSideKeys { before: self.flag(0)?, extend: self.flag(1)? },
            "click_curve_point" => Command::ClickCurvePoint {
                frame: self.number(0)?,
                part: self.part(1)?,
                extend: self.flag(2)?,
                column: self.flag(3)?,
                curve: self.text(4)?,
            },
            "click_whole_curve" => Command::ClickWholeCurve { extend: self.flag(0)?, curve: self.text(1)? },
            "click_insert_key" => Command::ClickInsertKey {
                frame: self.number(0)?,
                channel_value: self.number(1)?,
                extend: self.flag(2)?,
            },
            "set_graph_cursor" => Command::SetGraphCursor { frame: self.number(0)?, cursor_value: self.number(1)? },
            "duplicate_strips" => Command::DuplicateStrips { linked: self.flag(0)? },
            "deselect_all_keys" => Command::DeselectAllKeys,
            "box_select_keys" => Command::BoxSelectKeys {
                frames: [self.number(0)?, self.number(1)?],
                extend: self.flag(2)?,
                deselect: self.flag(3)?,
                first_channel: self.text(4)?,
                last_channel: self.text(5)?,
            },
            "box_select_curve_points" => Command::BoxSelectCurvePoints {
                frames: [self.number(0)?, self.number(1)?],
                values: [self.number(2)?, self.number(3)?],
                extend: self.flag(4)?,
                deselect: self.flag(5)?,
            },
            "click_strip" => {
                let strip = match self.fields.get(1) {
                    Some(text) => Some(self.strip(text)?),
                    None => None,
                };

                Command::ClickStrip { extend: self.flag(0)?, strip }
            }
            "box_select_strips" => {
                let listed = self.text(2)?;
                let strips = listed
                    .split(LIST_SEPARATOR)
                    .filter(|text| !text.is_empty())
                    .map(|text| self.strip(text))
                    .collect::<Result<Vec<_>, _>>()?;

                Command::BoxSelectStrips { extend: self.flag(0)?, deselect: self.flag(1)?, strips }
            }
            "start_drag" => Command::StartDrag { target: DragTarget::of_word(&self.text(0)?) },
            "update_drag" => {
                Command::UpdateDrag { frames: self.number(0)?, values: self.number(1)?, precise: self.flag(2)? }
            }
            "finish_drag" => Command::FinishDrag { cancelled: self.flag(0)? },
            "apply_key_slider" => Command::ApplyKeySlider,
            "cancel_key_slider" => Command::CancelKeySlider,
            "select_marker" => Command::SelectMarker {
                extend: self.flag(0)?,
                camera: self.flag(1)?,
                frame: match self.fields.get(2) {
                    Some(_) => Some(self.number(2)? as i32),
                    None => None,
                },
            },
            "select_side_markers" => Command::SelectSideMarkers { before: self.flag(0)?, extend: self.flag(1)? },
            "box_select_markers" => Command::BoxSelectMarkers {
                frames: [self.frame(0)?, self.frame(1)?],
                extend: self.flag(2)?,
                deselect: self.flag(3)?,
            },
            "pick_keys" => {
                let listed = self.text(2)?;
                let keys = listed
                    .split(LIST_SEPARATOR)
                    .filter(|text| !text.is_empty())
                    .map(|text| self.key_pick(text))
                    .collect::<Result<Vec<_>, _>>()?;

                Command::PickKeys { extend: self.flag(0)?, deselect: self.flag(1)?, keys }
            }
            "unassign_strip_slot" => Command::UnassignStripSlot,
            "remove_modifier" => Command::RemoveModifier { owner: self.owner(0)?, index: self.index(1)? },
            "copy_modifiers" => Command::CopyModifiers { owner: self.owner(0)? },
            "paste_modifiers" => Command::PasteModifiers { owner: self.owner(0)? },
            "add_driver_variable" => Command::AddDriverVariable,
            "remove_driver_variable" => Command::RemoveDriverVariable { index: self.index(0)? },
            other => return Err(AnimationEditorsError::UnknownCommand { verb: other.to_owned() }),
        };

        Ok(command)
    }
}
