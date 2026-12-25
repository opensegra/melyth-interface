use std::collections::{BTreeSet, HashMap};

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::ChoiceOption;

use crate::animation_editors::animation_command::AnimationEditorCommand;
use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::animation_editor_paths::{
    ADD_CURVE_MODIFIER, ADD_STRIP_MODIFIER, ANIM_DATA_BLEND, ANIM_DATA_EXTEND, ANIM_DATA_INFLUENCE, ASSIGNED_ACTION,
    CURVE_COLOUR_MODE, CURVE_INDEX, CURVE_PATH, CURVE_SMOOTHING, DRIVER_EXPRESSION, DRIVER_KIND, DRIVER_USE_SELF,
    KEY_EASING, KEY_FRAME, KEY_INTERPOLATION, KEY_LEFT_FRAME, KEY_LEFT_HANDLE, KEY_LEFT_VALUE, KEY_RIGHT_FRAME,
    KEY_RIGHT_HANDLE, KEY_RIGHT_VALUE, KEY_VALUE, STRIP_ANIMATED_INFLUENCE, STRIP_AUTO_BLEND, STRIP_BLEND,
    STRIP_BLEND_IN, STRIP_BLEND_OUT, STRIP_CYCLIC_TIME, STRIP_END, STRIP_EXTEND, STRIP_INERTIAL, STRIP_INFLUENCE,
    STRIP_NAME, STRIP_REPEAT, STRIP_REVERSED, STRIP_SCALE, STRIP_START,
};
use crate::animation_editors::editor_field_path::{DriverTargetSetting, FieldPath, ModifierOwner, ModifierSetting};
use crate::animation_editors::sidebar_facts::{FieldRow, FieldShown, ModifierCard, SidebarFacts};
use crate::app_windows::app_window_snapshot::{AppWindowSnapshot, ListedEntry};
use crate::app_windows::form_table::form_of_table;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::panel_row::PanelLayout;

pub const CURVE_MODIFIERS_PANEL: &str = "GRAPH_PT_modifiers";
pub const DRIVEN_PROPERTY_PANEL: &str = "GRAPH_PT_driven_property";
pub const DRIVERS_PANEL: &str = "GRAPH_PT_drivers";

const SIDEBAR_FORM: &str = include_str!("../../data/interface/forms/editor_animation_sidebar.tsv");
const SHOWN: &str = "1";
const OPTIONS_PREFIX: &str = "options.";
const DRIVERS_EDITOR: &str = "editor.drivers";
const CURVES_EDITOR: &str = "editor.curves";
const NLA_EDITOR: &str = "editor.nla";
const DRIVEN_SHOWN: &str = "driven.shown";
const DRIVEN_NAME: &str = "driven.name";
const DRIVER_SHOWN: &str = "driver.shown";
const DRIVER_ISSUE: &str = "driver.issue";
const DRIVER_VARIABLES: &str = "driver.variables";
const DRIVER_ADD_VARIABLE: &str = "driver.add_variable";
const CURVE_SHOWN: &str = "curve.shown";
const CURVE_NAME: &str = "curve.name";
const KEY_SHOWN: &str = "key.shown";
const KEY_USES_EASING: &str = "key.easing";
const ANIM_DATA_SHOWN: &str = "anim_data.shown";
const STRIP_SHOWN: &str = "strip.shown";
const STRIP_HAS_INERTIAL: &str = "strip.inertial";

#[derive(Default)]
struct SidebarForm {
    snapshot: AppWindowSnapshot,
}

impl SidebarForm {
    fn value(&mut self, path: &str, shown: ShownValue) {
        self.snapshot.values.insert(path.to_owned(), shown);
    }

    fn text(&mut self, key: &str, text: &str) {
        self.snapshot.texts.insert(key.to_owned(), text.to_owned());
    }

    fn operation(&mut self, key: &str, command: AnimationEditorCommand) {
        self.snapshot.operations.insert(key.to_owned(), PressedOperation::Animation(command));
    }

    fn list(&mut self, name: &str, entries: Vec<ListedEntry>) {
        self.snapshot.lists.insert(name.to_owned(), entries.into());
    }

