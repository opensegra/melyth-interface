use melyth_hosting::part_hosts::part_host_factory::part_host_of;
use melyth_hosting::part_hosts::properties_host::properties_editor_of_mut;
use melyth_hosting::part_hosts::viewport_host::viewport_chrome_of_mut;
use melyth_interface::animation_editors::animation_editors_region::AnimationEditorsRegion;
use melyth_interface::animation_editors::animation_popover_kind::AnimationPopover;
use melyth_interface::animation_editors::animation_sidebar_tab::AnimationSidebarTab;
use melyth_interface::layout::region_frame::RegionType;
use melyth_interface::media_editors::media_popover_kind::MediaPopover;
use melyth_interface::node_editor::node_sidebar_tab::SidebarTab;
use melyth_interface::popup::hosted_key::HostedKey;
use melyth_interface::popup::popup_identity::PopupIdentity;
use melyth_interface::screen::melyth_popup_hosted::hosted_popover_spec;
use melyth_interface::screen::melyth_screen_refresh::editor_area_key;
use melyth_interface::screen::part_regions::node_editor_part::AnimatedNodeEditor;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::viewport_chrome::viewport_popup_kind::ViewportPopup;
use melyth_screen_values::workspace::Workspace;
use serde_json::Value;

use super::InterfaceSession;
use super::twin_digest::TwinSetUpRefusal;

const SPACE_DATA_PREFIX: &str = "space_data.";
const DEFAULT_WORKSPACE: &str = "layout";

fn shown_sidebar_tab(area: &mut ScreenArea, tab: &str) -> bool {
    if let Some(chrome) = viewport_chrome_of_mut(area) {
        return chrome.show_sidebar_tab(tab);
    }

    if let Some(animation) = area.typed_region_mut::<AnimationEditorsRegion>() {
        let Some(animation_tab) = AnimationSidebarTab::of_title(tab) else { return false };

        animation.set_sidebar_tab(animation_tab);

        return animation.sidebar_tab() == Some(animation_tab);
    }

    let Some(node_tab) = SidebarTab::of_title(tab) else { return false };
    let Some(animated) = area.typed_region_mut::<AnimatedNodeEditor>() else { return false };

    animated.region.set_sidebar_tab(node_tab);

    animated.region.sidebar_tab() == node_tab
}

fn text_of<'a>(fields: &'a Value, key: &str) -> Option<&'a str> {
    fields.get(key).and_then(Value::as_str)
}

impl InterfaceSession {
    fn open_named_panel(&mut self, panel: &str, area: Option<i64>) -> bool {
        let bounds = self.entry.screen.bounds();
        let shown_area =
            area.and_then(|area_id| self.entry.screen.every_shown_area().find(|shown| shown.id == area_id));
        let anchor = shown_area.map(|shown| shown.content).unwrap_or(bounds);

        if let Some(popup) = ViewportPopup::every().find(|popup| popup.popup_id() == panel) {
            let view = shown_area.and_then(|shown| shown.bound_view);
            let spec = hosted_popover_spec(HostedKey::Viewport { view, popup }, anchor, bounds);

            if self.popups.open(spec, &mut self.atlas).is_ok() {
                self.pumped_hosted_popups();

                return true;
            }
        }

        if let Some(popover) = MediaPopover::of_panel(panel) {
            let workspace = self.shown_workspace().unwrap_or_else(|| DEFAULT_WORKSPACE.to_owned());
            let area_key = editor_area_key(&workspace, area.unwrap_or_default());
            let spec = hosted_popover_spec(HostedKey::Media { popover, area_key }, anchor, bounds);

            if self.popups.open(spec, &mut self.atlas).is_ok() {
                self.pumped_hosted_popups();

                return true;
            }
        }

        if let Some(popover) = AnimationPopover::ALL.into_iter().find(|popover| popover.panel_id() == panel) {
            let workspace = self.shown_workspace().unwrap_or_else(|| DEFAULT_WORKSPACE.to_owned());
            let area_key = editor_area_key(&workspace, area.unwrap_or_default());
            let spec =
                hosted_popover_spec(HostedKey::Animation { popover, area_key, search_focused: false }, anchor, bounds);

            if self.popups.open(spec, &mut self.atlas).is_ok() {
                self.pumped_hosted_popups();

                return true;
            }
        }

        if let Some(screen_area) = shown_area
            && let Some(spec) = part_host_of(screen_area.part()).popup_spec(
                &*self.melyth.engine.published_snapshot(),
                screen_area,
                &PopupIdentity::Recorded { id: panel.to_owned() },
                anchor,
                bounds,
            )
            && self.popups.open(spec, &mut self.atlas).is_ok()
        {
            return true;
        }

        self.open_named_menu(panel, area)
    }

