use melyth_engine::operator_connection::OperatorIdRules;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::OperatorSide;
use melyth_operators::engine_connection::engine_connection;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Performer {
    Reference = 0,
    Melyth = 1,
    MelythUndo = 2,
    MelythSave = 3,
    MelythOpen = 4,
}

const BRIDGED_PERFORMERS: &[(OperatorId, Performer)] = &[
    (OperatorId::ED_UNDO, Performer::MelythUndo),
    (OperatorId::ED_REDO, Performer::MelythUndo),
    (OperatorId::ED_UNDO_HISTORY, Performer::MelythUndo),
    (OperatorId::ED_UNDO_REDO, Performer::MelythUndo),
    (OperatorId::WM_SAVE_MAINFILE, Performer::MelythSave),
    (OperatorId::WM_SAVE_AS_MAINFILE, Performer::MelythSave),
    (OperatorId::WM_OPEN_MAINFILE, Performer::MelythOpen),
];

const PERFORMERS: [Performer; 5] =
    [Performer::Reference, Performer::Melyth, Performer::MelythUndo, Performer::MelythSave, Performer::MelythOpen];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorHost {
    Melyth,
    ConnectedToReference,
}

static ROUTES: OnceLock<Vec<AtomicU8>> = OnceLock::new();

fn first_performer(id: OperatorId, host: OperatorHost, interface_performed: &[OperatorId]) -> Performer {
    match host {
        OperatorHost::ConnectedToReference if id.side() == OperatorSide::Engine => Performer::Melyth,
        OperatorHost::ConnectedToReference => Performer::Reference,
        OperatorHost::Melyth
            if engine_connection().is_ok_and(|connection| {
                connection.performs_any(id) || connection.performs_from_values_alone(id)
            }) || interface_performed.contains(&id) =>
        {
            Performer::Melyth
        }
        OperatorHost::Melyth => Performer::Reference,
    }
}

pub fn prepare_routes(host: OperatorHost, interface_performed: &[OperatorId]) {
    ROUTES.get_or_init(|| {
        let routes: Vec<AtomicU8> =
            OperatorId::all().map(|id| AtomicU8::new(first_performer(id, host, interface_performed) as u8)).collect();

        if host == OperatorHost::ConnectedToReference {
            for (id, performer) in BRIDGED_PERFORMERS {
                routes[id.index()].store(*performer as u8, Ordering::Relaxed);
            }
        }

        routes
    });
}

fn routes() -> &'static [AtomicU8] {
    prepare_routes(OperatorHost::Melyth, &[]);

    ROUTES.get().map_or(&[], Vec::as_slice)
}

pub fn performer_of(id: OperatorId) -> Performer {
    PERFORMERS[usize::from(routes()[id.index()].load(Ordering::Relaxed))]
}
