use melyth_engine_session::view_gizmo_handles::GizmoModes;
use melyth_engine_session::view_gizmo_settings::{ShownTransformGizmo, ViewGizmos};

#[derive(Clone, Copy, Debug, Default)]
pub struct GizmoControl {
    tool: Option<GizmoModes>,
    cage: bool,
    settings: ViewGizmos,
}

impl GizmoControl {
    pub fn set_tool(&mut self, tool: Option<GizmoModes>) {
        self.tool = tool;
        self.cage = false;
    }

    pub fn set_cage(&mut self) {
        self.tool = None;
        self.cage = true;
    }

    pub fn shows_cage(&self) -> bool {
        self.cage && self.settings.shown && self.settings.tool
    }

    pub fn settings(&self) -> ViewGizmos {
        self.settings
    }

    pub fn set_settings(&mut self, settings: ViewGizmos) {
        self.settings = settings;
    }

    pub fn shown(&self) -> Option<ShownTransformGizmo> {
        if self.cage {
            return None;
        }

        self.settings.transform_gizmo(self.tool)
    }
}
