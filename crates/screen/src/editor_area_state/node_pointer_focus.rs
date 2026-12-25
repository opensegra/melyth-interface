use std::collections::BTreeMap;

use melyth_action_values::screen_rect::ScreenPoint;
use melyth_screen_values::screen_layout::other_editor::OtherEditor;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct NodePointerFocus {
    focused_area: Option<String>,
    hovered_area: Option<String>,
    focused_editor: Option<OtherEditor>,
    pointers: BTreeMap<String, ScreenPoint>,
}

impl NodePointerFocus {
    pub fn focused_area(&self) -> Option<&str> {
        self.focused_area.as_deref()
    }

    pub fn hovered_area(&self) -> Option<&str> {
        self.hovered_area.as_deref()
    }

    pub fn focus(&mut self, area: &str, editor: OtherEditor) {
        self.focused_area = Some(area.to_owned());
        self.focused_editor = Some(editor);
    }

    pub fn track_pointer(&mut self, tree_point: Option<ScreenPoint>, area: &str) {
        match tree_point {
            Some(point) => {
                self.pointers.insert(area.to_owned(), point);
                self.hovered_area = Some(area.to_owned());
            }
            None => {
                self.pointers.remove(area);

                if self.hovered_area.as_deref() == Some(area) {
                    self.hovered_area = None;
                }
            }
        }
    }

    pub fn pointer(&self, area: &str) -> Option<ScreenPoint> {
        self.pointers.get(area).copied()
    }
}
