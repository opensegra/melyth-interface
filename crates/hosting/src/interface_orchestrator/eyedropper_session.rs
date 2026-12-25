use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_interface::region::live_property_reading::parse_engine_path;
use melyth_interface::screen::eyedropper_input::drawn_colour_at;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface_orchestrator::open_eyedropper::{EyedropperSample, EyedropperSampling, OpenEyedropper};

pub fn begun_eyedropper(
    melyth: &mut MelythEngine,
    operator: OperatorId,
    choice: &OperatorChoice,
) -> Option<OpenEyedropper> {
    EyedropperSampling::of_operator(operator)?;

    let path = parse_engine_path(&choice.text()).ok()?;

    OpenEyedropper::begin(melyth.engine.session(), operator, path)
}

pub fn eyedropper_sample_at(
    screen: &InterfaceScreen,
    sampling: EyedropperSampling,
    point: RegionPoint,
    pixels_per_point: f32,
) -> Option<EyedropperSample> {
    let area = screen.shown_areas().iter().find(|area| area.content.contains(point))?;

    match sampling {
        EyedropperSampling::Colour => drawn_colour_at(area.drawn_items(), point).map(EyedropperSample::DisplayColour),
        EyedropperSampling::Depth => {
            area.bound_view?;

            let pixel = |along: f32| (along * pixels_per_point).max(0.0) as u32;

            Some(EyedropperSample::ViewPixel {
                x: pixel(point.x - area.content.x),
                y: pixel(point.y - area.content.y),
                width: pixel(area.content.width),
                height: pixel(area.content.height),
            })
        }
    }
}

pub fn finished_eyedropper(melyth: &mut MelythEngine, opened: OpenEyedropper, sample: EyedropperSample) -> bool {
    let applied = matches!(opened.finish(melyth.engine.session(), sample), Some(Ok(_)));

    if applied {
        melyth.note_unpublished_change();
    }

    applied
}
