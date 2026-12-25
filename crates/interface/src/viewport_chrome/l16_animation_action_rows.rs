use melyth_action_values::document::reference::ViewKind;
use melyth_action_values::rigging::gait_kind::GaitKind;
use melyth_action_values::rigging::idle_personality::IdlePersonality;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_screen_values::l16_ui_tools::L16ViewportToolsViewState;

use crate::hit_path::pressed_operation::{OperationChoice, PressedOperation};
use crate::panels::panel_row::PanelLayout;
use crate::viewport_chrome::chrome_command::{ChromeCommand, ChromeMenu};
use crate::viewport_chrome::chrome_forms::{ChromeButton, buttons_panel};
use crate::viewport_chrome::l16_animation_row::L16AnimationRow;
use crate::viewport_chrome::l16_form_command::{
    L16FormCommand, MotionDetailSource, TcbPreset, WobblePace, WobblePreset, gait_label,
};

pub const MOTION_DETAIL_LABEL: &str = "Apply Motion Detail";
pub const DANCE_SYNC_LABEL: &str = "Sync Dance to Beats";
pub const CREATURE_PLAY_LABEL: &str = "Play Creature Motion";
pub const DRAPE_LABEL: &str = "Drape Sewing Pattern";
pub const PATTERN_SVG_LABEL: &str = "Export Pattern SVG";
pub const DOODLE_PREVIEW_LABEL: &str = "Preview Motion Doodle";
pub const BREATHING_LABEL: &str = "Add Breathing";
pub const IDLE_LABEL: &str = "Add Natural Idle";
pub const WOBBLE_LABEL: &str = "Wobble from Own Modes";
pub const MOOD_LABEL: &str = "Apply Mood from Cycles";
pub const STYLE_LABEL: &str = "Translate Style";
pub const TEXT_POSE_LABEL: &str = "Pose from Words";
pub const HAND_OVER_LABEL: &str = "Hand Over Inertially";
pub const GAIT_LABEL: &str = "Walk, Trot or Gallop";
pub const PHYSICS_WEIGHT_LABEL: &str = "Blend Physics With Keys";

const MOTION_DETAIL_MENU: &str = "l16.form.motion_detail";
const CREATURE_PLAY_MENU: &str = "l16.form.creature_play";
const BREATHING_MENU: &str = "l16.form.breathing";
const IDLE_MENU: &str = "l16.form.idle";
const WOBBLE_MENU: &str = "l16.form.wobble";
const MOOD_MENU: &str = "l16.form.mood";
const STYLE_MENU: &str = "l16.form.style";
const TEXT_POSE_MENU: &str = "l16.form.text_pose";
const HAND_OVER_MENU: &str = "l16.form.hand_over";
const GAIT_MENU: &str = "l16.form.gait";
const PHYSICS_WEIGHT_MENU: &str = "l16.form.physics_weight";
const PHYSICS_WEIGHTS: [(&str, u8); 3] = [("Keys Only", 0), ("Half and Half", 50), ("Simulation Only", 100)];
const GAITS: [GaitKind; 3] = [GaitKind::Walk, GaitKind::Trot, GaitKind::Gallop];
const TEXT_POSE_PHRASES: [&str; 8] = [
    "Stand with weight on the left leg",
    "Stand with weight on the right leg",
    "Walk with weight on the left leg",
    "Sit",
    "Crouch",
    "Wave",
    "Arms up",
    "Look left",
];
const CLIP_PREFIX: &str = "Clip: ";
const BREATHING_PRESETS: [(&str, bool, bool); 3] =
    [("Calm", true, false), ("Talking", false, true), ("After Running", false, false)];
const IDLE_PRESETS: [(&str, IdlePersonality); 3] =
    [("Calm", IdlePersonality::Calm), ("Restless", IdlePersonality::Restless), ("Tired", IdlePersonality::Tired)];

pub(super) fn form_choice(label: String, form: L16FormCommand) -> OperationChoice {
    let identifier = form.identifier();
    let tooltip = Some(form.tooltip().to_owned());

    OperationChoice {
        option: ChoiceOption { identifier, label, icon: None, tooltip, arrives: None },
        operation: ChromeCommand::RunL16Form { form }.into(),
    }
}

