use melyth_action_values::operator_connection::OperatorId;
use melyth_app::component_shot::offscreen_surface;
use melyth_app::interface_session::InterfaceSession;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_operators::select_core::engine::engine_reads::EngineReads;

const WIDTH_POINTS: f32 = 1280.0;
const HEIGHT_POINTS: f32 = 772.0;
const PIXELS_PER_POINT: f32 = 1.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn opened_session() -> Result<Option<InterfaceSession>, Box<dyn std::error::Error>> {
    let Ok((surface, _layer)) = offscreen_surface(WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT) else {
        return Ok(None);
    };
    let mut session = InterfaceSession::started(surface, WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT)?;

    session.open_with_chosen_interface(&[])?;
    session.show_workspace("layout", None);
    session.refreshed_areas();

    Ok(Some(session))
}

fn ran(session: &mut InterfaceSession, operator: OperatorId) -> bool {
    session.run_operator(&PressedOperation::of_operator(operator))
}

fn object_count(session: &InterfaceSession) -> usize {
    session.melyth().engine.published_snapshot().project().parts().len()
}

#[test]
fn repeats_do_nothing_before_the_first_operation() -> TestOutcome {
    let Some(mut session) = opened_session()? else { return Ok(()) };

    for operator in [OperatorId::SCREEN_REPEAT_LAST, OperatorId::SCREEN_REPEAT_HISTORY, OperatorId::SCREEN_REDO_LAST] {
        assert!(!ran(&mut session, operator), "{} ran with no operation to repeat", operator.idname());
    }

    assert!(!session.popups_open());

    Ok(())
}

#[test]
fn repeat_last_adds_the_same_object_again() -> TestOutcome {
    let Some(mut session) = opened_session()? else { return Ok(()) };

    assert!(ran(&mut session, OperatorId::MESH_PRIMITIVE_CUBE_ADD));

    let added = object_count(&session);

    assert!(ran(&mut session, OperatorId::SCREEN_REPEAT_LAST));
    assert_eq!(object_count(&session), added + 1);

    Ok(())
}

#[test]
fn repeat_history_and_adjust_last_operation_open_over_the_screen() -> TestOutcome {
    for (operator, kind) in [(OperatorId::SCREEN_REPEAT_HISTORY, "menu"), (OperatorId::SCREEN_REDO_LAST, "hosted")] {
        let Some(mut session) = opened_session()? else { return Ok(()) };

        assert!(ran(&mut session, OperatorId::MESH_PRIMITIVE_CUBE_ADD));
        assert!(ran(&mut session, operator), "{} opened nothing", operator.idname());
        assert!(session.popup_kinds().iter().any(|shown| shown.contains(kind)), "{:?}", session.popup_kinds());
    }

    Ok(())
}
