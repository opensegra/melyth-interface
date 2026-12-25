use melyth_foundation::names::name_words::words_after;

const CHANNEL_NAME_PREFIX: &str = "animation_editor.channel_name.";
const CURVE_MODIFIER_PREFIX: &str = "animation_editor.curve_modifier.";
const STRIP_MODIFIER_PREFIX: &str = "animation_editor.strip_modifier.";
const VARIABLE_PREFIX: &str = "animation_editor.driver_variable.";
const TARGET_PREFIX: &str = "animation_editor.driver_target.";
const EDITOR_WORD: &str = "animation_editor";
const CHANNEL_NAME_WORD: &str = "channel_name";
const CURVE_MODIFIER_WORD: &str = "curve_modifier";
const STRIP_MODIFIER_WORD: &str = "strip_modifier";
const VARIABLE_WORD: &str = "driver_variable";
const TARGET_WORD: &str = "driver_target";
const MUTED_FIELD: &str = "muted";
const KIND_FIELD: &str = "kind";
const NAME_FIELD: &str = "name";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModifierOwner {
    Curve,
    Strip,
}

impl ModifierOwner {
    fn prefix(self) -> &'static str {
        match self {
            Self::Curve => CURVE_MODIFIER_PREFIX,
            Self::Strip => STRIP_MODIFIER_PREFIX,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Self::Curve => "curve",
            Self::Strip => "strip",
        }
    }

    pub fn of_word(word: &str) -> Option<Self> {
        match word {
            "curve" => Some(Self::Curve),
            "strip" => Some(Self::Strip),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModifierSetting {
    Muted,
    Kind { field: String, element: Option<usize> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriverTargetSetting {
    BlockKind,
    Owner,
    Bone,
    Path,
    Channel,
    RotationMode,
    Space,
    Context,
    UseFallback,
    Fallback,
}

impl DriverTargetSetting {
    const ALL: [(DriverTargetSetting, &'static str); 10] = [
        (Self::BlockKind, "block_kind"),
        (Self::Owner, "owner"),
        (Self::Bone, "bone"),
        (Self::Path, "path"),
        (Self::Channel, "channel"),
        (Self::RotationMode, "rotation_mode"),
        (Self::Space, "space"),
        (Self::Context, "context"),
        (Self::UseFallback, "use_fallback"),
        (Self::Fallback, "fallback"),
    ];

    pub fn word(self) -> &'static str {
        Self::ALL.iter().find(|(setting, _)| *setting == self).map_or("", |(_, word)| word)
    }

    fn of_word(word: &str) -> Option<Self> {
        Self::ALL.iter().find(|(_, known)| *known == word).map(|(setting, _)| *setting)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldPath {
    ChannelName { channel: String },
    Modifier { owner: ModifierOwner, index: usize, setting: ModifierSetting },
    VariableName { index: usize },
    VariableKind { index: usize },
    Target { variable: usize, target: usize, setting: DriverTargetSetting },
}

impl FieldPath {
    pub fn path(&self) -> String {
        match self {
            Self::ChannelName { channel } => format!("{CHANNEL_NAME_PREFIX}{channel}"),
            Self::Modifier { owner, index, setting: ModifierSetting::Muted } => {
                format!("{}{index}.{MUTED_FIELD}", owner.prefix())
            }
            Self::Modifier { owner, index, setting: ModifierSetting::Kind { field, element: None } } => {
                format!("{}{index}.{KIND_FIELD}.{field}", owner.prefix())
            }
            Self::Modifier { owner, index, setting: ModifierSetting::Kind { field, element: Some(element) } } => {
                format!("{}{index}.{KIND_FIELD}.{field}.{element}", owner.prefix())
            }
            Self::VariableName { index } => format!("{VARIABLE_PREFIX}{index}.{NAME_FIELD}"),
            Self::VariableKind { index } => format!("{VARIABLE_PREFIX}{index}.{KIND_FIELD}"),
            Self::Target { variable, target, setting } => {
                format!("{TARGET_PREFIX}{variable}.{target}.{}", setting.word())
            }
        }
    }

    pub fn of_path(path: &str) -> Option<Self> {
        let (family, rest) = words_after(path, &[EDITOR_WORD], '.')?.split_once('.')?;

        match family {
            CHANNEL_NAME_WORD => return Some(Self::ChannelName { channel: rest.to_owned() }),
            CURVE_MODIFIER_WORD => return modifier_path_of(ModifierOwner::Curve, rest),
            STRIP_MODIFIER_WORD => return modifier_path_of(ModifierOwner::Strip, rest),
            VARIABLE_WORD => {
                let (index, field) = rest.split_once('.')?;
                let index = index.parse().ok()?;

                return match field {
                    NAME_FIELD => Some(Self::VariableName { index }),
                    KIND_FIELD => Some(Self::VariableKind { index }),
                    _ => None,
                };
            }
            TARGET_WORD => {}
            _ => return None,
        }

        let mut words = rest.split('.');
        let variable = words.next()?.parse().ok()?;
        let target = words.next()?.parse().ok()?;
        let setting = DriverTargetSetting::of_word(words.next()?)?;

        Some(Self::Target { variable, target, setting })
    }
}

fn modifier_path_of(owner: ModifierOwner, rest: &str) -> Option<FieldPath> {
    let mut words = rest.split('.');
    let index = words.next()?.parse().ok()?;
    let setting = match words.next()? {
        MUTED_FIELD => ModifierSetting::Muted,
        KIND_FIELD => {
            let field = words.next()?.to_owned();
            let element = match words.next() {
                Some(element) => Some(element.parse().ok()?),
                None => None,
            };

            ModifierSetting::Kind { field, element }
        }
        _ => return None,
    };

    Some(FieldPath::Modifier { owner, index, setting })
}
