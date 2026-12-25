use melyth_interface_draw::point_rect::PointRect;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PaintTally {
    pub composes: u64,
    pub reused_composes: u64,
    pub areas_shown: u64,
    pub areas_relaid: u64,
    pub items_composed: u64,
    pub window_square_points: f64,
    pub relaid_square_points: f64,
}

impl PaintTally {
    pub fn noted_compose(&mut self, window: PointRect, relaid: &[PointRect], shown: usize, items: usize) {
        self.composes += 1;
        self.areas_shown += shown as u64;
        self.areas_relaid += relaid.len() as u64;
        self.items_composed += items as u64;
        self.window_square_points += f64::from(window.width.max(0.0)) * f64::from(window.height.max(0.0));
        self.relaid_square_points +=
            relaid.iter().map(|rect| f64::from(rect.width.max(0.0)) * f64::from(rect.height.max(0.0))).sum::<f64>();
    }

    pub fn noted_reuse(&mut self) {
        self.reused_composes += 1;
    }

    pub fn needed_share(&self) -> f64 {
        if self.window_square_points <= 0.0 {
            return 0.0;
        }

        (self.relaid_square_points / self.window_square_points).clamp(0.0, 1.0)
    }

    pub fn painted_share(&self) -> f64 {
        if self.composes == 0 { 0.0 } else { 1.0 }
    }

    pub fn overpaint(&self) -> f64 {
        let needed = self.needed_share();

        if needed <= 0.0 { 0.0 } else { 1.0 / needed }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_share_needed_is_the_relaid_areas_against_the_window() {
        let window = PointRect::new(0.0, 0.0, 1000.0, 1000.0);
        let mut tally = PaintTally::default();

        tally.noted_compose(window, &[PointRect::new(0.0, 0.0, 100.0, 100.0)], 4, 900);

        assert!((tally.needed_share() - 0.01).abs() < 1e-9, "{}", tally.needed_share());
        assert!((tally.overpaint() - 100.0).abs() < 1e-6, "{}", tally.overpaint());
        assert_eq!(tally.painted_share(), 1.0);
    }

    #[test]
    fn a_reused_compose_paints_nothing_and_is_counted_apart() {
        let mut tally = PaintTally::default();

        tally.noted_reuse();

        assert_eq!(tally.composes, 0);
        assert_eq!(tally.reused_composes, 1);
        assert_eq!(tally.needed_share(), 0.0);
    }
}
