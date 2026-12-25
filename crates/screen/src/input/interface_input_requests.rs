use melyth_actions::keymap::shortcut::ModifierFlags;
use melyth_screen_values::screen_geometry::area_frame::AreaFrame;
use melyth_action_values::screen_rect::ScreenPoint;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::input::click_motion::ClickMotion;
use crate::input::eyedropper_kind::EyedropperKind;
use crate::input::interaction_timings::{
    InteractionKind, InteractionPercentiles, InteractionRecord, InteractionRing, RING_CAPACITY,
};
use crate::input::keyboard_codes::{KeyboardCodes, keyboard_codes};
use crate::input::space_mouse_buttons::{SpaceMouseButton, SpaceMouseButtons, SpaceMouseDevice};
use crate::input::space_mouse_motion::{
    FULL_DEFLECTION, STARTING_SECONDS, SpaceMouseMotion, SpaceMouseMotionEvent, SpaceMousePhase,
};
use crate::input::tab_cycling::stepped_tab;
use crate::input::toggle_drag_path::ToggleDragPath;
use melyth_screen_values::input::status_bar_hints::{InputHint, MouseInput, PointerHintSource};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "request", rename_all = "snake_case")]
pub enum InterfaceInputRequest {
    KeyboardCodesAll,
    ClickMotionHasMoved {
        click_motion: ClickMotion,
        to: ScreenPoint,
        move_threshold_points: f64,
    },
    InteractionRecordInit {
        response_milliseconds: Option<f64>,
        latency_milliseconds: f64,
        work_milliseconds: f64,
        engine_milliseconds: f64,
    },
    InteractionRecordInterfaceMilliseconds {
        interaction_record: InteractionRecord,
    },
    InteractionRingConstants,
    InteractionRingInit,
    InteractionRingAdd {
        interaction_ring: InteractionRing,
        record: InteractionRecord,
    },
    InteractionPercentilesInit {
        samples: Vec<f64>,
    },
    SpaceMouseMotionConstants,
    SpaceMouseMotionInit,
    SpaceMouseMotionUpdate {
        space_mouse_motion: SpaceMouseMotion,
        axes: Vec<i16>,
        at_milliseconds: u64,
    },
    SpaceMouseMotionForget {
        space_mouse_motion: SpaceMouseMotion,
    },
    SpaceMouseButtonsInit,
    SpaceMouseButtonsIdentify {
        space_mouse_buttons: SpaceMouseButtons,
        vendor: u16,
        product: u16,
    },
    SpaceMouseButtonsChanges {
        space_mouse_buttons: SpaceMouseButtons,
        from_bitmask: u32,
    },
    TabCyclingStep {
        from: i64,
        count: i64,
        by: i64,
        wraps: bool,
    },
    ToggleDragPathInit {
        first: i64,
        target_state: bool,
        press_point: ScreenPoint,
    },
    ToggleDragPathCrossed {
        toggle_drag_path: ToggleDragPath,
        to: ScreenPoint,
        frames: Vec<AreaFrame>,
    },
    PointerHintSourceHints {
        pointer_hint_source: PointerHintSource,
        emulation: Option<ModifierFlags>,
    },
    EyedropperKindOperatorId {
        eyedropper_kind: EyedropperKind,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "request", content = "reply", rename_all = "snake_case")]
pub enum InterfaceInputReply {
    KeyboardCodesAll(KeyboardCodes),
    ClickMotionHasMoved { updated: ClickMotion, returned: bool },
    InteractionRecordInit(InteractionRecord),
    InteractionRecordInterfaceMilliseconds(f64),
    InteractionRingConstants(InteractionRingConstants),
    InteractionRingInit(InteractionRing),
    InteractionRingAdd { updated: InteractionRing },
    InteractionPercentilesInit(Option<InteractionPercentiles>),
    SpaceMouseMotionConstants(SpaceMouseMotionConstants),
    SpaceMouseMotionInit(SpaceMouseMotion),
    SpaceMouseMotionUpdate { updated: SpaceMouseMotion, returned: Option<SpaceMouseMotionEvent> },
    SpaceMouseMotionForget { updated: SpaceMouseMotion },
    SpaceMouseButtonsInit(SpaceMouseButtons),
    SpaceMouseButtonsIdentify { updated: SpaceMouseButtons },
    SpaceMouseButtonsChanges { updated: SpaceMouseButtons, returned: Vec<(SpaceMouseButton, bool)> },
    TabCyclingStep(i64),
    ToggleDragPathInit(ToggleDragPath),
    ToggleDragPathCrossed { updated: ToggleDragPath, returned: Vec<i64> },
    PointerHintSourceHints(Vec<InputHint>),
    EyedropperKindOperatorId(String),
}

