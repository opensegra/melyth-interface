use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::node_editor::node_area_options::NodeAreaOptions;
use melyth_interface::node_editor::node_editor_region::NodeEditorRegion;
use melyth_interface::node_editor::node_editor_snapshot::{NodeEditorKind, NodeEditorSnapshot};
use melyth_screen_values::node_editor_tools::NodeTool;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_VIEW: RegionView = RegionView { width_points: 800.0, height_points: 600.0, scroll_y_points: 0.0 };

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn held(shift: bool, control: bool, option: bool, command: bool) -> KeyModifiers {
    KeyModifiers { shift, control, option, command, numeric_pad: false }
}

fn treeless_region(tool: NodeTool, atlas: &mut GlyphAtlas) -> NodeEditorRegion {
    let mut region = NodeEditorRegion::new();

    region.adopt(NodeEditorSnapshot {
        kind: NodeEditorKind::GeometryNodes,
        tree: None,
        ..NodeEditorSnapshot::default()
    });
    region.set_options(NodeAreaOptions { tool, ..NodeAreaOptions::default() });
    region.laid_out(&REGION_VIEW, atlas);

    region
}

fn pressed_commands(
    region: &mut NodeEditorRegion,
    atlas: &mut GlyphAtlas,
    button: LogicalPointerButton,
    modifiers: KeyModifiers,
) -> Vec<RegionCommand> {
    let path =
        [RegionPoint { x: 400.0, y: 300.0 }, RegionPoint { x: 430.0, y: 320.0 }, RegionPoint { x: 460.0, y: 300.0 }];
    let mut commands =
        region.respond(&RegionEvent::PointerPressed { point: path[0], button, modifiers, clicks: 1 }).commands;

    for step in &path[1..] {
        commands.extend(region.respond(&RegionEvent::PointerMoved { point: *step, modifiers }).commands);
        region.laid_out(&REGION_VIEW, atlas);
    }

    commands.extend(region.respond(&RegionEvent::PointerReleased { point: path[2], button, modifiers }).commands);

    commands
}

fn runs_an_operator(commands: &[RegionCommand]) -> bool {
    commands.iter().any(|command| matches!(command, RegionCommand::RunOperator { .. }))
}

#[test]
fn a_node_editor_with_no_tree_runs_no_tool_on_a_left_press_or_drag() -> TestOutcome {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font_bytes, 2.0)?;
    let held_keys = [
        KeyModifiers::default(),
        held(true, false, false, false),
        held(false, true, false, false),
        held(false, false, true, false),
        held(false, false, false, true),
        held(true, true, true, false),
    ];

    for tool in NodeTool::ALL {
        for modifiers in held_keys {
            let mut region = treeless_region(tool, &mut atlas);

            let commands = pressed_commands(&mut region, &mut atlas, LogicalPointerButton::Primary, modifiers);

            assert!(!runs_an_operator(&commands), "{tool:?} with {modifiers:?} ran {commands:?}");
        }
    }

    Ok(())
}

#[test]
fn a_node_editor_with_no_tree_cuts_mutes_and_reroutes_no_links_on_a_right_drag() -> TestOutcome {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font_bytes, 2.0)?;

    for modifiers in [held(false, true, false, false), held(false, true, true, false), held(true, false, false, false)]
    {
        let mut region = treeless_region(NodeTool::Tweak, &mut atlas);

        let commands = pressed_commands(&mut region, &mut atlas, LogicalPointerButton::Secondary, modifiers);

        assert!(!runs_an_operator(&commands), "{modifiers:?} ran {commands:?}");
    }

    Ok(())
}
