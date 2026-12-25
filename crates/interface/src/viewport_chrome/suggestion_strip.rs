use crate::glyph_atlas::text_measure::TextMeasure;
use std::collections::HashMap;

use crate::layout::header_strip::{EDGE_INSET_POINTS, HEADER_HEIGHT_POINTS, HeaderShown};
use crate::layout::kept_header::{KeptHeader, header_shape_of, lay_out_kept_header};
use crate::panels::panel_row::PanelLayout;
use crate::panels::row_look::RowLook;
use melyth_interface_draw::point_rect::PointRect;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_foundation::interface_theme::space_colours::SpaceKind;

use crate::viewport_chrome::chrome_canvas::ChromeCanvas;
use crate::viewport_chrome::chrome_command::ChromeCommand;
use crate::viewport_chrome::chrome_forms::{ChromeButton, buttons_panel};
use crate::viewport_chrome::header_layout::shown_states;
use crate::viewport_chrome::suggested_steps::{SuggestedForm, SuggestedStep, SuggestedSteps};

const BOTTOM_INSET_POINTS: f32 = 10.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SuggestionStrip {
    kept: KeptHeader,
    held_shape: Option<u64>,
    band_width_points: f32,
    dismissed_shape: Option<u64>,
}

impl SuggestionStrip {
    pub fn shows(&self, suggested: &SuggestedSteps) -> bool {
        suggested.offers_anything() && self.dismissed_shape != Some(suggestion_shape(suggested))
    }

    pub fn dismiss(&mut self, suggested: &SuggestedSteps) -> bool {
        if !self.shows(suggested) {
            return false;
        }

        self.dismissed_shape = Some(suggestion_shape(suggested));

        true
    }
}

pub fn suggestion_shape(suggested: &SuggestedSteps) -> u64 {
    header_shape_of(suggested)
}

fn offered_step(step: &SuggestedStep, ghosted: bool) -> ChromeButton {
    let look = if ghosted { RowLook::PLAIN.flat().dimmed() } else { RowLook::PLAIN.flat() };
    let operation = ChromeCommand::ApplyHeldAction { index: step.held }.into();

    ChromeButton::new(operation, &step.label, None).told(&step.why).looking(look)
}

fn suggestion_panel(suggested: &SuggestedSteps) -> PanelLayout {
    let buttons: Vec<ChromeButton> = match suggested.form {
        SuggestedForm::Script => suggested.script.iter().map(|script| offered_step(script, false)).collect(),
        SuggestedForm::Steps => {
            suggested.steps.iter().enumerate().map(|(place, step)| offered_step(step, place > 0)).collect()
        }
    };

    buttons_panel(&buttons)
}

fn band_rect(scene: PointRect, width_points: f32) -> PointRect {
    let width = width_points.min(scene.width);
    let left = (scene.x + 0.5 * (scene.width - width)).floor();
    let top = (scene.max_y() - BOTTOM_INSET_POINTS - HEADER_HEIGHT_POINTS).floor().max(scene.y);

    PointRect::new(left, top, width, HEADER_HEIGHT_POINTS)
}

fn measured_band_width(
    kept: &mut KeptHeader,
    scene: PointRect,
    theme: &InterfaceTheme,
    atlas: &mut TextMeasure,
) -> f32 {
    let probe = PointRect::new(scene.x, scene.y, scene.width, HEADER_HEIGHT_POINTS);
    let laid = lay_out_kept_header(probe, kept, HeaderShown::in_space(SpaceKind::View3d), theme, atlas);

    (laid.content_width_points + 2.0 * EDGE_INSET_POINTS).ceil()
}

pub fn lay_out_suggestion_strip(
    canvas: &mut ChromeCanvas<'_>,
    strip: &mut SuggestionStrip,
    suggested: &SuggestedSteps,
    scene: PointRect,
) -> Option<PointRect> {
    if !strip.shows(suggested) || scene.width <= 0.0 || scene.height < HEADER_HEIGHT_POINTS {
        return None;
    }

    let shape = suggestion_shape(suggested);

    if strip.held_shape != Some(shape) {
        strip.held_shape = Some(shape);
        strip.kept.hold_rows(suggestion_panel(suggested).body, HashMap::new(), canvas.theme, canvas.atlas);

        let width = measured_band_width(&mut strip.kept, scene, canvas.theme, canvas.atlas);

        strip.band_width_points = width;
    }

    let bar = band_rect(scene, strip.band_width_points);
    let states = shown_states(canvas);
    let hovered = strip.kept.show_states(&states);
    let shown = HeaderShown { scrolled_points: 0.0, hovered: hovered.as_deref(), space: SpaceKind::View3d };
    let laid = lay_out_kept_header(bar, &mut strip.kept, shown, canvas.theme, canvas.atlas);

    canvas.draw.items.extend(laid.draw.items);

    canvas.hits.targets.extend(laid.targets);

    Some(bar)
}

