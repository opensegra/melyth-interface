pub mod view_facts;

use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_action_values::operator_connection::operator_call::{OperatorCall, OperatorOutcome};
use melyth_action_values::operator_connection::operator_place::{OperatorPlace, ShownAssetBrowser};
use melyth_action_values::operator_connection::operator_readiness::Readiness;
use melyth_action_values::operator_connection::operator_region::{PlaceRegion, ViewSelectCall};
use melyth_action_values::operator_connection::sculpt_region_gesture::SculptRegionGesture;
use melyth_engine_session::operator_knowledge::installed_operator_knowledge;

use melyth_interface::operations::operator_routes::{self, OperatorHost, Performer, performer_of};

pub fn prepare_operators(host: OperatorHost, interface_performed: &[OperatorId]) {
    OperatorId::prepare_names();
    if let Some(knowledge) = installed_operator_knowledge() {
        (knowledge.prepare_operators)();
    }

    operator_routes::prepare_routes(host, interface_performed);
}

pub fn perform(melyth: &mut MelythEngine, id: OperatorId, call: &OperatorCall<'_>) -> OperatorOutcome {
    if performer_of(id) == Performer::Reference {
        return OperatorOutcome::NoPerformer(id.side());
    }

    publish_facts(melyth, &call.place);

    melyth.engine.perform_operator(id, call)
}

pub fn performed_by_melyth(id: OperatorId) -> bool {
    performer_of(id) != Performer::Reference
}

pub fn readiness(melyth: &mut MelythEngine, id: OperatorId, call: &OperatorCall<'_>) -> Option<Readiness> {
    match performer_of(id) {
        Performer::Reference => None,
        _ => {
            publish_facts(melyth, &call.place);
            melyth.engine.operator_readiness(id, call)
        }
    }
}

pub fn knows(id: OperatorId, call: &OperatorCall<'_>) -> bool {
    performer_of(id) != Performer::Reference
        && installed_operator_knowledge().is_some_and(|knowledge| (knowledge.knows_operator)(id, call))
}

pub fn knows_named(text: &str) -> bool {
    let Some(knowledge) = installed_operator_knowledge() else {
        return false;
    };

    match OperatorId::split_call(text) {
        Some((id, choice)) => {
            let choice = OperatorChoice::parse_choice(choice);

            let call = OperatorCall { choice: &choice, place: OperatorPlace::default(), values: &[] };

            (knowledge.knows_operator)(id, &call)
        }
        None => (knowledge.knows_property_action)(text),
    }
}

pub fn readiness_of_field(melyth: &mut MelythEngine, field: ChoiceWord, place: OperatorPlace) -> Option<Readiness> {
    publish_facts(melyth, &place);

    melyth.engine.field_readiness(field, &place)
}

pub fn readiness_named(melyth: &mut MelythEngine, text: &str, place: OperatorPlace) -> Option<Readiness> {
    match OperatorId::split_call(text) {
        Some((id, choice)) => {
            let choice = OperatorChoice::parse_choice(choice);

            readiness(melyth, id, &OperatorCall { choice: &choice, place, values: &[] })
        }
        None => {
            publish_facts(melyth, &place);
            melyth.engine.property_readiness(text, &place)
        }
    }
}

pub fn select_in_view(melyth: &mut MelythEngine, call: &ViewSelectCall) -> bool {
    publish_facts(melyth, &OperatorPlace { view: Some(call.view()), ..OperatorPlace::default() });

    melyth.engine.select_in_view(call) == OperatorOutcome::Performed
}

pub fn sculpt_gesture_in_view(
    melyth: &mut MelythEngine,
    view: u32,
    gesture: SculptRegionGesture,
    region: &PlaceRegion,
) -> OperatorOutcome {
    publish_facts(melyth, &OperatorPlace { view: Some(view), ..OperatorPlace::default() });

    melyth.engine.sculpt_gesture_in_view(view, gesture, region)
}

pub fn record_view_operation(melyth: &mut MelythEngine, id: OperatorId, choice: &OperatorChoice) {
    melyth.engine.record_view_operation(id, choice);
}

pub fn forget_closed_views(melyth: &mut MelythEngine) {
    let open = &melyth.views;

    melyth.engine.keep_published_views(&|view| open.contains_key(&view));
    melyth.engine.session().keep_open_views(&|view| open.contains_key(&view.0.get()));
}

fn publish_facts(melyth: &mut MelythEngine, place: &OperatorPlace) {
    if let Some(view_id) = place.view
        && let Some(view) = melyth.views.get_mut(&view_id)
    {
        let facts = view_facts::view_facts_of(view, melyth.engine.session());

        melyth.engine.publish_view(view_id, &facts);
    }

    let mut node_places = melyth.screens.values().flat_map(|screen| screen.hosts.node_places.values());
    let node_path = node_places.find(|place| place.tree().is_some()).map_or(&[][..], |place| place.path.as_slice());

    melyth.engine.publish_node_path(node_path);

    let browser = melyth.screens.values().flat_map(|screen| screen.hosts.asset_browsers.values()).next();
    let shown = browser.map(|browser| ShownAssetBrowser {
        library: &browser.library,
        catalogue: &browser.catalogue,
        first_listed: browser.listed_keys.first().map(String::as_str),
    });

    melyth.engine.publish_asset_browser(shown);
}
