use melyth_action_values::extensions::repository::{ExtensionRepository, RepositorySource};
use melyth_actions::actions_script::extension_action::ExtensionAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::active_extension_repository::ActiveExtensionRepository;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

use crate::panels::properties_content::ListContent;

pub const DIRECTORY_FIELD: &str = "UserExtensionRepo.directory";
pub const SOURCE_FIELD: &str = "UserExtensionRepo.source";

const REPOSITORY_OWNER: &str = "UserExtensionRepo.";
const ENABLED_CHECK: &str = "repository_enabled.";
const NAME: &str = "name";
const ENABLED: &str = "enabled";
const REMOTE_ICON: &str = "INTERNET";
const LOCAL_ICON: &str = "DISK_DRIVE";
const UNUSABLE_ICON: &str = "ERROR";
const USER_SOURCE: &str = "USER";
const SYSTEM_SOURCE: &str = "SYSTEM";

fn group_of(repository: &ExtensionRepository) -> u8 {
    match (repository.use_remote_url, repository.source) {
        (true, _) => 0,
        (false, RepositorySource::User) => 1,
        (false, RepositorySource::System) => 2,
    }
}

fn listed_order(repositories: &[ExtensionRepository]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..repositories.len()).collect();

    order.sort_by_cached_key(|index| {
        let repository = &repositories[*index];

        (group_of(repository), repository.name.to_lowercase())
    });

    order
}

fn is_unusable(repository: &ExtensionRepository) -> bool {
    let lacks_directory = repository.use_custom_directory && repository.custom_directory.is_empty();
    let lacks_url = repository.use_remote_url && repository.remote_url.is_empty();

    repository.enabled && (lacks_directory || lacks_url)
}

fn icon_of(repository: &ExtensionRepository) -> &'static str {
    match (is_unusable(repository), repository.use_remote_url) {
        (true, _) => UNUSABLE_ICON,
        (false, true) => REMOTE_ICON,
        (false, false) => LOCAL_ICON,
    }
}

pub fn repository_list(repositories: &[ExtensionRepository], active: Option<usize>) -> ListContent {
    let order = listed_order(repositories);

    ListContent {
        rows: order.iter().map(|index| repositories[*index].name.clone()).collect(),
        active: active.and_then(|active| order.iter().position(|index| *index == active)),
        arrival: None,
        checks: order.iter().map(|index| format!("{ENABLED_CHECK}{index}")).collect(),
        icons: order.iter().map(|index| icon_of(&repositories[*index]).to_owned()).collect(),
    }
}

fn source_identifier(source: RepositorySource) -> &'static str {
    match source {
        RepositorySource::User => USER_SOURCE,
        RepositorySource::System => SYSTEM_SOURCE,
    }
}