pub(super) fn choices_button(menu: &str, label: &str, choices: Vec<OperationChoice>) -> ChromeButton {
    let enabled = !choices.is_empty();
    let operation = PressedOperation::OpenChoices { menu: ChromeMenu::Named(menu.to_owned()), choices };

    ChromeButton::new(operation, label, None).enabled_when(enabled)
}

fn form_button(label: &str, form: L16FormCommand, enabled: bool) -> ChromeButton {
    ChromeButton::new(ChromeCommand::RunL16Form { form }.into(), label, None).enabled_when(enabled)
}

pub fn motion_detail_choices_of(tools: &L16ViewportToolsViewState) -> Vec<OperationChoice> {
    let Some(active) = tools.effort_action_name.as_deref() else { return Vec::new() };

    let actions = tools.form_action_names.iter().filter(|name| name.as_str() != active).map(|name| {
        form_choice(
            name.clone(),
            L16FormCommand::ApplyMotionDetail { source: MotionDetailSource::Action(name.clone()) },
        )
    });
    let clips = tools.motion_clips.iter().map(|clip| {
        form_choice(
            format!("{CLIP_PREFIX}{}", clip.name),
            L16FormCommand::ApplyMotionDetail { source: MotionDetailSource::Clip(clip.name.clone()) },
        )
    });

    actions.chain(clips).collect()
}

pub fn creature_play_choices_of(tools: &L16ViewportToolsViewState) -> Vec<OperationChoice> {
    tools
        .recorded_motion_names
        .iter()
        .map(|name| form_choice(name.clone(), L16FormCommand::PlayCreatureMotion { motion_action: name.clone() }))
        .collect()
}

pub fn breathing_choices_of(tools: &L16ViewportToolsViewState) -> Vec<OperationChoice> {
    if !tools.active_is_armature {
        return Vec::new();
    }

    BREATHING_PRESETS
        .into_iter()
        .map(|(label, calm, talking)| {
            form_choice(label.to_owned(), L16FormCommand::GenerateBreathing { calm, talking })
        })
        .collect()
}

pub fn wobble_choices_of(tools: &L16ViewportToolsViewState) -> Vec<OperationChoice> {
    if !tools.active_is_armature {
        return Vec::new();
    }

    let even = WobblePreset::ALL
        .into_iter()
        .map(|preset| form_choice(preset.label().to_owned(), L16FormCommand::ModalWobble { preset, pace: WobblePace::Even }));
    let varied = WobblePace::VARIED.into_iter().map(|pace| {
        let preset = WobblePreset::AllThree;

        form_choice(format!("{} · {}", preset.label(), pace.label()), L16FormCommand::ModalWobble { preset, pace })
    });

    even.chain(varied).collect()
}

pub fn gait_choices_of(tools: &L16ViewportToolsViewState) -> Vec<OperationChoice> {
    if !tools.active_is_armature {
        return Vec::new();
    }

    let in_place = GAITS
        .into_iter()
        .map(|gait| form_choice(gait_label(gait).to_owned(), L16FormCommand::LeggedGait { gait, along_path: false }));
    let along = tools.gait_path_name.iter().flat_map(|path| {
        GAITS.into_iter().map(move |gait| {
            let label = format!("{} Along {path}", gait_label(gait));

            form_choice(label, L16FormCommand::LeggedGait { gait, along_path: true })
        })
    });

    in_place.chain(along).collect()
}

pub fn physics_weight_choices_of(tools: &L16ViewportToolsViewState) -> Vec<OperationChoice> {
    let Some(weight) = tools.spring_chain_weight else { return Vec::new() };

    PHYSICS_WEIGHTS
        .into_iter()
        .filter(|(_, percent)| (f32::from(*percent) / 100.0 - weight).abs() > f32::EPSILON)
        .map(|(label, percent)| form_choice(format!("{label} ({percent}%)"), L16FormCommand::PhysicsWeight { percent }))
        .collect()
}

