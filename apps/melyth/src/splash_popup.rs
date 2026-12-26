use std::path::Path;

use melyth_action_values::operator_connection::choice::{ChoicePart, OperatorChoice};
use melyth_engine_session::installed_app_template::InstalledAppTemplate;
use melyth_foundation::interface_theme::drawn_theme::drawn_theme;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::{HitAction, HitList, HitTarget, WidgetId, WidgetKind};
use melyth_interface::popup::hosted_key::HostedKey;
use melyth_interface::popup::hosted_region_spec::HostedRegionSpec;
use melyth_interface::popup::popup_geometry::{PopupPlacement, SpecRect};
use melyth_interface::popup::popup_painter::LaidOutPopup;
use melyth_interface::popup::popup_spec::{PopupContent, PopupSpec};
use melyth_interface_draw::draw_list::{DrawItem, DrawList, RoundBox, RoundedCorners};
use melyth_interface_draw::point_rect::PointRect;

use crate::interface_component::{InterfaceComponent, PaintContext};
use crate::splash_screen::{LINE_CONTROL, SplashProperties, SplashScreen};
use melyth_action_values::operator_connection::OperatorId;
use melyth_interface::hit_path::pressed_operation::PressedOperation;

pub const QUICK_SETUP_MENU: &str = "WM_MT_splash_quick_setup";

const WIDGET_POINTS: f32 = 11.0;
const WIDTH_IN_WIDGETS: f32 = 45.0;
const WIDEST_SHARE_OF_WINDOW: f32 = 0.7;
const BASE_HEIGHT_POINTS: f32 = 112.0;
const LINE_HEIGHT_POINTS: f32 = 22.0;
const MAX_RECENT_ROWS: usize = 5;
const MAX_TEMPLATE_ROWS: usize = 5;
const TITLE_SIZE_POINTS: f32 = 28.0;

#[derive(Clone, Debug, PartialEq)]
pub struct SplashRow {
    pub line: String,
    pub operation: PressedOperation,
}

fn recent_label(path: &str) -> String {
    Path::new(path).file_name().and_then(|name| name.to_str()).unwrap_or(path).to_owned()
}

fn splash_row(line: &str, operator: OperatorId) -> SplashRow {
    SplashRow { line: line.to_owned(), operation: PressedOperation::of_operator(operator) }
}

fn chosen_row(line: String, operator: OperatorId, chosen: &str) -> SplashRow {
    let choice = OperatorChoice::of_parts(vec![ChoicePart::Text(chosen.to_owned())]);

    SplashRow { line, operation: PressedOperation::of_choice(operator, choice) }
}

pub fn splash_rows(templates: &[InstalledAppTemplate], recent_files: &[String], needs_set_up: bool) -> Vec<SplashRow> {
    let mut rows = Vec::new();

    if needs_set_up {
        rows.push(chosen_row("Quick Setup...".to_owned(), OperatorId::WM_CALL_MENU, QUICK_SETUP_MENU));
    }

    rows.push(splash_row("New File", OperatorId::WM_READ_HOMEFILE));

    rows.extend(templates.iter().take(MAX_TEMPLATE_ROWS).map(|template| {
        chosen_row(format!("New {}", template.name), OperatorId::WM_READ_HOMEFILE, &template.folder_name)
    }));
    rows.push(splash_row("Open...", OperatorId::WM_OPEN_MAINFILE));
    rows.push(splash_row("Recover Last Session", OperatorId::WM_RECOVER_LAST_SESSION));
    rows.extend(
        recent_files
            .iter()
            .take(MAX_RECENT_ROWS)
            .map(|path| chosen_row(recent_label(path), OperatorId::WM_OPEN_MAINFILE, path)),
    );

    rows
}

fn splash_properties(rows: &[SplashRow]) -> SplashProperties {
    SplashProperties {
        title: "Melyth".to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        lines: rows.iter().map(|row| row.line.clone()).collect(),
        title_size_points: TITLE_SIZE_POINTS,
    }
}

pub fn splash_size_points(window_width_points: f32, line_count: usize) -> (f32, f32) {
    let widest = window_width_points * WIDEST_SHARE_OF_WINDOW;
    let width = (WIDGET_POINTS * WIDTH_IN_WIDGETS).min(widest).max(0.0);
    let height = BASE_HEIGHT_POINTS + (line_count as f32) * LINE_HEIGHT_POINTS;

    (width, height)
}

pub fn splash_popup_spec(window_width_points: f32, window_height_points: f32, line_count: usize) -> PopupSpec {
    let (width_points, height_points) = splash_size_points(window_width_points, line_count);

    PopupSpec {
        anchor: SpecRect { x: 0.5 * window_width_points, y: 0.5 * window_height_points, width: 0.0, height: 0.0 },
        confine: SpecRect { x: 0.0, y: 0.0, width: window_width_points, height: window_height_points },
        placement: PopupPlacement::CentredOnAnchor,
        opened_seconds: 0.0,
        closes_on_leave: false,
        anchor_shows_text: false,
        content: PopupContent::Hosted(HostedRegionSpec { host: Some(HostedKey::Splash), width_points, height_points }),
    }
}

