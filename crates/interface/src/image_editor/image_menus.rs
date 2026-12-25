use crate::image_editor::image_menu_effect::MenuContext;
use crate::image_editor::image_menu_item::ImageMenuItem;
use crate::image_editor::image_menu_table::{ImageMenuLine, ImageMenuName};
use crate::image_editor::menu_operations::{menu_item_listed, menu_item_state};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageMenuEntry {
    Item(ImageMenuItem),
    Submenu(ImageMenuName),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageMenuRow {
    pub entry: ImageMenuEntry,
    pub label: String,
    pub icon: Option<String>,
    pub enabled: bool,
    pub checked: Option<bool>,
    pub starts_group: bool,
    pub arrives: Option<String>,
    pub children: Vec<ImageMenuRow>,
}

impl ImageMenuRow {
    pub fn key(&self) -> String {
        match self.entry {
            ImageMenuEntry::Item(menu_item) => menu_item.key().to_owned(),
            ImageMenuEntry::Submenu(menu) => menu.popup_id(),
        }
    }

    pub fn item(&self) -> Option<ImageMenuItem> {
        match self.entry {
            ImageMenuEntry::Item(menu_item) => Some(menu_item),
            ImageMenuEntry::Submenu(_) => None,
        }
    }

    pub fn opens_menu(&self) -> bool {
        matches!(self.entry, ImageMenuEntry::Submenu(_))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageMenu {
    pub name: ImageMenuName,
    pub title: String,
    pub rows: Vec<ImageMenuRow>,
}

fn owned(text: Option<&str>) -> Option<String> {
    text.map(str::to_owned)
}

pub fn image_menu(name: ImageMenuName, context: &MenuContext<'_>) -> ImageMenu {
    let mut rows = Vec::new();
    let mut starts_group = false;

    for line in name.lines() {
        let row = match *line {
            ImageMenuLine::Separator => {
                starts_group = !rows.is_empty();

                continue;
            }
            ImageMenuLine::Submenu { menu, label, arrives, icon } => ImageMenuRow {
                entry: ImageMenuEntry::Submenu(menu),
                label: label.to_owned(),
                icon: owned(icon),
                enabled: arrives.is_none(),
                checked: None,
                starts_group,
                arrives: owned(arrives),
                children: image_menu(menu, context).rows,
            },
            ImageMenuLine::Item { item: menu_item, label, arrives, icon, toggle } => {
                if !menu_item_listed(menu_item, context) {
                    continue;
                }

                let state = menu_item_state(menu_item, context);

                ImageMenuRow {
                    entry: ImageMenuEntry::Item(menu_item),
                    label: label.to_owned(),
                    icon: owned(icon),
                    enabled: arrives.is_none() && state.enabled,
                    checked: toggle.then_some(state.on.unwrap_or(false)),
                    starts_group,
                    arrives: owned(arrives),
                    children: Vec::new(),
                }
            }
        };

        rows.push(row);
        starts_group = false;
    }

    ImageMenu { name, title: name.title().to_owned(), rows }
}
