use melyth_engine::operator_connection::OperatorIdRules;
use melyth_engine_library as _;
use std::collections::BTreeSet;

use melyth_action_values::operator_connection::OperatorId;
use melyth_application::operators::performs_any;
use melyth_action_values::operator_connection::OperatorSide;
use melyth_hosting::interface_orchestrator::view_operator_table::view_operators;
use melyth_hosting::operator_connector::prepare_operators;
use melyth_interface::operations::operator_routes::{OperatorHost, Performer, performer_of};

#[test]
fn every_operator_has_one_side_one_route_and_a_count_that_adds_up() {
    prepare_operators(OperatorHost::Melyth, &[]);

    let all: Vec<OperatorId> = OperatorId::all().collect();
    let engine_side: Vec<OperatorId> = all.iter().copied().filter(|id| id.side() == OperatorSide::Engine).collect();
    let interface_side: Vec<OperatorId> =
        all.iter().copied().filter(|id| id.side() == OperatorSide::Interface).collect();
    let engine_performed: BTreeSet<OperatorId> = all.iter().copied().filter(|id| performs_any(*id)).collect();
    let interface_performed: BTreeSet<OperatorId> =
        view_operators().iter().flat_map(|slot| slot.iter().map(|operator| operator.id)).collect();
    let routed_to_melyth = all.iter().filter(|id| performer_of(**id) != Performer::Reference).count();
    let performed_by_either = engine_performed.union(&interface_performed).count();
    let engine_rows_on_interface_side =
        engine_performed.iter().filter(|id| id.side() == OperatorSide::Interface).count();
    let interface_rows_on_engine_side =
        interface_performed.iter().filter(|id| id.side() == OperatorSide::Engine).count();

    eprintln!("operator ids              {}", all.len());
    eprintln!("engine side               {}", engine_side.len());
    eprintln!("interface side            {}", interface_side.len());
    eprintln!("engine orchestrator rows  {}", engine_performed.len());
    eprintln!("interface orchestrator    {}", interface_performed.len());
    eprintln!("performed by either       {performed_by_either}");
    eprintln!("routed to Melyth          {routed_to_melyth}");
    eprintln!("engine rows, interface side {engine_rows_on_interface_side}");
    eprintln!("interface rows, engine side {interface_rows_on_engine_side}");

    for id in engine_performed.iter().filter(|id| id.side() == OperatorSide::Interface) {
        eprintln!("ENGINE_ROW_INTERFACE_SIDE {}", id.idname());
    }

    for id in interface_performed.iter().filter(|id| id.side() == OperatorSide::Engine) {
        eprintln!("INTERFACE_SLOT_ENGINE_SIDE {}", id.idname());
    }

    assert_eq!(all.len(), OperatorId::COUNT);
    assert_eq!(engine_side.len() + interface_side.len(), all.len());
}
