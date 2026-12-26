use melyth_action_values::document::preferences::mapping_edits::CurveMappingOwner;
use melyth_action_values::rigging::freestyle_data::ViewLayerFreestyle;
use melyth_action_values::rigging::line_style::data::{LineStyleData, LineStyleModifierStack};
use melyth_actions::data::DataAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;

use crate::panels::line_style_layouts::{STYLE_MODULE_STRUCT, line_style_modifier_struct};
use crate::panels::modifier_widget_keys::{modifier_ramp_key, modifier_widget_key};
use crate::panels::properties_content::{PropertiesContent, StackEntry, StackKind};
use crate::panels::stack_operator::{StackOperator, StackVerb};
use crate::panels::template_texts::{TemplateText, template_text};
use crate::region::color_ramp_content::{LINE_STYLE_OWNER, add_line_style_ramp};
use crate::region::melyth_region_modifier_content::{CURVE_MAPPING_PREFIX, mapping_curve_content};
use crate::region::melyth_region_scene_tab_roots::ACTIVE_LINE_SET;
use crate::region::path_key_quoting::quoted;

const RAMP_FIELD: &str = "color_ramp";
const STYLE_MODULES: &str = "scene.view_layer.freestyle_settings.modules";

fn modifier_entries(line_style: &LineStyleData, stack: LineStyleModifierStack) -> Vec<StackEntry> {
    let holder = format!("{ACTIVE_LINE_SET}.linestyle.{}_modifiers", stack.identifier());

    line_style
        .modifiers(stack)
        .iter()
        .map(|modifier| StackEntry {
            name: modifier.name.clone(),
            type_identifier: modifier.kind.clone(),
            struct_name: line_style_modifier_struct(stack, &modifier.kind).unwrap_or_default().to_owned(),
            path: format!("{holder}[\"{}\"]", quoted(&modifier.name)),
        })
        .collect()
}

fn add_modifier_widgets(
    line_style: &LineStyleData,
    stack: LineStyleModifierStack,
    entries: &[StackEntry],
    content: &mut PropertiesContent,
) {
    for (index, (modifier, entry)) in line_style.modifiers(stack).iter().zip(entries).enumerate() {
        if let Some(band) = &modifier.color_ramp {
            let family = modifier_ramp_key(&entry.path, RAMP_FIELD);

            add_line_style_ramp(family, (line_style.id, stack, index as u32), band, content);
        }
        if let Some(mapping) = &modifier.curve {
            let (line_style, name) = (line_style.id.0, StackKind::LineStyle(stack).id());
            let owner = CurveMappingOwner::LineStyleModifier { line_style, stack, index: index as u32 };
            let control_id =
                format!("{CURVE_MAPPING_PREFIX}{LINE_STYLE_OWNER}.{line_style}.{}.{index}", stack.identifier());

            content.curves.push((modifier_widget_key(index, name), mapping_curve_content(control_id, owner, mapping)));
        }
    }
}

pub fn add_line_style(line_style: &LineStyleData, content: &mut PropertiesContent) {
    for stack in LineStyleModifierStack::ALL {
        let entries = modifier_entries(line_style, stack);

        add_modifier_widgets(line_style, stack, &entries, content);
        content.line_style_modifiers.push((stack, entries));
    }
}

fn module_entries(freestyle: &ViewLayerFreestyle) -> Vec<StackEntry> {
    let title = |script: &str| {
        if script.is_empty() { template_text(TemplateText::StackModuleTitle) } else { script }.to_owned()
    };

    freestyle
        .modules
        .iter()
        .enumerate()
        .map(|(index, module)| StackEntry {
            name: title(&module.script),
            type_identifier: String::new(),
            struct_name: STYLE_MODULE_STRUCT.to_owned(),
            path: format!("{STYLE_MODULES}[{index}]"),
        })
        .collect()
}

pub fn add_freestyle_content(engine: &dyn SnapshotReads, content: &mut PropertiesContent) {
    if let Some(line_style) = engine.active_line_style() {
        add_line_style(line_style, content);
    }
    if let Some(freestyle) = engine.view_layer_freestyle() {
        content.style_modules = module_entries(freestyle);
    }
}

