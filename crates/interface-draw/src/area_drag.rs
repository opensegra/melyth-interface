#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AreaDragStep {
    Press,
    Drag,
    Release,
}

impl AreaDragStep {
    fn word(self) -> &'static str {
        match self {
            AreaDragStep::Press => "press",
            AreaDragStep::Drag => "drag",
            AreaDragStep::Release => "release",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AreaDrag {
    pub control_id: String,
    pub step: AreaDragStep,
    pub x: f32,
    pub y: f32,
    pub from_x: f32,
    pub from_y: f32,
    pub width_points: f32,
    pub height_points: f32,
    pub gesture: u64,
}

impl AreaDrag {
    pub fn operator_id(&self) -> String {
        format!(
            "{}@{}:{}:{}:{}:{}:{}:{}:{}",
            self.control_id,
            self.step.word(),
            self.x,
            self.y,
            self.from_x,
            self.from_y,
            self.width_points,
            self.height_points,
            self.gesture
        )
    }

    pub fn parse(id: &str) -> Option<Self> {
        let (control_id, rest) = id.rsplit_once('@')?;
        let mut fields = rest.split(':');
        let word = fields.next()?;
        let step = [AreaDragStep::Press, AreaDragStep::Drag, AreaDragStep::Release]
            .into_iter()
            .find(|step| step.word() == word)?;
        let x = fields.next()?.parse().ok()?;
        let y = fields.next()?.parse().ok()?;
        let from_x = fields.next()?.parse().ok()?;
        let from_y = fields.next()?.parse().ok()?;
        let width_points = fields.next()?.parse().ok()?;
        let height_points = fields.next()?.parse().ok()?;
        let gesture = fields.next()?.parse().ok()?;

        fields.next().is_none().then(|| Self {
            control_id: control_id.to_owned(),
            step,
            x,
            y,
            from_x,
            from_y,
            width_points,
            height_points,
            gesture,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_area_drag_round_trips_through_its_operator_id() {
        let drag = AreaDrag {
            control_id: "colour_ramp.texture.3".to_owned(),
            step: AreaDragStep::Drag,
            x: 0.25,
            y: 0.5,
            from_x: 0.2,
            from_y: 0.5,
            width_points: 200.0,
            height_points: 24.0,
            gesture: 9,
        };

        assert_eq!(AreaDrag::parse(&drag.operator_id()), Some(drag));
        assert_eq!(AreaDrag::parse("colour_ramp.texture.3"), None);
    }
}
