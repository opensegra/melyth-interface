use melyth_action_values::extensions::repository::{ExtensionRepository, RepositorySource};
use melyth_actions::actions_script::extension_action::ExtensionAction;
use melyth_actions::operator_names::shell_operator_confirmations::ShellOperatorConfirmation;
use melyth_engine::extension_core::extension_registry::ExtensionRegistry;

const REMOVE_LABEL: &str = "Remove Repository";
const REMOVE_WITH_FILES_LABEL: &str = "Remove Repository & Files";

#[derive(Clone, Debug, PartialEq, Eq)]
enum RepositoryFiles {
    Kept,
    KeptInCustomFolder(String),
    Removed(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepositoryRemoval {
    index: usize,
    name: String,
    files: RepositoryFiles,
}

fn names_one_folder(module: &str) -> bool {
    !module.is_empty() && module.chars().all(|character| character.is_ascii_alphanumeric() || character == '_')
}

fn files_of(repository: &ExtensionRepository, extensions_root: &str) -> RepositoryFiles {
    let folder = repository.directory(extensions_root);
    let belongs_to_system = !repository.use_remote_url && repository.source == RepositorySource::System;

    if repository.use_custom_directory && !repository.custom_directory.is_empty() {
        return RepositoryFiles::KeptInCustomFolder(folder);
    }
    if belongs_to_system || extensions_root.is_empty() || !names_one_folder(&repository.module) {
        return RepositoryFiles::Kept;
    }

    RepositoryFiles::Removed(folder)
}

impl RepositoryRemoval {
    pub fn of_active(registry: &ExtensionRegistry, wants_files_removed: bool) -> Option<Self> {
        let index = registry.preferences.active_repository;
        let repository = registry.preferences.repositories.get(index)?;
        let files =
            if wants_files_removed { files_of(repository, &registry.extensions_root) } else { RepositoryFiles::Kept };

        Some(Self { index, name: repository.name.clone(), files })
    }

    pub fn confirmation(&self) -> ShellOperatorConfirmation {
        let (message, action) = match &self.files {
            RepositoryFiles::Kept => ("Remove, keeping local files.".to_owned(), REMOVE_LABEL),
            RepositoryFiles::KeptInCustomFolder(folder) => {
                (format!("Remove, keeping the files in its custom folder \"{folder}\"."), REMOVE_LABEL)
            }
            RepositoryFiles::Removed(folder) => (format!("Remove all files in \"{folder}\"."), REMOVE_WITH_FILES_LABEL),
        };

        ShellOperatorConfirmation {
            prompt: format!("Remove \"{}\"?", self.name),
            message: Some(message),
            action: action.to_owned(),
        }
    }

    pub fn action(&self) -> ExtensionAction {
        ExtensionAction::RepoRemove {
            index: Some(self.index),
            remove_files: Some(matches!(self.files, RepositoryFiles::Removed(_))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOT: &str = "/extensions";

    fn repository() -> ExtensionRepository {
        ExtensionRepository::local("Mine", "mine", RepositorySource::User)
    }

    #[test]
    fn only_the_repository_s_own_folder_is_removed() {
        assert_eq!(files_of(&repository(), ROOT), RepositoryFiles::Removed("/extensions/mine".to_owned()));
    }

    #[test]
    fn a_custom_folder_is_never_removed() {
        let custom = ExtensionRepository {
            use_custom_directory: true,
            custom_directory: "/home/person".to_owned(),
            ..repository()
        };

        assert_eq!(files_of(&custom, ROOT), RepositoryFiles::KeptInCustomFolder("/home/person".to_owned()));
    }

    #[test]
    fn system_files_and_folders_without_a_plain_name_are_kept() {
        let system = ExtensionRepository::local("System", "system", RepositorySource::System);

        assert_eq!(files_of(&system, ROOT), RepositoryFiles::Kept);

        for module in ["", "..", "a/b"] {
            let unnamed = ExtensionRepository { module: module.to_owned(), ..repository() };

            assert_eq!(files_of(&unnamed, ROOT), RepositoryFiles::Kept, "{module}");
        }
    }

    #[test]
    fn the_prompt_and_the_action_agree_about_the_files() {
        let removal = |files| RepositoryRemoval { index: 2, name: "Mine".to_owned(), files };
        let kept = removal(RepositoryFiles::Kept);
        let removed = removal(RepositoryFiles::Removed("/extensions/mine".to_owned()));

        assert_eq!(kept.confirmation().action, REMOVE_LABEL);
        assert_eq!(kept.action(), ExtensionAction::RepoRemove { index: Some(2), remove_files: Some(false) });
        assert_eq!(removed.confirmation().action, REMOVE_WITH_FILES_LABEL);
        assert_eq!(removed.action(), ExtensionAction::RepoRemove { index: Some(2), remove_files: Some(true) });
    }
}