pub fn freestyle_action(operator: StackOperator, name: String) -> Option<Action> {
    let (verb, index) = (operator.verb, operator.index);
    let action = match operator.kind {
        StackKind::StyleModule => match verb {
            StackVerb::MoveUp => DataAction::MoveFreestyleModule { index, upward: true },
            StackVerb::MoveDown => DataAction::MoveFreestyleModule { index, upward: false },
            StackVerb::Remove => DataAction::RemoveFreestyleModule { index },
            _ => return None,
        },
        StackKind::LineStyle(stack) => match verb {
            StackVerb::MoveUp => DataAction::MoveLineStyleModifier { stack, name, upward: true },
            StackVerb::MoveDown => DataAction::MoveLineStyleModifier { stack, name, upward: false },
            StackVerb::Duplicate => DataAction::CopyLineStyleModifier { stack, name },
            StackVerb::Remove => DataAction::RemoveLineStyleModifier { stack, name },
            StackVerb::FillRange => DataAction::FillLineStyleRange { stack, name },
            StackVerb::Apply | StackVerb::Activate => return None,
        },
        _ => return None,
    };

    Some(Action::Data(action))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::content_panels::panels_with_content;
    use crate::region::color_ramp_content::parse_ramp_owner;
    use melyth_action_values::curves::text_color_band::ColorBand;
    use melyth_action_values::document::preferences::mapping_edits::ColorRampOwner;
    use melyth_action_values::rigging::freestyle_data::FreestyleModule;
    use melyth_action_values::rigging::line_style::data::LineStyleModifier;
    use melyth_action_values::rigging::line_style::id::LineStyleId;

    fn along_stroke() -> LineStyleData {
        LineStyleData {
            id: LineStyleId(5),
            name: "LineStyle".to_owned(),
            fake_user: false,
            settings: Default::default(),
            color_modifiers: vec![LineStyleModifier {
                kind: "ALONG_STROKE".to_owned(),
                name: "Along Stroke".to_owned(),
                settings: Default::default(),
                color_ramp: Some(ColorBand::new(false)),
                curve: None,
                target: None,
            }],
            alpha_modifiers: Vec::new(),
            thickness_modifiers: Vec::new(),
            geometry_modifiers: Vec::new(),
            texture_slots: Vec::new(),
            active_texture_slot: None,
            node_tree: None,
            anim_data: None,
        }
    }

    #[test]
    fn a_color_modifier_is_a_card_with_its_own_ramp() {
        let mut content = PropertiesContent::default();

        add_line_style(&along_stroke(), &mut content);

        let panels = panels_with_content("viewLayer", &content);
        let card = panels.iter().find(|panel| panel.id == "line_style_color.0");
        let owner = parse_ramp_owner(None, &content.ramps[0].1.control_id);

        assert_eq!(card.and_then(|found| found.parent.as_deref()), Some("VIEWLAYER_PT_freestyle_linestyle_color"));
        assert!(format!("{card:?}").contains("color_modifiers[\\\"Along Stroke\\\"].influence"));
        assert_eq!(
            owner,
            Some(ColorRampOwner::LineStyleModifier { line_style: 5, stack: LineStyleModifierStack::Color, index: 0 })
        );
    }

    #[test]
    fn style_modules_are_cards_named_after_their_script() {
        let script = "contour.py".to_owned();
        let freestyle = ViewLayerFreestyle {
            modules: vec![
                FreestyleModule { script: String::new(), use_module: true },
                FreestyleModule { script, use_module: false },
            ],
            ..ViewLayerFreestyle::default()
        };
        let entries = module_entries(&freestyle);

        assert_eq!(entries.iter().map(|entry| entry.name.as_str()).collect::<Vec<_>>(), ["Style Module", "contour.py"]);
        assert_eq!(entries[1].path, "scene.view_layer.freestyle_settings.modules[1]");
    }

    #[test]
    fn a_card_s_buttons_change_its_own_modifier_or_module() {
        let press = |kind, verb| freestyle_action(StackOperator { kind, verb, index: 2 }, "Noise".to_owned());
        let alpha = StackKind::LineStyle(LineStyleModifierStack::Alpha);

        assert!(matches!(
            press(alpha, StackVerb::FillRange),
            Some(Action::Data(DataAction::FillLineStyleRange { stack: LineStyleModifierStack::Alpha, name })) if name == "Noise"
        ));
        assert!(matches!(
            press(StackKind::StyleModule, StackVerb::Remove),
            Some(Action::Data(DataAction::RemoveFreestyleModule { index: 2 }))
        ));
        assert!(press(StackKind::StyleModule, StackVerb::Duplicate).is_none());
    }
}
