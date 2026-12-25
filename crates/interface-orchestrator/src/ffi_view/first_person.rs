use std::time::Instant;

use glam::{Vec2, Vec3};
use melyth_action_values::document::part::id::PartId;
use melyth_actions::render_viewport_tools::{Walk, WalkCommand, WalkDirection, WalkMemory, WalkSettings};

use crate::ffi_view::first_person_state::{FirstPerson, FirstPersonRefusal, FirstPersonViewStatus, Navigator};
use crate::ffi_view::view::view_core::View;
use crate::fly_navigation::{Fly, FlyCommand, FlyDirection};
use melyth_render::view_engine_session::ViewEngineSession;

pub enum FirstPersonInput {
    Walk(WalkCommand),
    Fly(FlyCommand),
}

pub fn decoded_input(code: u32, on: bool) -> Option<FirstPersonInput> {
    let walk_direction = |index: u32| {
        [
            WalkDirection::Forward,
            WalkDirection::Backward,
            WalkDirection::Left,
            WalkDirection::Right,
            WalkDirection::Up,
            WalkDirection::Down,
            WalkDirection::LocalUp,
            WalkDirection::LocalDown,
        ]
        .get(index as usize)
        .copied()
    };
    let fly_direction = |index: u32| {
        [
            FlyDirection::Forward,
            FlyDirection::Backward,
            FlyDirection::Left,
            FlyDirection::Right,
            FlyDirection::Up,
            FlyDirection::Down,
        ]
        .get(index as usize)
        .copied()
    };

    Some(match code {
        0..=7 => FirstPersonInput::Walk(WalkCommand::Hold(walk_direction(code)?, on)),
        10 => FirstPersonInput::Walk(WalkCommand::Fast(on)),
        11 => FirstPersonInput::Walk(WalkCommand::Slow(on)),
        12 => FirstPersonInput::Walk(WalkCommand::Jump(on)),
        13 => FirstPersonInput::Walk(WalkCommand::Teleport),
        14 => FirstPersonInput::Walk(WalkCommand::ToggleGravity),
        15 => FirstPersonInput::Walk(WalkCommand::Accelerate),
        16 => FirstPersonInput::Walk(WalkCommand::Decelerate),
        17 => FirstPersonInput::Walk(WalkCommand::IncreaseJump),
        18 => FirstPersonInput::Walk(WalkCommand::DecreaseJump),
        19 => FirstPersonInput::Walk(WalkCommand::AxisLockZ),
        30..=35 => FirstPersonInput::Fly(FlyCommand::Steer(fly_direction(code - 30)?)),
        36 => FirstPersonInput::Fly(FlyCommand::Accelerate),
        37 => FirstPersonInput::Fly(FlyCommand::Decelerate),
        38 => FirstPersonInput::Fly(FlyCommand::Pan(on)),
        39 => FirstPersonInput::Fly(FlyCommand::AxisLockX),
        40 => FirstPersonInput::Fly(FlyCommand::AxisLockZ),
        41 => FirstPersonInput::Fly(FlyCommand::Precision(on)),
        42 => FirstPersonInput::Fly(FlyCommand::FreeLook(on)),
        _ => return None,
    })
}

impl View {
    pub fn begin_first_person(
        &mut self,
        session: &mut dyn ViewEngineSession,
        flies: bool,
        settings: WalkSettings,
        memory: &mut WalkMemory,
    ) -> Result<(), FirstPersonRefusal> {
        if self.first_person.is_some() {
            return Err(FirstPersonRefusal::AlreadyNavigating);
        }
        if self.locks_rotation() {
            return Err(FirstPersonRefusal::RotationLocked);
        }
        if self.lock_target_is_set() && !self.is_through_camera() {
            return Err(FirstPersonRefusal::OffsetLocked);
        }

        self.flight = None;

        let before = self.camera;
        let camera_object = self.looked_through_camera(session).map(|camera| {
            self.next_lock_gesture();

            (camera, self.through.lock_gesture)
        });
        let size = self.size_pixels();
        let frame_pixels = match (camera_object, self.shown_frame()) {
            (Some(_), Some(frame)) => {
                let to_pixels = |ndc: Vec2| Vec2::new((ndc.x + 1.0) * 0.5 * size.x, (1.0 - ndc.y) * 0.5 * size.y);
                let (first, second) = (to_pixels(frame.low), to_pixels(frame.high));

                (first.min(second), (first.max(second) - first.min(second)))
            }
            _ => (Vec2::ZERO, size),
        };

        if camera_object.is_none() {
            self.camera.orthographic = false;
            self.camera.axis_view = None;
        }

        let (eye, rotation) = (self.camera.eye(), self.camera.rotation);
        let navigator = if flies {
            Navigator::Fly(Fly::begin(eye, rotation, frame_pixels.0, frame_pixels.1, 0.0))
        } else {
            Navigator::Walk(Walk::begin(eye, rotation, settings, memory, session.scene_grid_metres(), 0.0))
        };

        self.first_person =
            Some(FirstPerson { navigator, started: Instant::now(), before, camera_object, frame_pixels });

        Ok(())
    }

