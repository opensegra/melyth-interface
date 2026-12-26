use super::*;
use std::path::PathBuf;

use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_action_values::rigging::startup_templates::BundledStartupTemplate;
use melyth_hosting::ffi_screen::project_files::{
    ProjectSave, saved_incremental, saved_project, saved_startup_file, started_installed_template, started_project_from,
};

const GENERAL_TEMPLATE: &str = "no_app_template";
const SCULPTING_TEMPLATE: &str = "sculpting";

impl InterfaceSession {
    pub(super) fn ran_project_operator(&mut self, operation: &PressedOperation) -> Option<bool> {
        let PressedOperation::Operator { operator, choice } = operation else { return None };

        let ran = match *operator {
            OperatorId::WM_SAVE_MAINFILE if choice.names(ChoiceWord::Incremental) => {
                let save = saved_incremental(&mut self.melyth);

                self.noted_project_save(save)
            }
            OperatorId::WM_SAVE_MAINFILE => {
                let save = saved_project(&mut self.melyth);

                self.noted_project_save(save)
            }
            OperatorId::WM_SAVE_AS_MAINFILE if choice.names(ChoiceWord::Copy) => {
                self.asked_file_select(FileSelectOperation::SaveProjectCopy);

                true
            }
            OperatorId::WM_SAVE_HOMEFILE => {
                self.startup_file().is_some_and(|path| saved_startup_file(&mut self.melyth, path))
            }
            OperatorId::WM_READ_HOMEFILE => self.started_project(choice),
            OperatorId::WM_READ_FACTORY_SETTINGS => self.loaded_factory_settings(choice),
            OperatorId::WM_OPEN_MAINFILE => self.opened_recent_project(choice.free_text()?),
            _ => return None,
        };

        if ran {
            self.refreshed_areas();
        }

        Some(ran)
    }

    fn started_project(&mut self, choice: &OperatorChoice) -> bool {
        let template = choice.text();
        let installed = self.melyth.engine.installed_app_templates();

        if installed.iter().any(|found| found.folder_name == template) {
            return started_installed_template(&mut self.melyth, template);
        }

        match template.as_str() {
            "" | GENERAL_TEMPLATE => {
                let startup = self.startup_file().filter(|path| path.exists());

                started_project_from(&mut self.melyth, startup, None)
            }
            SCULPTING_TEMPLATE => started_project_from(&mut self.melyth, None, Some(BundledStartupTemplate::Sculpting)),
            _ => false,
        }
    }

    fn loaded_factory_settings(&mut self, choice: &OperatorChoice) -> bool {
        self.loaded_factory_preferences_of(choice);

        started_project_from(&mut self.melyth, None, None)
    }

    fn opened_recent_project(&mut self, path: &str) -> bool {
        let opened = opened_project_file(&mut self.melyth, PathBuf::from(path));

        if opened {
            self.noted_recent_file(path);
        }

        opened
    }

    fn noted_project_save(&mut self, save: ProjectSave) -> bool {
        match save {
            ProjectSave::Saved(path) => {
                self.noted_recent_file(&path.display().to_string());

                true
            }
            ProjectSave::AskedWhere => true,
            ProjectSave::Failed => false,
        }
    }

    pub(super) fn noted_recent_file(&mut self, path: &str) {
        self.user_state.record_recent_file(path);
        self.wrote_user_state();
    }

    pub(super) fn wrote_user_state(&self) {
        if self.keeps_user_files() {
            let _ = write_default_user_state(&self.user_state);
        }
    }
}
