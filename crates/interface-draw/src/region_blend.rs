pub const REGION_BLEND_SECONDS: f32 = 0.22;
pub const REGION_BLEND_STEP_SECONDS: f32 = 1.0 / 60.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RegionBlend {
    pub steps: u32,
    pub hides: bool,
}

impl RegionBlend {
    pub fn starting(hides: bool) -> Self {
        Self { steps: 0, hides }
    }

    pub fn elapsed_seconds(&self) -> f32 {
        self.steps as f32 * REGION_BLEND_STEP_SECONDS
    }

    pub fn alpha(&self) -> f32 {
        let run = self.elapsed_seconds() / REGION_BLEND_SECONDS;
        let shown = match self.hides {
            true => 0.9 - REGION_BLEND_STEP_SECONDS - run,
            false => run,
        };

        shown.clamp(0.0, 1.0)
    }

    pub fn is_done(&self) -> bool {
        self.elapsed_seconds() > REGION_BLEND_SECONDS
    }

    pub fn stepped(self) -> Option<Self> {
        let next = Self { steps: self.steps + 1, ..self };

        (!next.is_done()).then_some(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_region_fading_in_starts_clear_and_ends_opaque() {
        let starting = RegionBlend::starting(false);

        assert_eq!(starting.alpha(), 0.0);
        assert!(!starting.is_done());

        let mut running = starting;

        while let Some(next) = running.stepped() {
            running = next;
        }

        assert!(running.alpha() > 0.9, "{}", running.alpha());
        assert_eq!(running.stepped(), None);
    }

    #[test]
    fn a_region_fading_out_starts_near_opaque_and_reaches_clear() {
        let starting = RegionBlend::starting(true);

        assert!((starting.alpha() - (0.9 - REGION_BLEND_STEP_SECONDS)).abs() < 1.0e-6);

        let mut running = starting;

        while let Some(next) = running.stepped() {
            running = next;
        }

        assert_eq!(running.alpha(), 0.0);
    }

    #[test]
    fn a_blend_runs_for_the_references_two_hundred_and_twenty_milliseconds() {
        let mut running = RegionBlend::starting(false);
        let mut steps = 0;

        while let Some(next) = running.stepped() {
            running = next;
            steps += 1;
        }

        assert_eq!(steps, 13);
        assert!(running.elapsed_seconds() <= REGION_BLEND_SECONDS);
    }
}
