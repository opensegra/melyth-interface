use crate::panels::header_menu::HeaderMenu;
use crate::viewport_chrome::chrome_mode::{ChromeMode, ChromeObjectKind};
use crate::viewport_chrome::melyth_header_menus::header_menus_of;
use crate::viewport_chrome::melyth_tool_tables::draws_stroke_shape;
use crate::viewport_chrome::suggested_steps::SuggestedSteps;
use crate::viewport_chrome::tool_slots::{ToolEntry, ToolGroup};
use crate::viewport_chrome::viewport_panels_snapshot::ViewportPanelsSnapshot;
use crate::viewport_chrome::viewport_shading::ViewportShading;

impl ViewportChromeSnapshot {
    pub fn active_tool_entry(&self) -> Option<&ToolEntry> {
        let title = self.active_tool.as_deref()?;

        self.tool_groups.iter().flat_map(|group| group.slots.iter()).find_map(|slot| slot.member_titled(title))
    }

    pub fn adopt_tool_facts(&mut self, facts: melyth_engine_session::tool_mode_facts::ToolModeFacts) {
        self.tool_groups =
            crate::viewport_chrome::melyth_tool_tables::tool_groups_of(self.mode, self.object_kind, facts);
    }

    pub fn active_tool_uses_brushes(&self) -> bool {
        self.active_tool_entry().is_some_and(|entry| entry.uses_brushes)
    }

    pub fn active_tool_draws_stroke_shape(&self) -> bool {
        self.mode == ChromeMode::PaintGreasePencil && self.active_tool.as_deref().is_some_and(draws_stroke_shape)
    }
}

pub const STUDIO_LIGHT_FIELD: &str = "studio_light";
pub const MATCAP_FIELD: &str = "matcap";
pub const WORLD_LIGHT_FIELD: &str = "lookdev_light";

pub fn shading_preview_field(shading: ViewportShading, light: Option<&str>, scene_world: bool) -> Option<&'static str> {
    match shading {
        ViewportShading::Solid => match light {
            Some("MATCAP") => Some(MATCAP_FIELD),
            Some("STUDIO") => Some(STUDIO_LIGHT_FIELD),
            _ => None,
        },
        ViewportShading::Material | ViewportShading::Rendered if !scene_world => Some(WORLD_LIGHT_FIELD),
        ViewportShading::Material | ViewportShading::Rendered | ViewportShading::Wireframe => None,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ViewportChromeSnapshot {
    pub mode: ChromeMode,
    pub available_modes: Vec<ChromeMode>,
    pub object_kind: Option<ChromeObjectKind>,
    pub active_tool: Option<String>,
    pub tool_groups: Vec<ToolGroup>,
    pub shading: ViewportShading,
    pub overlays_shown: bool,
    pub gizmos_shown: bool,
    pub xray_shown: bool,
    pub orthographic: bool,
    pub through_camera: bool,
    pub camera_locked: bool,
    pub navigation_shown: bool,
    pub view_info_lines: Vec<String>,
    pub header_menus: Vec<HeaderMenu>,
    pub menus_collapsed: bool,
    pub next_steps: SuggestedSteps,
    pub panels: ViewportPanelsSnapshot,
}

impl Default for ViewportChromeSnapshot {
    fn default() -> Self {
        Self::of_mode(ChromeMode::Object, None)
    }
}

impl ViewportChromeSnapshot {
    pub fn of_mode(mode: ChromeMode, object_kind: Option<ChromeObjectKind>) -> Self {
        Self {
            mode,
            available_modes: ChromeObjectKind::available_modes(object_kind),
            object_kind,
            active_tool: None,
            tool_groups: crate::viewport_chrome::melyth_tool_tables::tool_groups_of(
                mode,
                object_kind,
                melyth_engine_session::tool_mode_facts::ToolModeFacts::default(),
            ),
            shading: ViewportShading::Solid,
            overlays_shown: true,
            gizmos_shown: true,
            xray_shown: false,
            orthographic: false,
            through_camera: false,
            camera_locked: false,
            navigation_shown: true,
            view_info_lines: Vec::new(),
            header_menus: header_menus_of(mode, object_kind),
            menus_collapsed: false,
            next_steps: SuggestedSteps::default(),
            panels: ViewportPanelsSnapshot::default(),
        }
    }
}
