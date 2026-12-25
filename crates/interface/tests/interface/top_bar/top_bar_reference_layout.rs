use melyth_action_values::operator_connection::OperatorId;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::HitTarget;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::top_bar::top_bar_header_rows::recorded_top_bar_menus;
use melyth_interface::top_bar::top_bar_operators::{
    APPLICATION_MENU_ICON, PINNED_ICON, SCENE_PIN_CONTROL, UNPINNED_ICON,
};
use melyth_interface::top_bar::top_bar_region::TopBarRegion;
use melyth_interface::top_bar::top_bar_snapshot::{TopBarSnapshot, TopBarWorkspace};
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::RegionPoint;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const WIDE_VIEW: RegionView = RegionView { width_points: 1800.0, height_points: 26.0, scroll_y_points: 0.0 };
const NARROW_VIEW: RegionView = RegionView { width_points: 700.0, height_points: 26.0, scroll_y_points: 0.0 };
const WORKSPACE_TITLES: [&str; 6] = ["Layout", "Modeling", "Sculpting", "UV Editing", "Texture Paint", "Shading"];

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn startup_snapshot(scene_pinned: bool) -> TopBarSnapshot {
    TopBarSnapshot {
        workspaces: WORKSPACE_TITLES
            .iter()
            .map(|title| TopBarWorkspace {
                id: title.to_lowercase(),
                title: (*title).to_owned(),
                tooltip: String::new(),
                arrives: None,
            })
            .collect(),
        shown_workspace: "layout".to_owned(),
        scenes: vec!["Scene".to_owned()],
        active_scene: "Scene".to_owned(),
        scene_pinned,
        view_layers: vec!["ViewLayer".to_owned()],
        active_view_layer: "ViewLayer".to_owned(),
        ..TopBarSnapshot::default()
    }
}

fn targets_of(region: &mut TopBarRegion, view: &RegionView, atlas: &mut GlyphAtlas) -> Vec<HitTarget> {
    region.laid_out(view, atlas).hits.targets.clone().into_vec()
}

#[test]
fn the_bar_opens_with_the_logo_and_the_editor_menus_before_the_tabs() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = TopBarRegion::new();

    region.adopt(startup_snapshot(false));

    let targets = targets_of(&mut region, &WIDE_VIEW, &mut atlas);
    let first_tab = targets
        .iter()
        .find(|target| target.control_id.starts_with("workspace.activate:"))
        .ok_or("the bar shows no workspace tab")?;
    let menus: Vec<&HitTarget> = targets
        .iter()
        .filter(|target| target.control_id.starts_with("menu.") && target.rect.x < first_tab.rect.x)
        .collect();
    let laid = region.laid_out(&WIDE_VIEW, &mut atlas);
    let logo = laid
        .draw
        .items
        .iter()
        .find_map(|drawn| match drawn {
            DrawItem::Icon(mark) if mark.icon == APPLICATION_MENU_ICON => Some(mark.rect),
            _ => None,
        })
        .ok_or("the bar draws no logo")?;

    let expected: Vec<String> = recorded_top_bar_menus().iter().map(|menu| format!("menu.{menu}")).collect();

    assert_eq!(
        menus.iter().map(|target| target.control_id.clone()).collect::<Vec<String>>(),
        expected,
        "TOPBAR_MT_editor_menus draws the logo menu, then File, Edit, Render, Window and Help \
         (scripts/startup/mel_ui/space_topbar.py:105-118)"
    );
    assert_eq!(menus[0].rect.x, 4.0, "a global area's header starts 4 pt in (ED_region_header_layout)");
    assert_eq!(menus[1].rect.x, menus[0].rect.max_x(), "the editor menus are one aligned row");
    assert_eq!(logo.x, 6.0, "the 16 pt logo is centred in its one-unit button");
    assert!(first_tab.rect.x > menus[5].rect.max_x(), "the tabs come after the menus and the line separator");

    let file = menus[1].clone();
    let at = RegionPoint { x: file.rect.x + 0.5 * file.rect.width, y: file.rect.y + 0.5 * file.rect.height };
    let pressed = region.respond(&RegionEvent::PointerPressed {
        point: at,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    });

    assert_eq!(
        pressed.commands,
        vec![RegionCommand::RunOperator { operation: PressedOperation::Menu { menu: "TOPBAR_MT_file".to_owned() } }],
        "a pulldown opens its menu on the press, which the host resolves to the recorded TOPBAR_MT_file"
    );

    Ok(())
}

#[test]
fn the_scene_field_carries_the_workspace_pin_and_toggles_it() -> TestOutcome {
    let mut atlas = load_system_atlas()?;

    for (pinned, icon) in [(false, UNPINNED_ICON), (true, PINNED_ICON)] {
        let mut region = TopBarRegion::new();

        region.adopt(startup_snapshot(pinned));

        let laid = region.laid_out(&WIDE_VIEW, &mut atlas);
        let pin = laid
            .hits
            .targets
            .iter()
            .find(|target| target.control_id == SCENE_PIN_CONTROL)
            .cloned()
            .ok_or("the scene field carries no pin")?;
        let drawn = laid.draw.items.iter().any(|drawn| matches!(drawn, DrawItem::Icon(mark) if mark.icon == icon));

        assert!(drawn, "template_id_workspace_pin_extra_icon shows {icon} (interface_template_id.cc:933-947)");

        let at = RegionPoint { x: pin.rect.x + 0.5 * pin.rect.width, y: pin.rect.y + 0.5 * pin.rect.height };
        let mut commands = region.respond(&RegionEvent::PointerPressed {
            point: at,
            button: LogicalPointerButton::Primary,
            modifiers: KeyModifiers::default(),
            clicks: 1,
        });

        region.laid_out(&WIDE_VIEW, &mut atlas);
        commands.commands.extend(
            region
                .respond(&RegionEvent::PointerReleased {
                    point: at,
                    button: LogicalPointerButton::Primary,
                    modifiers: KeyModifiers::default(),
                })
                .commands,
        );

        assert_eq!(
            commands.commands,
            vec![RegionCommand::RunOperator {
                operation: PressedOperation::of_operator(OperatorId::WORKSPACE_SCENE_PIN_TOGGLE)
            }]
        );
    }

    Ok(())
}

#[test]
fn only_a_bar_whose_tabs_overflow_fades_its_clipped_edge() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = TopBarRegion::new();

    region.adopt(startup_snapshot(false));

    let fades = |region: &mut TopBarRegion, view: &RegionView, atlas: &mut GlyphAtlas| {
        region
            .laid_out(view, atlas)
            .draw
            .items
            .iter()
            .filter_map(|drawn| match drawn {
                DrawItem::HorizontalFade(fade) => Some(*fade),
                _ => None,
            })
            .collect::<Vec<_>>()
    };

    assert!(fades(&mut region, &WIDE_VIEW, &mut atlas).is_empty(), "nothing is hidden, so nothing fades");

    let narrow = fades(&mut region, &NARROW_VIEW, &mut atlas);

    assert_eq!(narrow.len(), 1, "only the right edge hides content: {narrow:?}");
    assert_eq!(narrow[0].rect.width, 16.0, "ED_region_draw_overflow_indication fades 16 pt (area.cc:3521)");
    assert_eq!(narrow[0].left.alpha, 0.0, "the fade runs from clear on the left to the back colour on the right");
    assert_eq!(narrow[0].right.alpha, 1.0, "more than 20 pt is hidden, so the fade reaches full strength");

    Ok(())
}
