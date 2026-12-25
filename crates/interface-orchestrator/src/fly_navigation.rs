use glam::{Quat, Vec2, Vec3};

use melyth_actions::render_gpu_core::upright_correction::UprightCorrection;

const ROTATE_FACTOR: f32 = 10.0;
const SMOOTHING: f32 = 20.0;
const LONGEST_CORRECTION_STEP_SECONDS: f32 = 0.05;
const PAN_FACTOR: f32 = 200.0;
const LEVEL_TO_START_LOCKED: f32 = 0.1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlyDirection {
    Forward,
    Backward,
    Left,
    Right,
    Up,
    Down,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlyCommand {
    Steer(FlyDirection),
    Accelerate,
    Decelerate,
    Pan(bool),
    AxisLockX,
    AxisLockZ,
    Precision(bool),
    FreeLook(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AxisLock {
    Off,
    Idle,
    Active,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlyStatus {
    pub speed: f32,
    pub panning: bool,
    pub precision: bool,
    pub free_look: bool,
    pub axis_lock_x: bool,
    pub axis_lock_z: bool,
}

pub struct Fly {
    pub eye: Vec3,
    pub rotation: Quat,
    grid: f32,
    speed: f32,
    axis: Option<usize>,
    panning: bool,
    precision: bool,
    free_look: bool,
    lock_x: AxisLock,
    lock_z: AxisLock,
    level_x: UprightCorrection,
    level_z: UprightCorrection,
    centre_pixels: Vec2,
    size_pixels: Vec2,
    pointer_pixels: Vec2,
    last_step: Vec3,
    last_seconds: f64,
    last_wheel_seconds: f64,
}

impl Fly {
    pub fn begin(eye: Vec3, rotation: Quat, frame_low: Vec2, frame_size: Vec2, now_seconds: f64) -> Self {
        let centre = frame_low + frame_size * 0.5;
        let level = (rotation * Vec3::X).y.abs() < LEVEL_TO_START_LOCKED;

        Self {
            eye,
            rotation,
            grid: 1.0,
            speed: 0.0,
            axis: Some(2),
            panning: false,
            precision: false,
            free_look: false,
            lock_x: AxisLock::Off,
            lock_z: if level { AxisLock::Idle } else { AxisLock::Off },
            level_x: UprightCorrection { momentum: 0.0 },
            level_z: UprightCorrection { momentum: 0.0 },
            centre_pixels: centre,
            size_pixels: frame_size.max(Vec2::ONE),
            pointer_pixels: centre,
            last_step: Vec3::ZERO,
            last_seconds: now_seconds,
            last_wheel_seconds: now_seconds,
        }
    }

    pub fn centre_pixels(&self) -> Vec2 {
        self.centre_pixels
    }

    pub fn status(&self) -> FlyStatus {
        FlyStatus {
            speed: self.speed,
            panning: self.panning,
            precision: self.precision,
            free_look: self.free_look,
            axis_lock_x: self.lock_x != AxisLock::Off,
            axis_lock_z: self.lock_z != AxisLock::Off,
        }
    }

    pub fn point_at(&mut self, pointer_pixels: Vec2) {
        self.pointer_pixels = pointer_pixels;
    }

    fn steer(&mut self, axis: usize, sign: f32) {
        if self.axis == Some(axis) && self.speed * sign < 0.0 {
            self.axis = None;
            return;
        }

        if self.speed * sign < 0.0 {
            self.speed = -self.speed;
        } else if self.axis == Some(axis) {
            self.speed += self.grid * sign;
        }

        self.axis = Some(axis);
    }

    fn change_speed(&mut self, sign: f32, now_seconds: f64) {
        if self.axis.is_none() {
            self.axis = Some(2);
            self.speed = self.speed.abs() * sign;
        }

        let since_wheel = ((now_seconds - self.last_wheel_seconds) as f32).min(0.5);
        let step = 1.0 + (10.0 - 20.0 * since_wheel);

        self.last_wheel_seconds = now_seconds;

        if self.speed * sign < 0.0 {
            self.speed = 0.0;
        } else {
            self.speed += sign * self.grid * step * if self.precision { 0.1 } else { 1.0 };
        }
    }

    pub fn command(&mut self, command: FlyCommand, now_seconds: f64) {
        match command {
            FlyCommand::Steer(FlyDirection::Forward) => self.steer(2, 1.0),
            FlyCommand::Steer(FlyDirection::Backward) => self.steer(2, -1.0),
            FlyCommand::Steer(FlyDirection::Left) => self.steer(0, 1.0),
            FlyCommand::Steer(FlyDirection::Right) => self.steer(0, -1.0),
            FlyCommand::Steer(FlyDirection::Down) => self.steer(1, 1.0),
            FlyCommand::Steer(FlyDirection::Up) => self.steer(1, -1.0),
            FlyCommand::Accelerate => self.change_speed(1.0, now_seconds),
            FlyCommand::Decelerate => self.change_speed(-1.0, now_seconds),
            FlyCommand::Pan(on) => self.panning = on,
            FlyCommand::Precision(on) => self.precision = on,
            FlyCommand::FreeLook(on) => self.free_look = on,
            FlyCommand::AxisLockX => {
                self.lock_x = if self.lock_x == AxisLock::Off { AxisLock::Active } else { AxisLock::Off };
                self.level_x.momentum = 0.0;
            }
            FlyCommand::AxisLockZ => {
                self.lock_z = if self.lock_z == AxisLock::Off { AxisLock::Active } else { AxisLock::Off };
                self.level_z.momentum = 0.0;
            }
        }
    }

    fn steering(&self) -> Vec2 {
        let margin = self.size_pixels / 20.0;
        let offset = self.pointer_pixels - self.centre_pixels;
        let outside = |offset: f32, margin: f32, size: f32| {
            let beyond = if offset > margin {
                offset - margin
            } else if offset < -margin {
                offset + margin
            } else {
                return 0.0;
            };
            let share = beyond / (size - margin * 2.0);

            share * share.abs()
        };

        Vec2::new(outside(offset.x, margin.x, self.size_pixels.x), -outside(offset.y, margin.y, self.size_pixels.y))
    }

    pub fn advance(&mut self, now_seconds: f64) -> bool {
        let steering = self.steering();
        let correcting = self.lock_x != AxisLock::Off || self.lock_z != AxisLock::Off;

        if self.speed == 0.0 && steering == Vec2::ZERO && !correcting {
            self.last_seconds = now_seconds;
            self.last_step = Vec3::ZERO;

            return false;
        }

        let seconds = (now_seconds - self.last_seconds) as f32;
        let clamped_seconds = seconds.min(LONGEST_CORRECTION_STEP_SECONDS);
        let (eye_before, rotation_before) = (self.eye, self.rotation);

        self.last_seconds = now_seconds;
        if self.precision {
            self.speed *= 1.0 - clamped_seconds;
        }

        let wanted = if self.panning {
            let precision = if self.precision { 0.1 } else { 1.0 };

            self.rotation
                * Vec3::new(steering.x * precision, steering.y * precision, 0.0)
                * (seconds * PAN_FACTOR * self.grid)
        } else {
            self.turn(steering, seconds, clamped_seconds);

            let direction = match self.axis {
                None => Vec3::ZERO,
                Some(_) if self.free_look => {
                    let previous = self.last_step.normalize_or_zero();

                    if self.speed < 0.0 { -previous } else { previous }
                }
                Some(axis) => -(self.rotation * Vec3::AXES[axis]),
            };

            direction * self.speed * seconds * 0.25
        };
        let step = wanted.lerp(self.last_step, 1.0 / (1.0 + seconds * SMOOTHING));

        self.eye += step;
        self.last_step = step;

        self.eye != eye_before || self.rotation != rotation_before
    }

    fn turn(&mut self, steering: Vec2, seconds: f32, clamped_seconds: f32) {
        let mark_turned = |lock: &mut AxisLock| {
            if *lock != AxisLock::Off {
                *lock = AxisLock::Active;
            }
        };

        if steering.y != 0.0 {
            let right = self.rotation * Vec3::X;

            self.rotation =
                (Quat::from_axis_angle(right, steering.y * seconds * ROTATE_FACTOR) * self.rotation).normalize();
            mark_turned(&mut self.lock_x);
            mark_turned(&mut self.lock_z);
            self.level_x.momentum = 0.0;
        }

        if steering.x != 0.0 {
            let upside_down = (self.rotation * Vec3::Y).y < 0.0;
            let x = if upside_down { -steering.x } else { steering.x };
            let up = if self.lock_z != AxisLock::Off { Vec3::Y } else { self.rotation * Vec3::Y };

            self.rotation = (Quat::from_axis_angle(up, -x * seconds * ROTATE_FACTOR) * self.rotation).normalize();
            mark_turned(&mut self.lock_x);
            mark_turned(&mut self.lock_z);
        }

        if self.lock_z == AxisLock::Active {
            match self.level_z.roll_toward_level(self.rotation, clamped_seconds) {
                Some(levelled) => self.rotation = levelled,
                None => {
                    self.lock_z = AxisLock::Idle;
                    self.level_z.momentum = 0.0;
                }
            }
        }

        if self.lock_x == AxisLock::Active && steering.y == 0.0 {
            match self.level_x.pitch_toward_level(self.rotation, clamped_seconds) {
                Some(levelled) => self.rotation = levelled,
                None => {
                    self.lock_x = AxisLock::Idle;
                    self.level_x.momentum = 0.0;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_actions::render_gpu_core::turntable_rotation::turntable;

    fn flyer() -> Fly {
        Fly::begin(Vec3::ZERO, turntable(0.0, 0.0), Vec2::ZERO, Vec2::new(400.0, 300.0), 0.0)
    }

    fn fly_for(fly: &mut Fly, seconds: f64) {
        let mut now = fly.last_seconds;
        let end = now + seconds;

        while now < end {
            now += 0.01;
            fly.advance(now);
        }
    }

    #[test]
    fn w_flies_forward_faster_each_press_and_s_against_it_pauses() {
        let mut fly = flyer();

        fly.command(FlyCommand::Steer(FlyDirection::Forward), 0.0);
        fly.command(FlyCommand::Steer(FlyDirection::Forward), 0.0);
        fly_for(&mut fly, 1.0);

        assert!(fly.eye.z < -0.1 && fly.eye.x.abs() < 1e-5, "forward along the view: {}", fly.eye);
        assert_eq!(fly.status().speed, 2.0, "each press adds a unit of speed");

        fly.command(FlyCommand::Steer(FlyDirection::Backward), 1.0);

        let paused = fly.eye;

        fly_for(&mut fly, 1.0);

        let coasted = fly.eye;

        fly_for(&mut fly, 1.0);

        assert!((coasted - paused).length() < 0.05, "pressing against the motion pauses, after a short coast");
        assert!((fly.eye - coasted).length() < 1e-6, "and then holds still: {}", fly.eye);
    }

    #[test]
    fn the_pointer_inside_the_middle_twentieth_steers_nothing_and_above_it_looks_up() {
        let mut fly = flyer();

        fly.point_at(Vec2::new(205.0, 155.0));

        assert!(!fly.advance(0.1), "inside the dead zone nothing moves");

        fly.point_at(Vec2::new(200.0, 20.0));
        fly_for(&mut fly, 0.5);

        assert!((fly.rotation * Vec3::NEG_Z).y > 0.05, "the pointer above the centre looks up");
    }

    #[test]
    fn the_wheel_speeds_up_by_more_the_faster_it_turns() {
        let (mut slow, mut fast) = (flyer(), flyer());

        slow.command(FlyCommand::Accelerate, 1.0);
        fast.command(FlyCommand::Accelerate, 0.05);

        assert!((slow.status().speed - 1.0).abs() < 1e-5, "half a second apart adds one");
        assert!(
            (fast.status().speed - 10.0).abs() < 1e-4,
            "a notch a twentieth of a second after the last adds ten: {}",
            fast.status().speed
        );
    }

    #[test]
    fn panning_moves_the_eye_sideways_with_the_pointer() {
        let mut fly = flyer();

        fly.command(FlyCommand::Pan(true), 0.0);
        fly.point_at(Vec2::new(380.0, 150.0));
        fly_for(&mut fly, 0.2);

        assert!(fly.eye.x > 0.0 && fly.eye.z.abs() < 1e-5, "pans right: {}", fly.eye);
        assert!((fly.rotation * Vec3::NEG_Z).abs_diff_eq(Vec3::NEG_Z, 1e-6), "without turning");
    }
}