#[cfg(test)]
mod tests {
    use crate::glyph_atlas::GlyphAtlas;
    use crate::hit_path::hit_list::HitAction;
    use melyth_interface_draw::draw_list::DrawItem;

    use super::*;
    use crate::layout::default_theme::default_theme;
    use crate::layout::widget_identity::widget_id_of;
    use crate::viewport_chrome::chrome_press::ChromeWidgetStates;

    const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
    const SCENE: PointRect = PointRect { x: 0.0, y: 26.0, width: 1200.0, height: 774.0 };

    fn system_atlas() -> GlyphAtlas {
        let font_bytes = std::fs::read(SYSTEM_FONT_PATH).unwrap_or_default();

        GlyphAtlas::new(&font_bytes, 2.0).unwrap_or_else(|error| panic!("the system font is needed: {error}"))
    }

    fn step(label: &str, held: usize) -> SuggestedStep {
        SuggestedStep { label: label.to_owned(), why: format!("{label} is what the project asks for next"), held }
    }

    fn offered_steps() -> SuggestedSteps {
        SuggestedSteps {
            form: SuggestedForm::Steps,
            steps: vec![step("New Material", 0), step("Add Armature", 1)],
            script: None,
        }
    }

    fn offered_script() -> SuggestedSteps {
        SuggestedSteps {
            form: SuggestedForm::Script,
            steps: offered_steps().steps,
            script: Some(SuggestedStep {
                label: "Run 2 Steps".to_owned(),
                why: "New Material, then Add Armature, as one undo step".to_owned(),
                held: 0,
            }),
        }
    }

    struct LaidOutStrip {
        band: Option<PointRect>,
        canvas_actions: Vec<HitAction>,
        control_ids: Vec<String>,
        tooltips: Vec<Option<String>>,
        operator_ids: Vec<String>,
        text_runs: Vec<String>,
    }

    fn lay_out_once(
        strip: &mut SuggestionStrip,
        suggested: &SuggestedSteps,
        states: ChromeWidgetStates,
        atlas: &mut GlyphAtlas,
    ) -> LaidOutStrip {
        let theme = default_theme();
        let mut canvas = ChromeCanvas::new(states, &theme, atlas);
        let band = lay_out_suggestion_strip(&mut canvas, strip, suggested, SCENE);
        let text_runs = canvas
            .draw
            .items
            .iter()
            .filter_map(|drawn| match drawn {
                DrawItem::Text(run) => Some(run.text.clone()),
                _ => None,
            })
            .collect();

        LaidOutStrip {
            band,
            canvas_actions: canvas.hits.targets.iter().map(|target| target.action.clone()).collect(),
            control_ids: canvas.hits.targets.iter().map(|target| target.control_id.clone()).collect(),
            tooltips: canvas.hits.targets.iter().map(|target| target.tooltip.clone()).collect(),
            operator_ids: canvas
                .hits
                .targets
                .iter()
                .map(|target| match &target.action {
                    HitAction::RunOperator { operation } => operation.control_id(),
                    other => format!("{other:?}"),
                })
                .collect(),
            text_runs,
        }
    }

    #[test]
    fn the_strip_names_one_control_per_offered_step_with_its_why_as_the_tooltip() {
        let mut atlas = system_atlas();
        let mut strip = SuggestionStrip::default();
        let suggested = offered_steps();
        let laid = lay_out_once(&mut strip, &suggested, ChromeWidgetStates::default(), &mut atlas);
        let band = laid.band.unwrap_or_else(|| panic!("the strip was not laid out"));

        assert_eq!(
            laid.control_ids,
            [
                ChromeCommand::ApplyHeldAction { index: 0 }.operator_id(),
                ChromeCommand::ApplyHeldAction { index: 1 }.operator_id()
            ]
        );
        assert_eq!(
            laid.tooltips,
            [
                Some("New Material is what the project asks for next".to_owned()),
                Some("Add Armature is what the project asks for next".to_owned()),
            ]
        );
        assert_eq!(laid.text_runs, ["New Material", "Add Armature"], "the order is the one the engine ranked");
        assert!(band.max_y() <= SCENE.max_y(), "the strip sits inside the scene: {band:?}");
        assert!(band.width < SCENE.width, "the strip is a small band, not a bar across the view: {band:?}");
    }