    pub fn steer_first_person(
        &mut self,
        session: &mut dyn ViewEngineSession,
        input: FirstPersonInput,
        memory: &mut WalkMemory,
    ) -> bool {
        let Some(first_person) = self.first_person.as_mut() else { return false };

        let now = first_person.seconds();

        match (&mut first_person.navigator, input) {
            (Navigator::Walk(walk), FirstPersonInput::Walk(command)) => {
                walk.command(command, memory, now, &mut |origin, direction| {
                    session.surface_hit_and_normal(origin, direction)
                });
            }
            (Navigator::Fly(fly), FirstPersonInput::Fly(command)) => fly.command(command, now),
            _ => return false,
        }

        true
    }

    pub fn point_first_person(&mut self, pointer_pixels: Vec2, delta_pixels: Vec2) {
        match self.first_person.as_mut().map(|first_person| &mut first_person.navigator) {
            Some(Navigator::Walk(walk)) => walk.look(delta_pixels),
            Some(Navigator::Fly(fly)) => fly.point_at(pointer_pixels),
            None => {}
        }
    }

    pub fn advance_first_person(&mut self, session: &mut dyn ViewEngineSession, memory: &WalkMemory) -> (bool, bool) {
        let Some(first_person) = self.first_person.as_mut() else { return (false, false) };

        let now = first_person.seconds();
        let (moved, keeps_moving) = match &mut first_person.navigator {
            Navigator::Walk(walk) => {
                let moved = walk
                    .advance(memory, now, &mut |origin, direction| session.surface_hit_and_normal(origin, direction));

                (moved, walk.keeps_moving())
            }
            Navigator::Fly(fly) => (fly.advance(now), true),
        };
        let (eye, rotation) = first_person.pose();
        let camera_object = first_person.camera_object;

        if moved {
            self.show_first_person_pose(session, eye, rotation, camera_object);
        }

        (moved, keeps_moving)
    }

    fn show_first_person_pose(
        &mut self,
        session: &mut dyn ViewEngineSession,
        eye: Vec3,
        rotation: glam::Quat,
        camera_object: Option<(PartId, u64)>,
    ) {
        if let Some((camera, gesture)) = camera_object {
            session.move_camera_with_view(camera, (eye, rotation), gesture);

            self.synced_revision = None;

            return;
        }

        self.camera.rotation = rotation;
        self.camera.target = eye - rotation * Vec3::Z * self.camera.distance;
    }

    pub fn end_first_person(&mut self, session: &mut dyn ViewEngineSession, confirm: bool) -> bool {
        let Some(first_person) = self.first_person.take() else { return false };

        let label = match first_person.navigator {
            Navigator::Walk(_) => "Walk Navigation",
            Navigator::Fly(_) => "Fly Navigation",
        };

        match (first_person.camera_object, confirm) {
            (Some((_, gesture)), true) => session.relabel_gesture(gesture, label),
            (Some((_, gesture)), false) => session.cancel_gesture(gesture),
            (None, true) => {}
            (None, false) => self.camera = first_person.before,
        }

        self.synced_revision = None;

        true
    }

    pub fn first_person_status(&self, memory: &WalkMemory) -> Option<FirstPersonViewStatus> {
        let first_person = self.first_person.as_ref()?;
        let (low, size) = first_person.frame_pixels;
        let frame = [low.x, low.y, low.x + size.x, low.y + size.y];

        Some(match &first_person.navigator {
            Navigator::Walk(walk) => FirstPersonViewStatus::Walk {
                frame,
                status: walk.status(),
                base_speed: memory.base_speed(),
                jump_height: memory.jump_height(),
            },
            Navigator::Fly(fly) => {
                let centre = fly.centre_pixels();

                FirstPersonViewStatus::Fly { frame, status: fly.status(), centre: [centre.x, centre.y] }
            }
        })
    }
}