    fn options(&mut self, name: &str, options: &[ChoiceOption]) {
        let entries = options
            .iter()
            .map(|option| listed_entry_of(option.identifier.clone(), option.label.clone(), String::new()))
            .collect();

        self.list(&format!("{OPTIONS_PREFIX}{name}"), entries);
    }
}

fn listed_entry_of(id: String, label: String, detail: String) -> ListedEntry {
    ListedEntry { id, label, detail, enabled: true, picture: 0 }
}

fn supply_field(form: &mut SidebarForm, path: &str, field: &FieldRow) -> &'static str {
    match &field.shown {
        FieldShown::Flag(flag) => {
            form.value(path, ShownValue::Flag(*flag));
            "flag"
        }
        FieldShown::Number(shown) => {
            form.value(path, ShownValue::Real(*shown));
            "number"
        }
        FieldShown::Choice { current, options } => {
            form.value(path, ShownValue::Choice(current.clone()));
            form.options(path, options);

            "choice"
        }
        FieldShown::Text(text) => {
            form.value(path, ShownValue::Text(text.clone()));
            "text"
        }
        FieldShown::Unset => {
            form.value(path, ShownValue::Flag(false));
            "unset"
        }
    }
}

fn supply_card(form: &mut SidebarForm, owner: ModifierOwner, index: usize, card: &ModifierCard) -> ListedEntry {
    let id = format!("{}_modifiers.{index}", owner.word());
    let muted_path = FieldPath::Modifier { owner, index, setting: ModifierSetting::Muted }.path();
    let remove = AnimationEditorCommand::RemoveModifier { owner, index };
    let mut fields = Vec::with_capacity(card.fields.len());

    form.value(&muted_path, ShownValue::Flag(card.muted));
    form.operation(&format!("{id}.remove"), remove);
    for field in &card.fields {
        let setting = ModifierSetting::Kind { field: field.field.clone(), element: field.element };
        let path = FieldPath::Modifier { owner, index, setting }.path();
        let label = match field.element {
            Some(element) => format!("{} {element}", field.label),
            None => field.label.clone(),
        };
        let kind = supply_field(form, &path, field);

        fields.push(listed_entry_of(path, label, kind.to_owned()));
    }

    form.list(&format!("{id}.fields"), fields);

    listed_entry_of(id, card.name.clone(), muted_path)
}

fn supply_modifiers(form: &mut SidebarForm, sidebar: &SidebarFacts, owner: ModifierOwner) {
    let (add_path, cards) = match owner {
        ModifierOwner::Curve => (ADD_CURVE_MODIFIER, &sidebar.curve_modifiers),
        ModifierOwner::Strip => (ADD_STRIP_MODIFIER, &sidebar.strip_modifiers),
    };
    let word = owner.word();

    form.value(add_path, ShownValue::Choice(String::new()));
    form.operation(&format!("{word}_modifiers.copy"), AnimationEditorCommand::CopyModifiers { owner });
    form.operation(&format!("{word}_modifiers.paste"), AnimationEditorCommand::PasteModifiers { owner });

    let shown = cards.iter().enumerate().map(|(index, card)| supply_card(form, owner, index, card)).collect();

    form.list(&format!("{word}_modifiers"), shown);
}