pub fn laid_out_splash(
    atlas: &mut GlyphAtlas,
    pixels_per_point: f32,
    width_points: f32,
    height_points: f32,
    rows: &[SplashRow],
) -> LaidOutPopup {
    let theme = drawn_theme();
    let mut context = PaintContext { theme: &theme, atlas, pixels_per_point };
    let inside = PointRect::new(0.0, 0.0, width_points, height_points);
    let properties = splash_properties(rows);
    let layout = SplashScreen::laid_out(&properties, inside, &mut context);
    let mut draw = DrawList::default();
    let mut hits = HitList::default();

    draw.push(DrawItem::RoundBox(RoundBox {
        rect: inside,
        radius_points: 6.0,
        corners: RoundedCorners::ALL,
        fill_top: theme.region_background,
        fill_bottom: theme.region_background,
        outline: theme.regular.outline,
        emboss: None,
    }));

    SplashScreen::painted(&properties, &layout, &mut context, &mut draw);

    for (at, row) in rows.iter().enumerate() {
        let control_id = format!("{LINE_CONTROL}.{at}");

        if let Some(frame) = layout.place(&control_id) {
            hits.targets.push(HitTarget {
                rect: frame,
                widget: WidgetId(at as u32 + 1),
                kind: WidgetKind::Button,
                control_id: control_id.clone(),
                tooltip: None,
                label: Some(row.line.clone()),
                drawn_text: row.line.clone(),
                action: HitAction::RunOperator { operation: row.operation.clone() },
                enabled: true,
            });
        }
    }

    LaidOutPopup { draw, hits }
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;

    #[test]
    fn the_splash_is_forty_five_widget_units_wide_and_never_wider_than_seven_tenths_of_the_window() {
        assert_eq!(splash_size_points(1280.0, 2).0, WIDGET_POINTS * WIDTH_IN_WIDGETS);
        assert_eq!(splash_size_points(400.0, 2).0, 280.0);
    }

    #[test]
    fn the_splash_popup_is_centred_in_the_window_and_hosted_by_the_app() {
        let spec = splash_popup_spec(1280.0, 800.0, 2);

        assert_eq!(spec.placement, PopupPlacement::CentredOnAnchor);
        assert_eq!((spec.anchor.x, spec.anchor.y), (640.0, 400.0));
        assert!(matches!(spec.content, PopupContent::Hosted(HostedRegionSpec { host: Some(HostedKey::Splash), .. })));
        assert!(spec.validated().is_ok());
    }

    #[test]
    fn the_splash_writes_new_file_open_and_recent_rows() {
        let mut atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, 2.0).expect("the interface font reads");
        let recent = vec!["/tmp/demo.melyth".to_owned()];
        let rows = splash_rows(&[], &recent, false);
        let (width, height) = splash_size_points(1280.0, rows.len());
        let laid = laid_out_splash(&mut atlas, 2.0, width, height, &rows);

        assert_eq!(splash_properties(&rows).lines, vec!["New File", "Open...", "Recover Last Session", "demo.melyth"]);
        assert_eq!(laid.draw.items.len(), 7);
        assert_eq!(laid.hits.targets.len(), 4);
        assert!(laid.draw.background.is_some());
    }

    #[test]
    fn the_splash_offers_the_quick_setup_until_preferences_are_saved() {
        let first = splash_rows(&[], &[], true).swap_remove(0);
        let PressedOperation::Operator { operator, choice } = &first.operation else {
            panic!("the quick setup opens a menu")
        };

        assert_eq!(first.line, "Quick Setup...");
        assert_eq!((*operator, choice.free_text()), (OperatorId::WM_CALL_MENU, Some(QUICK_SETUP_MENU)));
        assert_eq!(splash_rows(&[], &[], false)[0].line, "New File");
    }

    #[test]
    fn the_splash_starts_a_file_from_each_installed_template_up_to_five() {
        let templates: Vec<InstalledAppTemplate> = (1..=7)
            .map(|number| InstalledAppTemplate {
                folder_name: format!("yard_{number}"),
                name: format!("Yard {number}"),
                has_startup_file: true,
            })
            .collect();
        let rows = splash_rows(&templates, &[], false);
        let lines: Vec<&str> = rows.iter().map(|row| row.line.as_str()).collect();
        let PressedOperation::Operator { operator, choice } = &rows[1].operation else {
            panic!("a template starts a new file")
        };

        assert_eq!(lines[..2], ["New File", "New Yard 1"]);
        assert_eq!(lines[5..], ["New Yard 5", "Open...", "Recover Last Session"]);
        assert_eq!((*operator, choice.free_text()), (OperatorId::WM_READ_HOMEFILE, Some("yard_1")));
    }
}
