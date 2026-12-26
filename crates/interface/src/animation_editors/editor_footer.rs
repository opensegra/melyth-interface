use melyth_interface_draw::point_rect::PointRect;

use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::animation_snapshot::AnimationEditorsSnapshot;
use crate::animation_editors::header_rows::reference_mode;
use crate::layout::header_side::HeaderSide;
use crate::timeline::playback_footer::{FooterCanvas, FooterSpace, PlaybackFrames, ShownDriver, lay_out_footer};
use crate::timeline::playback_footer_controls::FooterControls;

const SCRIPTED: &str = "scripted";

#[derive(Clone)]
pub struct EditorFooter {
    pub controls: FooterControls,
    side: Option<HeaderSide>,
}

impl EditorFooter {
    pub fn hidden() -> EditorFooter {
        EditorFooter { controls: FooterControls::new(), side: None }
    }

    pub fn side(&self) -> Option<HeaderSide> {
        self.side
    }

    pub fn set_side(&mut self, side: Option<HeaderSide>) -> bool {
        let changed = side != self.side;

        self.side = side;

        changed
    }

    pub fn lay_out(
        &mut self,
        canvas: &mut FooterCanvas<'_>,
        footer: Option<PointRect>,
        (editor, snapshot): (AnimationEditorKind, &AnimationEditorsSnapshot),
    ) {
        let frames = PlaybackFrames {
            current_frame: snapshot.current_frame,
            frame_start: snapshot.frame_start,
            frame_end: snapshot.frame_end,
            frames_per_second: snapshot.frames_per_second,
            use_preview_range: snapshot.use_preview_range,
        };
        let space = footer_space_of(editor, snapshot);

        lay_out_footer(canvas, footer.unwrap_or_default(), &space, (frames, &snapshot.playback), &mut self.controls);
    }
}

fn footer_space_of(editor: AnimationEditorKind, snapshot: &AnimationEditorsSnapshot) -> FooterSpace {
    match editor {
        AnimationEditorKind::DopeSheet => FooterSpace::DopeSheet { mode: reference_mode(editor, &snapshot.header) },
        AnimationEditorKind::Graph => FooterSpace::Curves,
        AnimationEditorKind::Drivers => FooterSpace::Drivers { driver: shown_driver_of(snapshot) },
        AnimationEditorKind::NonlinearAnimation => FooterSpace::NonlinearAnimation,
    }
}

fn shown_driver_of(snapshot: &AnimationEditorsSnapshot) -> Option<ShownDriver> {
    let curve = snapshot.sidebar.active_curve.as_ref()?;
    let driver = snapshot.sidebar.driver.as_ref()?;
    let is_scripted = driver.kind == SCRIPTED && !driver.expression.is_empty();

    Some(ShownDriver {
        owner_name: curve.owner_name.clone(),
        path: curve.path.clone(),
        variable_count: driver.variables.len(),
        expression: is_scripted.then(|| driver.expression.clone()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animation_editors::sidebar_facts::{ActiveCurveFacts, DriverFacts, SidebarFacts};

    #[test]
    fn the_drivers_footer_shows_the_expression_of_a_scripted_driver_only() {
        let shown = |kind: &str| {
            let sidebar = SidebarFacts {
                active_curve: Some(ActiveCurveFacts {
                    owner_name: "Cube".to_owned(),
                    path: "location".to_owned(),
                    ..ActiveCurveFacts::default()
                }),
                driver: Some(DriverFacts {
                    kind: kind.to_owned(),
                    expression: "var".to_owned(),
                    ..DriverFacts::default()
                }),
                ..SidebarFacts::default()
            };

            shown_driver_of(&AnimationEditorsSnapshot { sidebar, ..AnimationEditorsSnapshot::default() })
                .and_then(|driver| driver.expression)
        };

        assert_eq!(shown("scripted").as_deref(), Some("var"));
        assert_eq!(shown("average"), None);
    }
}
