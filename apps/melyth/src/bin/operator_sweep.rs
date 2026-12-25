use melyth_interface::media_editors::media_editor_kind::MediaEditorKind;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use melyth_actions::keymap::keymap_binding::BlenderKeymap;
use melyth_app::component_shot::offscreen_surface;
use melyth_app::host_application::shown_workspaces;
use melyth_app::interface_session::InterfaceSession;
use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_interface::node_editor::node_editor_snapshot::NodeEditorKind;
use melyth_interface::screen::melyth_screen_operator_reach::operator_reach_ledger;
use melyth_interface::screen::melyth_screen_operator_reach::operator_reach_rows;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection};

const WIDTH_POINTS: f32 = 1280.0;
const HEIGHT_POINTS: f32 = 800.0;
const PIXELS_PER_POINT: f32 = 2.0;
const SOURCES: [&str; 3] = [
    "handbook/generated/registered-operator-rows.txt",
    "../melyth-engine/handbook/generated/registered-operators.txt",
    CONTROLS,
];
const CONTROLS: &str = "handbook/generated/operator-controls.txt";
const LEDGER: &str = "handbook/notes/study/operator-reach.md";

fn listed_ids(at: &Path) -> std::io::Result<BTreeSet<String>> {
    let read = std::fs::read_to_string(at)?;

    Ok(read
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect())
}

fn swept_ids(from: &[PathBuf]) -> std::io::Result<Vec<String>> {
    let mut gathered = BTreeSet::new();

    for path in from {
        gathered.extend(listed_ids(path)?);
    }

    gathered.extend(BlenderKeymap::generated().iter().map(|binding| binding.operation.clone()));

    Ok(gathered.into_iter().collect())
}

fn area(id: i64, editor: ScreenEditor) -> ScreenAreaTree {
    ScreenAreaTree::Area { id, editor }
}

fn split(id: i64, first: ScreenAreaTree, second: ScreenAreaTree) -> ScreenAreaTree {
    ScreenAreaTree::Split {
        id,
        direction: SplitDirection::SideBySide,
        fraction: 0.5,
        first: Box::new(first),
        second: Box::new(second),
    }
}

fn every_editor() -> ScreenAreaTree {
    let editors = [
        ScreenEditor::Viewport,
        ScreenEditor::Properties { tab: "object".to_owned() },
        ScreenEditor::Outliner { display: "view_layer".to_owned() },
        ScreenEditor::Timeline,
        ScreenEditor::Image { uv: false },
        ScreenEditor::Image { uv: true },
        ScreenEditor::Nodes { kind: NodeEditorKind::Shader },
        ScreenEditor::Nodes { kind: NodeEditorKind::GeometryNodes },
        ScreenEditor::Nodes { kind: NodeEditorKind::Compositor },
        ScreenEditor::Nodes { kind: NodeEditorKind::TextureNodes },
        ScreenEditor::Animation { kind: AnimationEditorKind::DopeSheet },
        ScreenEditor::Animation { kind: AnimationEditorKind::Graph },
        ScreenEditor::Animation { kind: AnimationEditorKind::Drivers },
        ScreenEditor::Animation { kind: AnimationEditorKind::NonlinearAnimation },
        ScreenEditor::Media { editor: MediaEditorKind::Sequencer },
        ScreenEditor::Media { editor: MediaEditorKind::Clip },
        ScreenEditor::Preferences,
        ScreenEditor::Text,
        ScreenEditor::Console,
        ScreenEditor::Info,
        ScreenEditor::Spreadsheet,
        ScreenEditor::FileBrowser { assets: false },
        ScreenEditor::FileBrowser { assets: true },
        ScreenEditor::Reference { mode: "outline".to_owned() },
    ];
    let mut tree = area(1, editors[0].clone());

    for (at, editor) in editors.iter().enumerate().skip(1) {
        tree = split(-(at as i64), tree, area(at as i64 + 1, editor.clone()));
    }

    tree
}

fn main() -> ExitCode {
    let mut arguments = std::env::args().skip(1);
    let into = arguments.next().map_or_else(|| PathBuf::from(LEDGER), PathBuf::from);
    let sources: Vec<PathBuf> = SOURCES.iter().map(PathBuf::from).collect();

    let ids = match swept_ids(&sources) {
        Ok(ids) => ids,
        Err(error) => {
            eprintln!("the operator ids could not be read from the generated lists: {error}");

            return ExitCode::FAILURE;
        }
    };
    let under_control = match listed_ids(Path::new(CONTROLS)) {
        Ok(listed) => listed,
        Err(error) => {
            eprintln!("the control-performed operators could not be read from {CONTROLS}: {error}");

            return ExitCode::FAILURE;
        }
    };
    let Ok((surface, _layer)) = offscreen_surface(WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT) else {
        eprintln!("this machine gave no drawing surface, so no screen could be opened");

        return ExitCode::FAILURE;
    };
    let Ok(mut session) = InterfaceSession::started(surface, WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT) else {
        eprintln!("the interface session did not start");

        return ExitCode::FAILURE;
    };

    for (id, layout, uses_inspector) in &shown_workspaces() {
        session.adopt_workspace(id, layout.clone(), *uses_inspector);
    }

    session.show_workspace("sweep", Some(every_editor()));
    session.refreshed_areas();
    session.composed_items();

    let swept: Vec<_> = ids.iter().map(|id| (id.clone(), session.operator_reach(id, &under_control))).collect();
    let ledger = operator_reach_ledger(&swept);

    let rows = operator_reach_rows(&swept);
    let beside = into.with_extension("tsv");

    if let Err(error) = std::fs::write(&beside, &rows) {
        eprintln!("the rows could not be written to {}: {error}", beside.display());

        return ExitCode::FAILURE;
    }

    if let Err(error) = std::fs::write(&into, &ledger) {
        eprintln!("the ledger could not be written to {}: {error}", into.display());

        return ExitCode::FAILURE;
    }

    let missing = swept.iter().filter(|(_, reach)| !reach.is_reachable()).count();

    println!("swept {} operator ids, {missing} missing, ledger at {}", swept.len(), into.display());

    ExitCode::SUCCESS
}