    #[test]
    fn a_click_on_a_step_asks_for_that_step_s_action_and_nothing_asks_without_one() {
        let mut atlas = system_atlas();
        let mut strip = SuggestionStrip::default();
        let suggested = offered_steps();
        let laid = lay_out_once(&mut strip, &suggested, ChromeWidgetStates::default(), &mut atlas);

        let first = ChromeCommand::ApplyHeldAction { index: 0 }.operator_id();
        let second = ChromeCommand::ApplyHeldAction { index: 1 }.operator_id();

        assert_eq!(laid.operator_ids, [first.clone(), second.clone()]);
        assert_eq!(
            laid.canvas_actions,
            [
                HitAction::RunOperator { operation: ChromeCommand::ApplyHeldAction { index: 0 }.into() },
                HitAction::RunOperator { operation: ChromeCommand::ApplyHeldAction { index: 1 }.into() },
            ],
            "a press only runs on release, so hovering or pressing applies nothing"
        );
    }

    #[test]
    fn the_script_form_offers_one_plan_button() {
        let mut atlas = system_atlas();
        let mut strip = SuggestionStrip::default();
        let suggested = offered_script();
        let laid = lay_out_once(&mut strip, &suggested, ChromeWidgetStates::default(), &mut atlas);

        assert_eq!(laid.control_ids, [ChromeCommand::ApplyHeldAction { index: 0 }.operator_id()]);
        assert_eq!(laid.text_runs, ["Run 2 Steps"]);
        assert_eq!(
            laid.operator_ids[0],
            ChromeCommand::ApplyHeldAction { index: 0 }.operator_id(),
            "the plan button names the held action the chrome kept for it"
        );
        assert_eq!(
            laid.tooltips[0],
            Some("New Material, then Add Armature, as one undo step".to_owned()),
            "the tooltip is how the plan is read before it is run"
        );
    }

    #[test]
    fn nothing_offered_draws_no_strip_and_a_dismissal_hides_what_was_offered() {
        let mut atlas = system_atlas();
        let mut strip = SuggestionStrip::default();
        let empty = SuggestedSteps::default();
        let nothing = lay_out_once(&mut strip, &empty, ChromeWidgetStates::default(), &mut atlas);

        assert_eq!(nothing.band, None);
        assert!(nothing.control_ids.is_empty());
        assert!(!strip.dismiss(&empty), "there is nothing to dismiss");

        let suggested = offered_steps();

        lay_out_once(&mut strip, &suggested, ChromeWidgetStates::default(), &mut atlas);

        assert!(strip.dismiss(&suggested));

        let dismissed = lay_out_once(&mut strip, &suggested, ChromeWidgetStates::default(), &mut atlas);

        assert_eq!(dismissed.band, None, "Esc leaves the view clear");
        assert!(dismissed.control_ids.is_empty());

        let moved_on = SuggestedSteps { steps: vec![step("Shade Smooth", 0)], ..suggested };
        let offered_again = lay_out_once(&mut strip, &moved_on, ChromeWidgetStates::default(), &mut atlas);

        assert!(offered_again.band.is_some(), "a dismissal holds for what was dismissed, not for what comes next");
    }

    #[test]
    fn the_strip_measures_its_labels_once_and_keeps_them_while_the_suggestions_hold() {
        let mut atlas = system_atlas();
        let mut strip = SuggestionStrip::default();
        let suggested = offered_steps();

        lay_out_once(&mut strip, &suggested, ChromeWidgetStates::default(), &mut atlas);

        let measured = strip.kept.measured_widths().as_ptr();
        let held = strip.kept.items().as_ptr();
        let band = strip.band_width_points;
        let hovered = ChromeWidgetStates {
            hovered: Some(widget_id_of(&ChromeCommand::ApplyHeldAction { index: 1 }.operator_id())),
            ..ChromeWidgetStates::default()
        };

        lay_out_once(&mut strip, &suggested, hovered, &mut atlas);

        assert_eq!(strip.kept.measured_widths().as_ptr(), measured, "the labels were measured again");
        assert_eq!(strip.kept.items().as_ptr(), held, "the item list was built again");
        assert_eq!(strip.band_width_points, band);

        let moved_on = SuggestedSteps { steps: vec![step("Shade Smooth", 0)], ..suggested };

        lay_out_once(&mut strip, &moved_on, ChromeWidgetStates::default(), &mut atlas);

        assert_eq!(strip.kept.items().len(), 1, "new suggestions are a new list");
    }
}
