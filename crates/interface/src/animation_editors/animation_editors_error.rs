use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnimationEditorsError {
    NotAnAnimationEditorCommand { id: String },
    UnknownCommand { verb: String },
    MissingField { verb: String, position: usize },
    BadNumber { verb: String, text: String },
}

impl AnimationEditorsError {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::NotAnAnimationEditorCommand { .. } => "not_an_animation_editor_command",
            Self::UnknownCommand { .. } => "unknown_animation_editor_command",
            Self::MissingField { .. } => "missing_command_field",
            Self::BadNumber { .. } => "bad_command_number",
        }
    }
}

impl fmt::Display for AnimationEditorsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAnAnimationEditorCommand { id } => {
                write!(formatter, "\"{id}\" is not an animation editor command. Send one the region made")
            }
            Self::UnknownCommand { verb } => {
                write!(formatter, "the animation editors have no command \"{verb}\". Send one the region made")
            }
            Self::MissingField { verb, position } => {
                write!(formatter, "the \"{verb}\" command lacks field {position}. Send the command the region made")
            }
            Self::BadNumber { verb, text } => {
                write!(formatter, "the \"{verb}\" command holds \"{text}\" where a number belongs. Send a number")
            }
        }
    }
}

impl std::error::Error for AnimationEditorsError {}