pub fn source_control() -> PropertyControl {
    let options = [(USER_SOURCE, "User"), (SYSTEM_SOURCE, "System")]
        .map(|(identifier, label)| ChoiceOption {
            identifier: identifier.to_owned(),
            label: label.to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .to_vec();

    PropertyControl::Choice { options, expanded: false }
}

pub fn repository_reads(active: Option<&ActiveExtensionRepository<'_>>) -> Vec<(String, ShownValue)> {
    let Some(ActiveExtensionRepository { repository, repositories, extensions_root, .. }) = active else {
        return Vec::new();
    };
    let text = |words: &str| ShownValue::Text(words.to_owned());
    let fields = [
        (NAME, text(&repository.name)),
        ("module", text(&repository.module)),
        ("remote_url", text(&repository.remote_url)),
        ("use_remote_url", ShownValue::Flag(repository.use_remote_url)),
        ("use_custom_directory", ShownValue::Flag(repository.use_custom_directory)),
        ("custom_directory", text(&repository.custom_directory)),
        ("directory", text(&repository.directory(extensions_root))),
        ("use_access_token", ShownValue::Flag(repository.use_access_token)),
        ("access_token", text(&repository.access_token)),
        ("use_sync_on_startup", ShownValue::Flag(repository.use_sync_on_startup)),
        ("use_cache", ShownValue::Flag(repository.cleans_files_after_install)),
        ("source", ShownValue::Choice(source_identifier(repository.source).to_owned())),
    ];
    let checks = repositories
        .iter()
        .enumerate()
        .map(|(index, listed)| (format!("{ENABLED_CHECK}{index}"), ShownValue::Flag(listed.enabled)));

    fields.into_iter().map(|(field, shown)| (format!("{REPOSITORY_OWNER}{field}"), shown)).chain(checks).collect()
}

fn set_field(index: usize, field: &str, shown: &ShownValue) -> Option<Action> {
    let text_of = |wanted: &str| match shown {
        ShownValue::Text(text) if field == wanted => Some(text.clone()),
        _ => None,
    };
    let flag_of = |wanted: &str| match shown {
        ShownValue::Flag(flag) if field == wanted => Some(*flag),
        _ => None,
    };
    let repository_source = match shown {
        ShownValue::Choice(chosen) if field == "source" => match chosen.as_str() {
            USER_SOURCE => Some(RepositorySource::User),
            SYSTEM_SOURCE => Some(RepositorySource::System),
            _ => None,
        },
        _ => None,
    };
    let edit = ExtensionAction::RepoSet {
        index,
        name: text_of(NAME).filter(|name| !name.is_empty()),
        module: text_of("module"),
        remote_url: text_of("remote_url"),
        use_custom_directory: flag_of("use_custom_directory"),
        custom_directory: text_of("custom_directory"),
        use_access_token: flag_of("use_access_token"),
        access_token: text_of("access_token"),
        use_sync_on_startup: flag_of("use_sync_on_startup"),
        cleans_files_after_install: flag_of("use_cache"),
        enabled: flag_of(ENABLED),
        repository_source,
    };

    Some(Action::Extension(edit))
}

pub fn repository_request(active: &ActiveExtensionRepository<'_>, path: &str, shown: &ShownValue) -> Option<Action> {
    if path == DIRECTORY_FIELD {
        return None;
    }
    if let Some(index) = path.strip_prefix(ENABLED_CHECK) {
        return set_field(index.parse().ok()?, ENABLED, shown);
    }

    set_field(active.index, path.strip_prefix(REPOSITORY_OWNER)?, shown)
}

pub fn repository_rename(repositories: &[ExtensionRepository], row: usize, shown: &ShownValue) -> Option<Action> {
    set_field(*listed_order(repositories).get(row)?, NAME, shown)
}

pub fn repository_row_action(repositories: &[ExtensionRepository], row: usize) -> Option<Action> {
    let index = *listed_order(repositories).get(row)?;

    Some(Action::Extension(ExtensionAction::RepoActivate { index }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repositories() -> Vec<ExtensionRepository> {
        vec![
            ExtensionRepository::local("System", "system", RepositorySource::System),
            ExtensionRepository::local("User Default", "user_default", RepositorySource::User),
            ExtensionRepository::remote("studio", "studio", ""),
            ExtensionRepository::remote("Assets", "assets", "https://example.com/"),
        ]
    }

    #[test]
    fn remote_repositories_come_first_and_each_group_is_sorted_by_name() {
        let listed = repository_list(&repositories(), Some(1));

        assert_eq!(listed.rows, ["Assets", "studio", "User Default", "System"]);
        assert_eq!(listed.active, Some(2));
        assert_eq!(listed.icons, [REMOTE_ICON, UNUSABLE_ICON, LOCAL_ICON, LOCAL_ICON]);
        assert_eq!(listed.checks[0], "repository_enabled.3");
    }

    #[test]
    fn a_row_names_the_stored_repository_it_shows() {
        let stored = repositories();

        assert_eq!(
            repository_row_action(&stored, 0),
            Some(Action::Extension(ExtensionAction::RepoActivate { index: 3 }))
        );
        assert_eq!(repository_row_action(&stored, 9), None);

        let Some(Action::Extension(ExtensionAction::RepoSet { index, name, module, .. })) =
            repository_rename(&stored, 3, &ShownValue::Text("Shared".to_owned()))
        else {
            panic!("the row renames a repository")
        };

        assert_eq!((index, name.as_deref(), module), (0, Some("Shared"), None));
    }

    #[test]
    fn a_field_changes_the_active_repository_and_the_shown_folder_is_read_only() {
        let stored = repositories();
        let active = ActiveExtensionRepository {
            index: 2,
            repository: &stored[2],
            repositories: &stored,
            extensions_root: "/extensions",
        };
        let Some(Action::Extension(ExtensionAction::RepoSet { index, cleans_files_after_install, enabled, .. })) =
            repository_request(&active, "UserExtensionRepo.use_cache", &ShownValue::Flag(true))
        else {
            panic!("the field changes a repository")
        };

        assert_eq!((index, cleans_files_after_install, enabled), (2, Some(true), None));
        assert_eq!(repository_request(&active, DIRECTORY_FIELD, &ShownValue::Text("/tmp".to_owned())), None);
    }
}