#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct InteractionRingConstants {
    pub capacity: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct SpaceMouseMotionConstants {
    pub full_deflection: f32,
    pub starting_seconds: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct InterfaceInputMirroredTypes {
    pub interaction_kind: InteractionKind,
    pub space_mouse_phase: SpaceMousePhase,
    pub space_mouse_button: SpaceMouseButton,
    pub space_mouse_device: SpaceMouseDevice,
    pub mouse_input: MouseInput,
}

pub fn answer_interface_input_request(request: InterfaceInputRequest) -> InterfaceInputReply {
    match request {
        InterfaceInputRequest::KeyboardCodesAll => InterfaceInputReply::KeyboardCodesAll(keyboard_codes()),
        InterfaceInputRequest::ClickMotionHasMoved { mut click_motion, to, move_threshold_points } => {
            let returned = click_motion.has_moved(to, move_threshold_points);

            InterfaceInputReply::ClickMotionHasMoved { updated: click_motion, returned }
        }
        InterfaceInputRequest::InteractionRecordInit {
            response_milliseconds,
            latency_milliseconds,
            work_milliseconds,
            engine_milliseconds,
        } => InterfaceInputReply::InteractionRecordInit(InteractionRecord::new(
            response_milliseconds,
            latency_milliseconds,
            work_milliseconds,
            engine_milliseconds,
        )),
        InterfaceInputRequest::InteractionRecordInterfaceMilliseconds { interaction_record } => {
            InterfaceInputReply::InteractionRecordInterfaceMilliseconds(interaction_record.interface_milliseconds())
        }
        InterfaceInputRequest::InteractionRingConstants => {
            InterfaceInputReply::InteractionRingConstants(InteractionRingConstants { capacity: RING_CAPACITY })
        }
        InterfaceInputRequest::InteractionRingInit => {
            InterfaceInputReply::InteractionRingInit(InteractionRing::default())
        }
        InterfaceInputRequest::InteractionRingAdd { mut interaction_ring, record } => {
            interaction_ring.add(record);

            InterfaceInputReply::InteractionRingAdd { updated: interaction_ring }
        }
        InterfaceInputRequest::InteractionPercentilesInit { samples } => {
            InterfaceInputReply::InteractionPercentilesInit(InteractionPercentiles::of_samples(&samples))
        }
        InterfaceInputRequest::SpaceMouseMotionConstants => {
            InterfaceInputReply::SpaceMouseMotionConstants(SpaceMouseMotionConstants {
                full_deflection: FULL_DEFLECTION,
                starting_seconds: STARTING_SECONDS,
            })
        }
        InterfaceInputRequest::SpaceMouseMotionInit => {
            InterfaceInputReply::SpaceMouseMotionInit(SpaceMouseMotion::default())
        }
        InterfaceInputRequest::SpaceMouseMotionUpdate { mut space_mouse_motion, axes, at_milliseconds } => {
            let returned = space_mouse_motion.update(&axes, at_milliseconds);

            InterfaceInputReply::SpaceMouseMotionUpdate { updated: space_mouse_motion, returned }
        }
        InterfaceInputRequest::SpaceMouseMotionForget { mut space_mouse_motion } => {
            space_mouse_motion.forget();

            InterfaceInputReply::SpaceMouseMotionForget { updated: space_mouse_motion }
        }
        InterfaceInputRequest::SpaceMouseButtonsInit => {
            InterfaceInputReply::SpaceMouseButtonsInit(SpaceMouseButtons::default())
        }
        InterfaceInputRequest::SpaceMouseButtonsIdentify { mut space_mouse_buttons, vendor, product } => {
            space_mouse_buttons.identify(vendor, product);

            InterfaceInputReply::SpaceMouseButtonsIdentify { updated: space_mouse_buttons }
        }
        InterfaceInputRequest::SpaceMouseButtonsChanges { mut space_mouse_buttons, from_bitmask } => {
            let returned = space_mouse_buttons.changes(from_bitmask);

            InterfaceInputReply::SpaceMouseButtonsChanges { updated: space_mouse_buttons, returned }
        }
        InterfaceInputRequest::TabCyclingStep { from, count, by, wraps } => {
            InterfaceInputReply::TabCyclingStep(stepped_tab(from, count, by, wraps))
        }
        InterfaceInputRequest::ToggleDragPathInit { first, target_state, press_point } => {
            InterfaceInputReply::ToggleDragPathInit(ToggleDragPath::new(first, target_state, press_point))
        }
        InterfaceInputRequest::ToggleDragPathCrossed { mut toggle_drag_path, to, frames } => {
            let returned = toggle_drag_path.crossed(to, &frames);

            InterfaceInputReply::ToggleDragPathCrossed { updated: toggle_drag_path, returned }
        }
        InterfaceInputRequest::PointerHintSourceHints { pointer_hint_source, emulation } => {
            InterfaceInputReply::PointerHintSourceHints(pointer_hint_source.hints(emulation))
        }
        InterfaceInputRequest::EyedropperKindOperatorId { eyedropper_kind } => {
            InterfaceInputReply::EyedropperKindOperatorId(eyedropper_kind.operator_id().to_owned())
        }
    }
}
