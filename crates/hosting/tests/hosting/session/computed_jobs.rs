#![cfg(test)]

use melyth_application::engine_connection::connect_application_engine;

use std::time::{Duration, Instant};

use melyth_action_values::document::mesh_id::MeshId;
use melyth_action_values::document::running_work_ids::JobId;
use melyth_actions::mesh::MeshSurfaceAction;
use melyth_application::action_composition::apply_action;
use melyth_operators::jobs_core::applied_action::Applied;
use melyth_application::session_client_core::job_runner::{advance_jobs, start_or_apply_action};
use melyth_document_tools::history::execute::Source;
use melyth_engine_library as _;
use melyth_actions::operator_ids::Action;
use melyth_operators::action_context::ActionContext;
use melyth_operators::jobs_core::jobs::JobStatus;
use melyth_operators::select_core::element_transform::engine_selected_vertices::OwnGeometryReads;
use melyth_operators::select_core::engine::engine_core::Engine;
use melyth_actions::actions_sculpt::SculptAction;

const LONGEST_JOB: Duration = Duration::from_secs(60);
const FRAME: Duration = Duration::from_millis(2);
const INTERACTION_BUDGET: Duration = Duration::from_millis(1);

fn user() -> ActionContext<'static> {
    ActionContext { window: None, source: Source::User }
}

fn started_engine() -> Engine {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();

    engine.refresh_solved_meshes();

    engine
}

fn active_mesh(engine: &Engine) -> MeshId {
    let part = engine.document.project.active_part().expect("the startup scene has an active object");

    engine.document.project.part(part).and_then(|found| found.mesh).expect("the active object is a mesh")
}

fn finished_as_job(action: &Action) -> (Engine, Duration) {
    let mut warmed = started_engine();
    let _warming = start_or_apply_action(&mut warmed, user(), action.clone());
    let mut engine = started_engine();
    let undo_steps = engine.history.undo_history.pushed;
    let started = Instant::now();
    let applied = start_or_apply_action(&mut engine, user(), action.clone()).unwrap_or_else(|error| panic!("{error}"));
    let submitted = started.elapsed();
    let Applied::JobStarted { job } = applied else { panic!("{} ran on the main thread", action.name()) };

    let id = JobId(job.id);
    let waited = Instant::now();

    while engine.jobs.ledger.job(id).is_some_and(|running| !running.has_ended()) {
        assert!(waited.elapsed() < LONGEST_JOB, "{} never ended", action.name());

        advance_jobs(&mut engine, None);
        std::thread::sleep(FRAME);
    }

    assert_eq!(engine.jobs.ledger.job(id).map(|ended| ended.status), Some(JobStatus::Finished), "{}", action.name());
    assert_eq!(engine.history.undo_history.pushed, undo_steps + 1, "{} is one undo step", action.name());

    (engine, submitted)
}

fn applied_in_place(action: &Action) -> Engine {
    let mut engine = started_engine();

    apply_action(&mut engine, user(), action.clone()).unwrap_or_else(|error| panic!("{error}"));

    engine
}

#[test]
fn a_voxel_remesh_starts_a_job_and_commits_what_the_main_thread_would() {
    let action = Action::Sculpt(SculptAction::VoxelRemesh);
    let (as_job, submitted) = finished_as_job(&action);
    let in_place = applied_in_place(&action);
    let job_geometry = as_job.own_geometry(active_mesh(&as_job)).expect("the remeshed mesh").0;
    let in_place_geometry = in_place.own_geometry(active_mesh(&in_place)).expect("the remeshed mesh").0;

    assert_eq!(job_geometry.face_count(), in_place_geometry.face_count());
    assert_eq!(job_geometry.polygons.positions(), in_place_geometry.polygons.positions());
    assert!(submitted < INTERACTION_BUDGET, "starting the voxel remesh took {submitted:?}");
}

#[test]
fn a_tetrahedralize_starts_a_job_and_commits_what_the_main_thread_would() {
    let action = Action::MeshSurface(MeshSurfaceAction::Tetrahedralize {
        part: None,
        element_size_metres: None,
        max_tetrahedra: None,
    });
    let (as_job, submitted) = finished_as_job(&action);
    let in_place = applied_in_place(&action);
    let volume_of = |engine: &Engine| {
        let mesh = engine.document.project.mesh(active_mesh(engine)).expect("the active mesh");
        let volume = mesh.volume_mesh.as_ref().expect("a volume mesh");

        (volume.tetrahedron_count(), volume.point_count())
    };

    assert_eq!(volume_of(&as_job), volume_of(&in_place));
    assert!(submitted < INTERACTION_BUDGET, "starting the tetrahedralize took {submitted:?}");
}
