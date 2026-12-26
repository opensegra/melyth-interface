use std::collections::HashMap;

use crate::viewport_chrome::default_tool::DefaultToolContext;

use super::InterfaceScreen;

use super::ToolKey;
use crate::screen::area_family::AreaFamily;
use crate::screen::screen_state::ScreenState;

const NO_MODE: &str = "";

impl InterfaceScreen {
    pub fn tool_context(&self) -> DefaultToolContext {
        self.tool_context
    }

    pub fn set_tool_context(&mut self, context: DefaultToolContext) -> bool {
        if self.tool_context == context {
            return false;
        }

        self.tool_context = context;
        self.forget_read_areas();

        true
    }

    pub fn forget_tools_of_an_earlier_project(&mut self, project_epoch: u64) {
        if self.tools_project_epoch == project_epoch {
            return;
        }

        self.tools_project_epoch = project_epoch;

        if !self.active_tool.is_empty() {
            self.active_tool.clear();
            self.forget_read_areas();
        }
    }

    pub fn active_tool(&self) -> Option<&str> {
        self.active_tool_of(self.focused_tool_family())
    }

    pub fn active_tool_of(&self, family: AreaFamily) -> Option<&str> {
        let chosen = self.active_tool.get(&self.tool_key(family)).map(String::as_str);

        if family.uses_mode_tools() {
            return chosen.or(Some(self.tool_context.default_tool_title()));
        }

        chosen
    }

    pub fn active_tools_of_shown_editors(&self) -> HashMap<AreaFamily, String> {
        let families: Vec<AreaFamily> = self
            .every_shown_area()
            .map(|area| area.region().family())
            .filter(|family| !family.belongs_to_window())
            .collect();

        families
            .into_iter()
            .filter_map(|family| self.active_tool_of(family).map(|title| (family, title.to_owned())))
            .collect()
    }

    pub fn set_active_tool(&mut self, title: Option<String>) -> bool {
        let family = self.focused_tool_family();
        let key = self.tool_key(family);

        if self.active_tool.get(&key).map(String::as_str) == title.as_deref() {
            return false;
        }

        match title {
            Some(title) => self.active_tool.insert(key, title),
            None => self.active_tool.remove(&key),
        };

        self.forget_read_areas();

        true
    }

    fn forget_read_areas(&mut self) {
        for area in self.screens.values_mut().flat_map(ScreenState::areas_mut) {
            area.read_revision = None;
        }
    }

    fn tool_key(&self, family: AreaFamily) -> ToolKey {
        let mode = if family.uses_mode_tools() { self.tool_context.identifier() } else { NO_MODE };

        ToolKey { workspace: self.shown.clone().unwrap_or_default(), family, mode }
    }

    pub fn focused_tool_family(&self) -> AreaFamily {
        let focused = self.focused_area.and_then(|id| self.every_shown_area().find(|area| area.id == id));
        let family = focused.map(|area| area.region().family()).filter(|family| !family.belongs_to_window());

        family.unwrap_or(AreaFamily::Viewport)
    }
}
