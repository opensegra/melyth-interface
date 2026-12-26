use melyth_action_values::assets::library::data::block_key::DataBlockKind;
use melyth_action_values::grease_pencil::image::data::ImageId;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::rigging::preferences::defaults::local_unpacking;
use melyth_actions::data::file_actions::file_action::FileAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::region::image_form_content::read_name;
use crate::region::property_press::property_action_of;

const USER_SUFFIX: &str = ".image_user";
const USED_IMAGES: [&str; 2] = ["image", "data"];

pub fn image_of_root(engine: &dyn SnapshotReads, root: &str) -> Option<u64> {
    let name = read_name(engine, &format!("{root}.name"))?;

    engine.data_block_id(DataBlockKind::Image, &name)
}

fn image_of_user(engine: &dyn SnapshotReads, user_root: &str) -> Option<u64> {
    let holder = user_root.strip_suffix(USER_SUFFIX)?;
    let name = USED_IMAGES.iter().find_map(|field| read_name(engine, &format!("{holder}.{field}")))?;

    engine.data_block_id(DataBlockKind::Image, &name)
}

fn movie_length_request(engine: &dyn SnapshotReads, user_root: &str) -> Option<Action> {
    let image = image_of_user(engine, user_root)?;
    let frame_count = engine.image_movie_facts(ImageId(image))?.frame_count?;
    let shown = ShownValue::Whole(i64::try_from(frame_count).ok()?);

    property_action_of(engine, &format!("{user_root}.frame_duration"), &shown, None)
}

pub fn image_form_request(engine: &dyn SnapshotReads, operator: OperatorId, choice: &OperatorChoice) -> Option<Action> {
    if choice.is_empty() {
        return None;
    }

    let root = choice.text();
    let image = || image_of_root(engine, &root);

    match operator {
        OperatorId::IMAGE_SAVE => Some(Action::File(FileAction::SaveImage { image: image()? })),
        OperatorId::IMAGE_RELOAD => Some(Action::File(FileAction::ReloadImage { image: image()? })),
        OperatorId::IMAGE_PACK => Some(Action::File(FileAction::PackImage { image: image()? })),
        OperatorId::IMAGE_UNPACK => {
            Some(Action::File(FileAction::UnpackImage { image: image()?, method: local_unpacking() }))
        }
        OperatorId::IMAGE_MATCH_MOVIE_LENGTH => movie_length_request(engine, &root),
        _ => None,
    }
}
