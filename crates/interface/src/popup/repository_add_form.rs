use melyth_action_values::extensions::repository::RepositoryType;
use melyth_actions::actions_script::extension_action::ExtensionAction;

use crate::popup::form_rows::{FormButton, FormRow, FormSpec};
use crate::popup::popup_reply::PickedValue;

const DIALOG_TITLE: &str = "Add New Extension Repository";
const DIALOG_WIDTH_POINTS: f32 = 340.0;
const LOCAL_NAME: &str = "User Repository";
const URL_KEY: &str = "repository_add.remote_url";
const SYNC_KEY: &str = "repository_add.use_sync_on_startup";
const NAME_KEY: &str = "repository_add.name";
const FOLDER_KEY: &str = "repository_add.custom_directory";
const CANCEL_KEY: &str = "repository_add.cancel";
const CREATE_KEY: &str = "repository_add.create";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepositoryAddAnswer {
    Cancel,
    Create,
}

impl RepositoryAddAnswer {
    pub const ALL: [RepositoryAddAnswer; 2] = [Self::Cancel, Self::Create];

    pub fn control_id(self) -> &'static str {
        match self {
            Self::Cancel => CANCEL_KEY,
            Self::Create => CREATE_KEY,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Cancel => "Cancel",
            Self::Create => "Create",
        }
    }

    pub fn of_control(control_id: &str) -> Option<RepositoryAddAnswer> {
        Self::ALL.into_iter().find(|answer| answer.control_id() == control_id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepositoryDraft {
    kind: RepositoryType,
    name: String,
    remote_url: String,
    syncs_on_startup: bool,
    custom_folder: String,
}

fn text_field(key: &str, label: &str, text: &str, focused: bool) -> FormRow {
    FormRow::TextField {
        key: key.to_owned(),
        label: Some(label.to_owned()),
        text: text.to_owned(),
        placeholder: None,
        enabled: true,
        focused,
        submits: None,
    }
}

fn written(text: &str) -> Option<String> {
    let trimmed = text.trim();

    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

impl RepositoryDraft {
    pub fn of(kind: RepositoryType) -> Self {
        let name = if kind == RepositoryType::Local { LOCAL_NAME } else { "" };

        Self {
            kind,
            name: name.to_owned(),
            remote_url: String::new(),
            syncs_on_startup: false,
            custom_folder: String::new(),
        }
    }

    pub fn adopt(&mut self, control_id: &str, picked: &PickedValue) {
        match (control_id, picked) {
            (URL_KEY, PickedValue::Text(text)) => self.remote_url.clone_from(text),
            (NAME_KEY, PickedValue::Text(text)) => self.name.clone_from(text),
            (FOLDER_KEY, PickedValue::Text(text)) => self.custom_folder.clone_from(text),
            (SYNC_KEY, PickedValue::Flag(on)) => self.syncs_on_startup = *on,
            _ => {}
        }
    }

    pub fn refusal(&self) -> Option<&'static str> {
        let lacks_url = self.kind == RepositoryType::Remote && written(&self.remote_url).is_none();

        lacks_url.then_some("A remote repository needs a URL.")
    }

    pub fn action(&self) -> ExtensionAction {
        let is_remote = self.kind == RepositoryType::Remote;
        let custom_directory = written(&self.custom_folder);

        ExtensionAction::RepoAdd {
            name: if is_remote { None } else { written(&self.name) },
            remote_url: if is_remote { written(&self.remote_url) } else { None },
            repository_type: Some(self.kind),
            use_custom_directory: Some(custom_directory.is_some()),
            custom_directory,
            use_access_token: None,
            access_token: None,
            use_sync_on_startup: Some(is_remote && self.syncs_on_startup),
        }
    }

    pub fn form(&self) -> FormSpec {
        let mut rows = match self.kind {
            RepositoryType::Remote => vec![
                text_field(URL_KEY, "URL", &self.remote_url, true),
                FormRow::Toggle {
                    key: SYNC_KEY.to_owned(),
                    label: "Check for Updates on Startup".to_owned(),
                    on: self.syncs_on_startup,
                    enabled: true,
                    arrives: None,
                },
            ],
            RepositoryType::Local => vec![text_field(NAME_KEY, "Name", &self.name, true)],
        };
        let buttons = RepositoryAddAnswer::ALL.map(|answer| FormButton {
            key: answer.control_id().to_owned(),
            label: answer.label().to_owned(),
            enabled: true,
            default: answer == RepositoryAddAnswer::Create,
            closes: true,
            disabled_while: None,
        });

        rows.push(FormRow::Separator);
        rows.push(text_field(FOLDER_KEY, "Custom Directory", &self.custom_folder, false));
        rows.push(FormRow::Buttons { buttons: buttons.into() });

        FormSpec { title: Some(DIALOG_TITLE.to_owned()), rows, width_points: Some(DIALOG_WIDTH_POINTS) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_remote_repository_is_refused_until_it_has_a_url() {
        let mut draft = RepositoryDraft::of(RepositoryType::Remote);

        assert!(draft.refusal().is_some());

        draft.adopt(URL_KEY, &PickedValue::Text(" https://example.org/list.json ".to_owned()));
        draft.adopt(SYNC_KEY, &PickedValue::Flag(true));

        assert_eq!(draft.refusal(), None);

        let ExtensionAction::RepoAdd { name, remote_url, use_sync_on_startup, use_custom_directory, .. } =
            draft.action()
        else {
            panic!("the draft adds a repository");
        };

        assert_eq!(name, None);
        assert_eq!(remote_url.as_deref(), Some("https://example.org/list.json"));
        assert_eq!(use_sync_on_startup, Some(true));
        assert_eq!(use_custom_directory, Some(false));
    }

    #[test]
    fn a_local_repository_starts_with_a_name_and_takes_a_folder() {
        let mut draft = RepositoryDraft::of(RepositoryType::Local);

        draft.adopt(FOLDER_KEY, &PickedValue::Text("/work/extensions".to_owned()));

        let ExtensionAction::RepoAdd { name, remote_url, use_custom_directory, custom_directory, .. } = draft.action()
        else {
            panic!("the draft adds a repository");
        };

        assert_eq!(draft.refusal(), None);
        assert_eq!(name.as_deref(), Some(LOCAL_NAME));
        assert_eq!(remote_url, None);
        assert_eq!(use_custom_directory, Some(true));
        assert_eq!(custom_directory.as_deref(), Some("/work/extensions"));
    }
}