    pub fn ran_twin_step(&mut self, step: &Value) -> Result<(), TwinSetUpRefusal> {
        let operator = text_of(step, "op").unwrap_or_default().to_owned();
        let space = text_of(step, "space").unwrap_or("VIEW_3D").to_owned();
        let props = step.get("props").cloned().unwrap_or(Value::Null);
        let property = |key: &str| {
            text_of(&props, key)
                .map(str::to_owned)
                .ok_or_else(|| TwinSetUpRefusal::StepWithout { operator: operator.clone(), property: key.to_owned() })
        };

        match operator.as_str() {
            "wm.context_toggle" => {
                let path = property("data_path")?;
                let flag = path.strip_prefix(SPACE_DATA_PREFIX).unwrap_or(&path);
                let region = RegionType::parse_show_flag(flag)
                    .ok_or_else(|| TwinSetUpRefusal::NoSuchRegion { space: space.clone(), region: flag.to_owned() })?;
                let area =
                    self.largest_area_of(&space).ok_or(TwinSetUpRefusal::NoAreaToChange { space: space.clone() })?;

                if !self.entry.screen.toggle_area_region(area, region) {
                    return Err(TwinSetUpRefusal::NoSuchRegion { space, region: region.reference_name().to_owned() });
                }
            }
            "wm.context_set_enum" if props.get("data_path").and_then(Value::as_str) == Some("space_data.context") => {
                let tab = property("value")?.to_lowercase();
                let area =
                    self.largest_area_of(&space).ok_or(TwinSetUpRefusal::NoAreaToChange { space: space.clone() })?;
                let chosen =
                    self.entry.screen.area_mut(area).and_then(properties_editor_of_mut).is_some_and(|editor| {
                        editor.request_tab(&tab);

                        true
                    });

                if !chosen {
                    return Err(TwinSetUpRefusal::NoSuchTab { space, tab });
                }
            }
            "wm.context_set_string"
                if props.get("data_path").and_then(Value::as_str) == Some("region.active_panel_category") =>
            {
                let tab = property("value")?;
                let area =
                    self.largest_area_of(&space).ok_or(TwinSetUpRefusal::NoAreaToChange { space: space.clone() })?;
                let chosen =
                    self.entry.screen.area_mut(area).is_some_and(|editor_area| shown_sidebar_tab(editor_area, &tab));

                if !chosen {
                    return Err(TwinSetUpRefusal::NoSuchTab { space, tab });
                }
            }
            "wm.context_set_id" if props.get("data_path").and_then(Value::as_str) == Some("window.workspace") => {
                let title = property("value")?;
                let id = Workspace::blender()
                    .iter()
                    .find(|known| known.title == title)
                    .map(|known| known.id.clone())
                    .ok_or_else(|| TwinSetUpRefusal::NoSuchWorkspace { workspace: title.clone() })?;

                self.closed_popups();

                if !self.shown_screen_again(&id) {
                    return Err(TwinSetUpRefusal::NoSuchWorkspace { workspace: title });
                }
            }
            "wm.call_menu" | "wm.call_menu_pie" => {
                let menu = property("name")?;
                let area = self.largest_area_of(&space);

                if !self.open_named_menu(&menu, area) {
                    return Err(TwinSetUpRefusal::NoSuchMenu { menu });
                }
            }
            "wm.call_panel" => {
                let panel = property("name")?;
                let area = self.largest_area_of(&space);

                if !self.open_named_panel(&panel, area) {
                    return Err(TwinSetUpRefusal::NoSuchMenu { menu: panel });
                }
            }
            _ => return Err(TwinSetUpRefusal::UnknownStep { operator }),
        }

        self.refreshed_areas();

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use melyth_interface::node_editor::node_editor_snapshot::NodeEditorKind;
    use melyth_interface::screen::screen_area_tree::{ScreenAreaFrame, ScreenEditor};
    use melyth_interface_draw::point_rect::PointRect;

    use super::*;

    const AREA: PointRect = PointRect { x: 0.0, y: 0.0, width: 800.0, height: 600.0 };

    fn node_area(kind: NodeEditorKind) -> ScreenArea {
        let placed =
            ScreenAreaFrame { id: 1, editor: ScreenEditor::Nodes { kind }, rect: AREA, meets_window_top: false };

        ScreenArea::new(&placed, 2.0, "shading")
    }

    fn node_tab(area: &mut ScreenArea) -> Option<SidebarTab> {
        area.typed_region_mut::<AnimatedNodeEditor>().map(|animated| animated.region.sidebar_tab())
    }

    #[test]
    fn a_node_editor_sidebar_tab_is_chosen_by_its_category_title() {
        let mut area = node_area(NodeEditorKind::Shader);

        assert!(shown_sidebar_tab(&mut area, "View"));
        assert_eq!(node_tab(&mut area), Some(SidebarTab::View));
    }

    #[test]
    fn a_node_editor_refuses_a_tab_it_does_not_show_or_does_not_have() {
        let mut area = node_area(NodeEditorKind::Shader);

        assert!(!shown_sidebar_tab(&mut area, "Options"), "only the compositor shows Options");
        assert!(!shown_sidebar_tab(&mut area, "Item"), "the node editor has no Item tab");
        assert_eq!(node_tab(&mut area), Some(SidebarTab::Node));
    }
}