fn supply_driver(form: &mut SidebarForm, sidebar: &SidebarFacts) {
    if let Some(name) = &sidebar.driven_property {
        form.text(DRIVEN_SHOWN, SHOWN);
        form.text(DRIVEN_NAME, name);
    }

    let Some(driver) = &sidebar.driver else { return };

    form.text(DRIVER_SHOWN, SHOWN);
    form.operation(DRIVER_ADD_VARIABLE, AnimationEditorCommand::AddDriverVariable);
    form.value(DRIVER_KIND, ShownValue::Choice(driver.kind.clone()));
    form.value(DRIVER_EXPRESSION, ShownValue::Text(driver.expression.clone()));
    form.value(DRIVER_USE_SELF, ShownValue::Flag(driver.use_self));
    if let Some(issue) = &driver.issue {
        form.text(DRIVER_ISSUE, issue);
    }

    let mut variables = Vec::with_capacity(driver.variables.len());

    for (index, variable) in driver.variables.iter().enumerate() {
        let id = format!("{DRIVER_VARIABLES}.{index}");
        let name_path = FieldPath::VariableName { index }.path();
        let kind_path = FieldPath::VariableKind { index }.path();
        let mut targets = Vec::with_capacity(variable.targets.len());

        form.value(&name_path, ShownValue::Text(variable.name.clone()));
        form.value(&kind_path, ShownValue::Choice(variable.kind.clone()));
        form.text(&format!("{id}.name"), &name_path);
        form.text(&format!("{id}.kind"), &kind_path);
        form.operation(&format!("{id}.remove"), AnimationEditorCommand::RemoveDriverVariable { index });
        for (target, facts) in variable.targets.iter().enumerate() {
            let target_id = format!("{id}.targets.{target}");

            for (setting, word, shown) in [
                (DriverTargetSetting::Owner, "owner", ShownValue::Choice(facts.owner.clone())),
                (DriverTargetSetting::Path, "path", ShownValue::Text(facts.path.clone())),
                (DriverTargetSetting::Channel, "channel", ShownValue::Choice(facts.channel.clone())),
                (DriverTargetSetting::Space, "space", ShownValue::Choice(facts.space.clone())),
            ] {
                let path = FieldPath::Target { variable: index, target, setting }.path();

                form.text(&format!("{target_id}.{word}"), &path);
                form.value(&path, shown);
            }

            targets.push(listed_entry_of(target_id, String::new(), variable.kind.clone()));
        }

        form.list(&format!("{id}.targets"), targets);
        variables.push(listed_entry_of(id, variable.name.clone(), variable.kind.clone()));
    }

    form.list(DRIVER_VARIABLES, variables);
}

fn supply_curve(form: &mut SidebarForm, sidebar: &SidebarFacts) {
    if let Some(curve) = &sidebar.active_curve {
        form.text(CURVE_SHOWN, SHOWN);
        form.text(CURVE_NAME, &curve.name);
        form.value(CURVE_PATH, ShownValue::Text(curve.path.clone()));
        form.value(CURVE_INDEX, ShownValue::Whole(i64::from(curve.index)));
        form.value(CURVE_COLOUR_MODE, ShownValue::Choice(curve.colour_mode.clone()));
        form.value(CURVE_SMOOTHING, ShownValue::Choice(curve.smoothing.clone()));
    }

    let Some(key) = &sidebar.active_key else { return };

    form.text(KEY_SHOWN, SHOWN);
    if key.uses_easing {
        form.text(KEY_USES_EASING, SHOWN);
    }

    for (path, shown) in [
        (KEY_INTERPOLATION, ShownValue::Choice(key.interpolation.clone())),
        (KEY_EASING, ShownValue::Choice(key.easing.clone())),
        (KEY_FRAME, ShownValue::Real(f64::from(key.frame))),
        (KEY_VALUE, ShownValue::Real(f64::from(key.key_value))),
        (KEY_LEFT_HANDLE, ShownValue::Choice(key.left_handle.clone())),
        (KEY_LEFT_FRAME, ShownValue::Real(f64::from(key.left[0]))),
        (KEY_LEFT_VALUE, ShownValue::Real(f64::from(key.left[1]))),
        (KEY_RIGHT_HANDLE, ShownValue::Choice(key.right_handle.clone())),
        (KEY_RIGHT_FRAME, ShownValue::Real(f64::from(key.right[0]))),
        (KEY_RIGHT_VALUE, ShownValue::Real(f64::from(key.right[1]))),
    ] {
        form.value(path, shown);
    }
}