pub fn idle_choices_of(tools: &L16ViewportToolsViewState) -> Vec<OperationChoice> {
    if !tools.active_is_armature {
        return Vec::new();
    }

    IDLE_PRESETS
        .into_iter()
        .map(|(label, personality)| form_choice(label.to_owned(), L16FormCommand::GenerateNaturalIdle { personality }))
        .collect()
}

fn example_pairs_of(tools: &L16ViewportToolsViewState) -> Vec<(String, String)> {
    let Some(active) = tools.effort_action_name.as_deref() else { return Vec::new() };

    let examples: Vec<&String> = tools.form_action_names.iter().filter(|name| name.as_str() != active).collect();
    let mut pairs = Vec::new();

    for first in &examples {
        for second in examples.iter().filter(|second| *second != first) {
            pairs.push(((*first).clone(), (*second).clone()));
        }
    }

    pairs
}

pub fn mood_choices_of(tools: &L16ViewportToolsViewState) -> Vec<OperationChoice> {
    example_pairs_of(tools)
        .into_iter()
        .map(|(neutral_cycle, mood_cycle)| {
            form_choice(
                format!("{neutral_cycle} to {mood_cycle}"),
                L16FormCommand::ApplyMood { neutral_cycle, mood_cycle },
            )
        })
        .collect()
}

pub fn hand_over_choices_of(tools: &L16ViewportToolsViewState) -> Vec<OperationChoice> {
    let Some(active) = tools.effort_action_name.as_deref() else { return Vec::new() };

    tools
        .form_action_names
        .iter()
        .filter(|name| name.as_str() != active)
        .map(|from_action| {
            form_choice(format!("From {from_action}"), L16FormCommand::InertialHandOver { from_action: from_action.clone() })
        })
        .collect()
}

pub fn style_choices_of(tools: &L16ViewportToolsViewState) -> Vec<OperationChoice> {
    example_pairs_of(tools)
        .into_iter()
        .map(|(plain_example, styled_example)| {
            form_choice(
                format!("{plain_example} to {styled_example}"),
                L16FormCommand::TranslateStyle { plain_example, styled_example },
            )
        })
        .collect()
}

pub fn text_pose_choices_of(tools: &L16ViewportToolsViewState) -> Vec<OperationChoice> {
    if !tools.active_is_armature {
        return Vec::new();
    }

    TEXT_POSE_PHRASES
        .into_iter()
        .map(|phrase| form_choice(phrase.to_owned(), L16FormCommand::PoseFromText { prompt: phrase.to_owned() }))
        .collect()
}

fn ghost_choices(tools: &L16ViewportToolsViewState) -> Vec<OperationChoice> {
    if !tools.has_ghost_subject {
        return Vec::new();
    }

    let onions = [1, 2, 4].map(|neighbours| {
        form_choice(format!("{neighbours} before and after"), L16FormCommand::OnionSkins { neighbours, frame_step: 1 })
    });
    let stepped = [5, 10].map(|frame_step| {
        form_choice(
            format!("2 before and after · every {frame_step} frames"),
            L16FormCommand::OnionSkins { neighbours: 2, frame_step },
        )
    });
    let poses = [3, 5, 8].map(|pose_count| {
        form_choice(format!("Select {pose_count} key poses"), L16FormCommand::ActionSynopsis { pose_count })
    });
    let summaries = [ViewKind::Front, ViewKind::Left].map(|view| {
        form_choice(
            format!("Summary image · 5 poses · {}", view.label()),
            L16FormCommand::MotionSummaryImage { pose_count: 5, view },
        )
    });
    let clear = form_choice("Clear ghosts".to_owned(), L16FormCommand::OnionSkins { neighbours: 0, frame_step: 1 });

    onions.into_iter().chain(stepped).chain(poses).chain(summaries).chain([clear]).collect()
}

