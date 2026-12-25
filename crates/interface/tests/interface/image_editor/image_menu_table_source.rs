use melyth_interface::image_editor::image_area_settings::ImageAreaSettings;
use melyth_interface::image_editor::image_editor_snapshot::ImageEditorSnapshot;
use melyth_interface::image_editor::image_menu_effect::{MenuContext, MenuEffect};
use melyth_interface::image_editor::image_menu_item::ImageMenuItem;
use melyth_interface::image_editor::image_menu_table::{ImageMenuLine, ImageMenuName};
use melyth_interface::image_editor::image_menus::image_menu;
use melyth_interface::image_editor::menu_operations::menu_effect;

const RECORDED_MENUS: &str = include_str!("../../../data/interface/image_editor/image_menus.tsv");

fn line_of(line: &ImageMenuLine) -> Vec<String> {
    let optional = |text: Option<&str>| text.unwrap_or_default().to_owned();

    match *line {
        ImageMenuLine::Separator => vec!["separator".to_owned()],
        ImageMenuLine::Item { item: menu_item, label, arrives, icon, toggle } => {
            let kind = if toggle { "toggle" } else { "op" };

            vec![kind.to_owned(), menu_item.key().to_owned(), label.to_owned(), optional(arrives), optional(icon)]
        }
        ImageMenuLine::Submenu { menu, label, arrives, icon } => {
            vec!["sub".to_owned(), menu.id().to_owned(), label.to_owned(), optional(arrives), optional(icon)]
        }
    }
}

fn padded(fields: &[&str]) -> Vec<String> {
    if fields == ["separator"] {
        return vec!["separator".to_owned()];
    }

    (0..5).map(|column| fields.get(column).copied().unwrap_or_default().to_owned()).collect()
}

#[test]
fn the_typed_menu_table_holds_every_recorded_menu_row() {
    let mut recorded: Vec<(String, String, Vec<Vec<String>>)> = Vec::new();

    for line in RECORDED_MENUS.lines().filter(|line| !line.trim().is_empty()) {
        let fields: Vec<&str> = line.split('\t').collect();

        match (fields.first().copied(), recorded.last_mut()) {
            (Some("menu"), _) => recorded.push((fields[1].to_owned(), fields[2].to_owned(), Vec::new())),
            (_, Some((_, _, rows))) => rows.push(padded(&fields)),
            (_, None) => panic!("a row before the first menu: {line}"),
        }
    }

    assert_eq!(recorded.len(), ImageMenuName::ALL.len());

    for ((id, title, rows), menu) in recorded.iter().zip(ImageMenuName::ALL) {
        assert_eq!((menu.id(), menu.title()), (id.as_str(), title.as_str()));
        assert_eq!(menu.lines().iter().map(line_of).collect::<Vec<_>>(), *rows, "{id}");
    }
}

#[test]
fn rows_without_a_performer_are_shown_disabled_with_the_issue_they_arrive_in_and_press_nothing() {
    let snapshot = ImageEditorSnapshot::default();
    let settings = ImageAreaSettings::default();
    let context = MenuContext { snapshot: &snapshot, settings: &settings, image_size_pixels: [0.0, 0.0], area_key: "" };
    let arriving = [
        (ImageMenuName::InfoMtArea, ImageMenuItem::ScreenRegionQuadview, "#2300"),
        (ImageMenuName::ImageMtImage, ImageMenuItem::ImageExternalEdit, "#2757"),
        (ImageMenuName::ImageMtImage, ImageMenuItem::ImageClipboardCopy, "#2757"),
    ];

    for (name, menu_item, issue) in arriving {
        let menu = image_menu(name, &context);
        let row = menu.rows.iter().find(|row| row.item() == Some(menu_item));

        assert!(
            row.is_some_and(|row| !row.enabled && row.arrives.as_deref() == Some(issue)),
            "{menu_item:?} is listed in {name:?}, disabled, with {issue}: {row:?}"
        );
        assert_eq!(menu_effect(menu_item, &context), MenuEffect::Unavailable, "{menu_item:?} presses nothing");
    }
}