fn supply_nla(form: &mut SidebarForm, sidebar: &SidebarFacts) {
    if let Some(animation) = &sidebar.anim_data {
        form.text(ANIM_DATA_SHOWN, SHOWN);
        form.value(ASSIGNED_ACTION, ShownValue::Choice(animation.action.clone().unwrap_or_default()));
        form.value(ANIM_DATA_EXTEND, ShownValue::Choice(animation.extend.clone()));
        form.value(ANIM_DATA_BLEND, ShownValue::Choice(animation.blend.clone()));
        form.value(ANIM_DATA_INFLUENCE, ShownValue::Real(f64::from(animation.influence)));
    }

    let Some(strip) = &sidebar.active_strip else { return };

    form.text(STRIP_SHOWN, SHOWN);
    for (path, shown) in [
        (STRIP_NAME, ShownValue::Text(strip.name.clone())),
        (STRIP_START, ShownValue::Real(f64::from(strip.start))),
        (STRIP_END, ShownValue::Real(f64::from(strip.end))),
        (STRIP_EXTEND, ShownValue::Choice(strip.extend.clone())),
        (STRIP_BLEND, ShownValue::Choice(strip.blend.clone())),
        (STRIP_BLEND_IN, ShownValue::Real(f64::from(strip.blend_in))),
        (STRIP_BLEND_OUT, ShownValue::Real(f64::from(strip.blend_out))),
        (STRIP_AUTO_BLEND, ShownValue::Flag(strip.auto_blend)),
        (STRIP_REVERSED, ShownValue::Flag(strip.reversed)),
        (STRIP_CYCLIC_TIME, ShownValue::Flag(strip.cyclic_time)),
        (STRIP_INFLUENCE, ShownValue::Real(f64::from(strip.influence))),
        (STRIP_ANIMATED_INFLUENCE, ShownValue::Flag(strip.animated_influence)),
        (STRIP_REPEAT, ShownValue::Real(f64::from(strip.repeat))),
        (STRIP_SCALE, ShownValue::Real(f64::from(strip.scale))),
    ] {
        form.value(path, shown);
    }

    if let Some(inertial) = strip.inertial {
        form.text(STRIP_HAS_INERTIAL, SHOWN);
        form.value(STRIP_INERTIAL, ShownValue::Flag(inertial));
    }
}

fn supply_choices(form: &mut SidebarForm, sidebar: &SidebarFacts) {
    let choices = &sidebar.choices;

    for (name, options) in [
        ("modifier_types", &choices.modifier_types),
        ("driver_kinds", &choices.driver.kinds),
        ("driver_variable_kinds", &choices.driver.variable_kinds),
        ("driver_objects", &choices.driver.objects),
        ("driver_transform_channels", &choices.driver.transform_channels),
        ("driver_transform_spaces", &choices.driver.transform_spaces),
        ("curve_colour_modes", &choices.colour_mode),
        ("curve_smoothing", &choices.smoothing),
        ("key_interpolation", &choices.interpolation),
        ("key_easing", &choices.easing),
        ("key_handles", &choices.handle),
        ("actions", &choices.actions),
        ("strip_extend", &choices.extend),
        ("strip_blend", &choices.blend),
    ] {
        form.options(name, options);
    }
}

pub fn card_panels(
    editor: AnimationEditorKind,
    sidebar: &SidebarFacts,
    values: &mut HashMap<String, ShownValue>,
    closed: &BTreeSet<String>,
) -> Vec<PanelLayout> {
    let mut form = SidebarForm::default();

    match editor {
        AnimationEditorKind::Graph => {
            form.text(CURVES_EDITOR, SHOWN);
            supply_curve(&mut form, sidebar);
            supply_modifiers(&mut form, sidebar, ModifierOwner::Curve);
        }
        AnimationEditorKind::Drivers => {
            form.text(DRIVERS_EDITOR, SHOWN);
            form.text(CURVES_EDITOR, SHOWN);
            supply_driver(&mut form, sidebar);
            supply_curve(&mut form, sidebar);
            supply_modifiers(&mut form, sidebar, ModifierOwner::Curve);
        }
        AnimationEditorKind::NonlinearAnimation => {
            form.text(NLA_EDITOR, SHOWN);
            supply_nla(&mut form, sidebar);
            supply_modifiers(&mut form, sidebar, ModifierOwner::Strip);
        }
        AnimationEditorKind::DopeSheet => return Vec::new(),
    }

    supply_choices(&mut form, sidebar);

    let mut panels = form_of_table(SIDEBAR_FORM, &form.snapshot).panels.into_vec();

    for shown in &mut panels {
        shown.closed = closed.contains(&shown.id);
    }

    values.extend(form.snapshot.values);

    panels
}