fn key_interpolation_choices(tools: &L16ViewportToolsViewState) -> Vec<OperationChoice> {
    if tools.effort_action_name.is_none() {
        return Vec::new();
    }

    let tcb = TcbPreset::ALL
        .map(|preset| form_choice(format!("TCB keys · {}", preset.label()), L16FormCommand::TcbKeys { preset }));
    let shortest = form_choice("Rotation keys · shortest path".to_owned(), L16FormCommand::ShortestPathRotationKeys);
    let spherical = tools.active_bone_name.iter().flat_map(|bone| {
        [(true, "on"), (false, "off")].map(|(spherical, word)| {
            form_choice(
                format!("Spherical rotation {word} · {bone}"),
                L16FormCommand::SphericalRotation { bone: bone.clone(), spherical },
            )
        })
    });

    tcb.into_iter().chain([shortest]).chain(spherical).collect()
}

pub fn l16_animation_action_panel(tools: &L16ViewportToolsViewState) -> PanelLayout {
    let working = L16AnimationRow::ALL
        .into_iter()
        .map(|row| ChromeButton::new(ChromeCommand::RunL16AnimationRow { row }.into(), row.label(), None));
    let forms = [
        choices_button(MOTION_DETAIL_MENU, MOTION_DETAIL_LABEL, motion_detail_choices_of(tools)),
        form_button(DANCE_SYNC_LABEL, L16FormCommand::SyncDanceToMusic, tools.effort_action_name.is_some()),
        choices_button(CREATURE_PLAY_MENU, CREATURE_PLAY_LABEL, creature_play_choices_of(tools)),
        form_button(DRAPE_LABEL, L16FormCommand::DrapePattern, !tools.pattern_editor.pieces.is_empty()),
        form_button(PATTERN_SVG_LABEL, L16FormCommand::ExportPatternSvg, tools.active_has_garment_pattern),
        form_button(DOODLE_PREVIEW_LABEL, L16FormCommand::PreviewMotionDoodle, tools.tool_stroke_px.len() >= 2),
        choices_button(BREATHING_MENU, BREATHING_LABEL, breathing_choices_of(tools)),
        choices_button(IDLE_MENU, IDLE_LABEL, idle_choices_of(tools)),
        choices_button(MOOD_MENU, MOOD_LABEL, mood_choices_of(tools)),
        choices_button(STYLE_MENU, STYLE_LABEL, style_choices_of(tools)),
        choices_button(TEXT_POSE_MENU, TEXT_POSE_LABEL, text_pose_choices_of(tools)),
        choices_button("l16.form.ghosts", "Motion Ghosts", ghost_choices(tools)),
        choices_button("l16.form.keys", "Key Interpolation", key_interpolation_choices(tools)),
        choices_button(WOBBLE_MENU, WOBBLE_LABEL, wobble_choices_of(tools)),
        choices_button(HAND_OVER_MENU, HAND_OVER_LABEL, hand_over_choices_of(tools)),
        choices_button(GAIT_MENU, GAIT_LABEL, gait_choices_of(tools)),
        choices_button(PHYSICS_WEIGHT_MENU, PHYSICS_WEIGHT_LABEL, physics_weight_choices_of(tools)),
    ];

    let buttons: Vec<ChromeButton> = working.chain(forms).collect();

    buttons_panel(&buttons)
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_engine_session::l16_tool_reads::MotionClipRowView;
    use crate::panels::panel_row::PanelRow;

    fn operation_of(row: &PanelRow) -> (&PressedOperation, bool) {
        let PanelRow::Operator { operation, enabled, .. } = row else { panic!("an operator row: {row:?}") };

        (operation, *enabled)
    }

    fn tools_with_actions() -> L16ViewportToolsViewState {
        L16ViewportToolsViewState {
            effort_action_name: Some("Walk".to_owned()),
            form_action_names: vec!["Walk".to_owned(), "Captured Walk".to_owned()],
            motion_clips: vec![MotionClipRowView {
                name: "Stomp".to_owned(),
                frame_count: 24,
                source: String::new(),
                licence: String::new(),
            }],
            ..L16ViewportToolsViewState::default()
        }
    }

    #[test]
    fn every_working_row_presses_its_own_typed_command() {
        let rows = l16_animation_action_panel(&L16ViewportToolsViewState::default()).body;

        assert_eq!(rows.len(), L16AnimationRow::ALL.len() + 17);

        for (row, wanted) in rows.iter().zip(L16AnimationRow::ALL) {
            let (operation, enabled) = operation_of(row);

            assert!(enabled);
            assert_eq!(*operation, PressedOperation::from(ChromeCommand::RunL16AnimationRow { row: wanted }));
        }
    }

    #[test]
    fn with_nothing_to_borrow_from_or_draw_every_form_row_is_disabled() {
        let rows = l16_animation_action_panel(&L16ViewportToolsViewState::default()).body;

        for row in &rows[L16AnimationRow::ALL.len()..] {
            assert!(!operation_of(row).1, "{row:?}");
        }
    }

    #[test]
    fn the_motion_detail_form_offers_every_other_action_and_every_library_clip() {
        let choices = motion_detail_choices_of(&tools_with_actions());
        let picked: Vec<PressedOperation> = choices.into_iter().map(|choice| choice.operation).collect();

        assert_eq!(
            picked,
            vec![
                PressedOperation::from(ChromeCommand::RunL16Form {
                    form: L16FormCommand::ApplyMotionDetail {
                        source: MotionDetailSource::Action("Captured Walk".to_owned())
                    }
                }),
                PressedOperation::from(ChromeCommand::RunL16Form {
                    form: L16FormCommand::ApplyMotionDetail { source: MotionDetailSource::Clip("Stomp".to_owned()) }
                }),
            ]
        );
    }

    #[test]
    fn the_creature_form_offers_only_recorded_motions() {
        let mut tools = tools_with_actions();

        assert!(creature_play_choices_of(&tools).is_empty());

        tools.active_is_armature = true;
        tools.recorded_motion_names.push("Captured Walk".to_owned());

        let choices = creature_play_choices_of(&tools);

        assert_eq!(choices.len(), 1);
        assert_eq!(
            choices[0].operation,
            PressedOperation::from(ChromeCommand::RunL16Form {
                form: L16FormCommand::PlayCreatureMotion { motion_action: "Captured Walk".to_owned() }
            })
        );
    }

    #[test]
    fn the_dance_and_doodle_rows_enable_once_their_values_exist() {
        let mut tools = tools_with_actions();

        tools.tool_stroke_px = vec![[0.0, 0.0], [40.0, -20.0]];

        let rows = l16_animation_action_panel(&tools).body;
        let forms = &rows[L16AnimationRow::ALL.len()..];

        assert!(operation_of(&forms[0]).1);
        assert!(operation_of(&forms[1]).1);
        assert!(!operation_of(&forms[2]).1, "creature playback needs a recording and an armature");
        assert!(!operation_of(&forms[3]).1);
        assert!(!operation_of(&forms[4]).1);
        assert!(operation_of(&forms[5]).1);
        assert!(!operation_of(&forms[6]).1, "breathing needs an armature");
        assert!(!operation_of(&forms[7]).1, "an idle needs an armature");
        assert!(!operation_of(&forms[8]).1, "a mood needs two other actions, a neutral and a mood cycle");
        assert!(!operation_of(&forms[9]).1, "a style needs two other actions, a plain and a styled example");
        assert!(!operation_of(&forms[10]).1, "a pose from words needs an armature");
    }

    #[test]
    fn breathing_and_idle_offer_their_presets_on_an_armature() {
        let tools = L16ViewportToolsViewState { active_is_armature: true, ..L16ViewportToolsViewState::default() };
        let idle: Vec<PressedOperation> = idle_choices_of(&tools).into_iter().map(|choice| choice.operation).collect();

        assert_eq!(breathing_choices_of(&tools).len(), 3);

        let wobbles: Vec<PressedOperation> = wobble_choices_of(&tools).into_iter().map(|choice| choice.operation).collect();

        assert_eq!(wobbles.len(), WobblePreset::ALL.len() + WobblePace::VARIED.len());
        assert_eq!(
            wobbles.last(),
            Some(&PressedOperation::from(ChromeCommand::RunL16Form {
                form: L16FormCommand::ModalWobble { preset: WobblePreset::AllThree, pace: WobblePace::InPlace }
            }))
        );
        assert_eq!(text_pose_choices_of(&tools).len(), TEXT_POSE_PHRASES.len());
        assert_eq!(
            idle,
            [IdlePersonality::Calm, IdlePersonality::Restless, IdlePersonality::Tired]
                .map(|personality| PressedOperation::from(ChromeCommand::RunL16Form {
                    form: L16FormCommand::GenerateNaturalIdle { personality }
                }))
                .to_vec()
        );
    }

    #[test]
    fn spring_chains_offer_the_physics_weights_other_than_the_one_they_hold() {
        let mut tools = L16ViewportToolsViewState::default();

        assert!(physics_weight_choices_of(&tools).is_empty(), "no spring chains, nothing to blend");

        tools.spring_chain_weight = Some(1.0);

        let identifiers: Vec<String> =
            physics_weight_choices_of(&tools).into_iter().map(|choice| choice.option.identifier).collect();

        assert_eq!(identifiers, ["physics.weight:0", "physics.weight:50"]);
    }

    #[test]
    fn an_armature_offers_three_gaits_and_three_more_along_a_selected_curve() {
        let mut tools = L16ViewportToolsViewState::default();

        assert!(gait_choices_of(&tools).is_empty(), "a gait needs an armature");

        tools.active_is_armature = true;

        let identifiers = |tools: &L16ViewportToolsViewState| -> Vec<String> {
            gait_choices_of(tools).into_iter().map(|choice| choice.option.identifier).collect()
        };

        assert_eq!(identifiers(&tools), ["gait:Walk:false", "gait:Trot:false", "gait:Gallop:false"]);

        tools.gait_path_name = Some("Path".to_owned());

        let labels: Vec<String> = gait_choices_of(&tools).into_iter().map(|choice| choice.option.label).collect();

        assert_eq!(labels.len(), 6);
        assert_eq!(labels[3], "Walk Along Path");
        assert!(identifiers(&tools).contains(&"gait:Gallop:true".to_owned()));
    }

    #[test]
    fn mood_and_style_offer_every_ordered_pair_of_the_other_actions() {
        let mut tools = tools_with_actions();

        tools.form_action_names.push("Brisk Walk".to_owned());

        let moods: Vec<PressedOperation> = mood_choices_of(&tools).into_iter().map(|choice| choice.operation).collect();

        assert_eq!(moods.len(), 2);
        assert_eq!(
            moods[0],
            PressedOperation::from(ChromeCommand::RunL16Form {
                form: L16FormCommand::ApplyMood {
                    neutral_cycle: "Captured Walk".to_owned(),
                    mood_cycle: "Brisk Walk".to_owned()
                }
            })
        );
        assert_eq!(style_choices_of(&tools).len(), 2);
    }

    #[test]
    fn the_hand_over_offers_every_other_action_into_the_active_one() {
        let mut tools = tools_with_actions();

        tools.form_action_names.push("Brisk Walk".to_owned());

        let hand_overs: Vec<PressedOperation> = hand_over_choices_of(&tools).into_iter().map(|choice| choice.operation).collect();

        assert!(hand_over_choices_of(&L16ViewportToolsViewState::default()).is_empty());
        assert_eq!(hand_overs.len(), 2);
        assert_eq!(
            hand_overs[1],
            PressedOperation::from(ChromeCommand::RunL16Form { form: L16FormCommand::InertialHandOver { from_action: "Brisk Walk".to_owned() } })
        );
    }

    #[test]
    fn key_interpolation_offers_tcb_presets_the_shortest_path_and_the_active_bones_spherical_switch() {
        let mut tools = tools_with_actions();

        assert!(key_interpolation_choices(&L16ViewportToolsViewState::default()).is_empty());
        assert_eq!(key_interpolation_choices(&tools).len(), 4);

        tools.active_bone_name = Some("Spine".to_owned());

        let identifiers: Vec<String> =
            key_interpolation_choices(&tools).into_iter().map(|choice| choice.option.identifier).collect();

        assert_eq!(identifiers[3], "keys.shortest_rotation");
        assert_eq!(identifiers[4..], ["keys.spherical:Spine:true", "keys.spherical:Spine:false"]);
    }
}
