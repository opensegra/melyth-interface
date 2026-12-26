use crate::app_windows::app_window_snapshot::{AppWindowSnapshot, ListedEntry};
use crate::app_windows::form_definition::{FormDefinition, TOOLTIP_TEXT_PREFIX};
use crate::app_windows::form_nodes::{choice_options, form, panel, stacked_form};
use crate::app_windows::form_pictures::{PICTURE_ICON_PREFIX, PICTURE_ROW_POINTS};
use crate::app_windows::options_windows::option_rows::OPTIONS_LIST_PREFIX;
use crate::app_windows::preferences_pages::host_ranges::host_bounds;
use crate::app_windows::preferences_pages::listed_choices::choices_list_name;
use crate::fields::panel_field::PanelField;
use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::panel_row::{PanelLayout, PanelRow, RegionLayout};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::draw_list::PictureId;
use melyth_interface_draw::layout_tree::{
    ChoiceOption, CurvePoints, LabelAlignment, LabelTone, PropertyControl, SoftRange,
};

const FORM_LINE: &str = "form";
const PANEL_LINE: &str = "panel";
const NODE_LINE: &str = "node";
const PANEL_EACH_LINE: &str = "panel_each";
const STACKED: &str = "stacked";
const CLOSED: &str = "closed";
const HEADLESS: &str = "headless";
const HEADER_SECTION: &str = "header";
const OPTION_SEPARATOR: char = '|';
const OPTION_PAIR: char = '=';
const LIST_CLAUSE: &str = "list:";
const MANY_CLAUSE: &str = "many:";
const ENTRY_LABEL: &str = "entry.label";
const ENTRY_DETAIL: &str = "entry.detail";
const ENTRY_ENABLED: &str = "entry.enabled";
const ENTRY_DETAIL_EQUALS: &str = "entry.detail==";
const ENTRY_PICTURE: &str = "entry.picture";
const GRID_LINE: &str = "grid";
const PANEL_INSET_UNITS: f32 = 1.6;
const PROPERTY_SPLIT_FACTOR: f32 = 0.4;
const NEGATION: char = '!';
const TEXT_CLAUSE: &str = "text:";
const TEXT_OPENING: &str = "{text:";
const VALUE_OPENING: &str = "{value:";
const CLOSED_WHEN: &str = "closed_when:";
const SWITCHED: &str = "switched:";
const FLAG_SEPARATOR: char = ',';
const TYPED_CHOICE: &str = "typed_choice";
const EQUALS: &str = "==";
const RIGHT_WORD: &str = "right";
const DIMMED_WORD: &str = "dimmed";
pub const CURVE_POINTS: &str = ".points";
pub const CURVE_SELECTED: &str = ".selected";
pub const CURVE_VIEW: &str = ".view";
pub const CURVE_LINE: &str = ".line";
pub const CURVE_GROUND: &str = ".ground";

struct FormLine<'table> {
    header: bool,
    depth: usize,
    condition: Option<&'table str>,
    kind: &'table str,
    arguments: Vec<&'table str>,
}

struct OpenPanel<'table> {
    layout: PanelLayout,
    switched: Option<&'table str>,
    closed_when: Option<&'table str>,
    each: Option<&'table str>,
    parent: Option<&'table str>,
    shown: bool,
    header: Vec<FormLine<'table>>,
    body: Vec<FormLine<'table>>,
}

pub type TypedChoices = fn(&str) -> Vec<ChoiceOption>;

struct Binding<'form> {
    snapshot: &'form AppWindowSnapshot,
    entry: Option<&'form ListedEntry>,
    typed_choices: TypedChoices,
}

fn no_typed_choices(_field: &str) -> Vec<ChoiceOption> {
    Vec::new()
}

impl Binding<'_> {
    fn bound(&self, text: &str) -> String {
        let mut bound = match self.entry {
            Some(entry) => text
                .replace("{id}", &entry.id)
                .replace("{label}", &entry.label)
                .replace("{detail}", &entry.detail)
                .replace("{picture}", &entry.picture.to_string()),
            None => text.to_owned(),
        };

        for (opening, reads_value) in [(TEXT_OPENING, false), (VALUE_OPENING, true)] {
            while let Some(start) = bound.find(opening) {
                let Some(length) = bound[start..].find('}') else { break };

                let key = bound[start + opening.len()..start + length].to_owned();
                let shown = if reads_value { self.snapshot.choice(&key) } else { self.snapshot.text(&key) };

                bound.replace_range(start..=start + length, shown);
            }
        }

        bound
    }

    fn holds(&self, condition: &str) -> bool {
        if condition.is_empty() {
            return true;
        }

        condition.split("||").any(|alternative| alternative.split("&&").all(|clause| self.holds_clause(clause.trim())))
    }

    fn holds_clause(&self, condition: &str) -> bool {
        let negated = condition.starts_with(NEGATION);
        let clause = condition.trim_start_matches(NEGATION);
        let direct = match (clause, self.entry) {
            (ENTRY_LABEL, Some(entry)) => Some(!entry.label.is_empty()),
            (ENTRY_DETAIL, Some(entry)) => Some(!entry.detail.is_empty()),
            (ENTRY_ENABLED, Some(entry)) => Some(entry.enabled),
            (ENTRY_PICTURE, Some(entry)) => Some(entry.picture != 0),
            (detail_test, Some(entry)) if detail_test.starts_with(ENTRY_DETAIL_EQUALS) => {
                Some(entry.detail == detail_test[ENTRY_DETAIL_EQUALS.len()..])
            }
            _ => clause
                .strip_prefix(LIST_CLAUSE)
                .map(|list| !self.snapshot.list(&self.bound(list)).is_empty())
                .or_else(|| {
                    clause.strip_prefix(MANY_CLAUSE).map(|list| self.snapshot.list(&self.bound(list)).len() > 1)
                })
                .or_else(|| {
                    clause.strip_prefix(TEXT_CLAUSE).map(|key| match key.split_once(EQUALS) {
                        Some((key, expected)) => {
                            self.snapshot.text(&self.bound(key.trim())) == self.bound(expected.trim())
                        }
                        None => !self.snapshot.text(&self.bound(key)).is_empty(),
                    })
                }),
        };

        match direct {
            Some(found) => found != negated,
            None => holds_value_condition(&self.snapshot.values, &self.bound(condition)),
        }
    }
}

fn value_text(shown: Option<&ShownValue>) -> Option<String> {
    match shown {
        None | Some(ShownValue::Missing) => Some(String::new()),
        Some(ShownValue::Choice(text) | ShownValue::Text(text)) => Some(text.clone()),
        Some(ShownValue::Flag(flag)) => Some(flag.to_string()),
        Some(ShownValue::Whole(whole)) => Some(whole.to_string()),
        Some(ShownValue::Real(real)) => Some(real.to_string()),
        Some(ShownValue::Reals(_) | ShownValue::Flags(_)) => None,
    }
}

fn holds_value_condition(values: &std::collections::HashMap<String, ShownValue>, condition: &str) -> bool {
    if let Some((path, expected)) = condition.split_once("!=") {
        let expected = expected.trim().trim_matches('"');

        return value_text(values.get(path.trim())).is_none_or(|shown| !shown.eq_ignore_ascii_case(expected));
    }

    if let Some((path, expected)) = condition.split_once(EQUALS) {
        let expected = expected.trim().trim_matches('"');

        return value_text(values.get(path.trim())).is_some_and(|shown| shown.eq_ignore_ascii_case(expected));
    }

    let negated = condition.starts_with(NEGATION);
    let path = condition.trim_start_matches(NEGATION).trim();
    let truthy = match values.get(path) {
        Some(ShownValue::Flag(flag)) => *flag,
        Some(ShownValue::Whole(whole)) => *whole != 0,
        Some(ShownValue::Real(real)) => *real != 0.0,
        Some(ShownValue::Text(text) | ShownValue::Choice(text)) => !text.is_empty(),
        Some(ShownValue::Reals(reals)) => reals.iter().any(|real| *real != 0.0),
        Some(ShownValue::Flags(flags)) => flags.iter().any(|flag| *flag),
        Some(ShownValue::Missing) | None => false,
    };

    truthy != negated
}

pub fn form_of_table(table: &str, snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_typed_table(table, snapshot, no_typed_choices)
}

pub fn form_of_typed_table(table: &str, snapshot: &AppWindowSnapshot, typed_choices: TypedChoices) -> RegionLayout {
    let binding = Binding { snapshot, entry: None, typed_choices };
    let mut stacked = false;
    let mut panels: Vec<OpenPanel<'_>> = Vec::new();

    for line in table.lines().filter(|line| !line.trim().is_empty()) {
        let fields: Vec<&str> = line.split('\t').collect();

        match fields[0] {
            FORM_LINE => stacked = fields.get(1) == Some(&STACKED),
            PANEL_EACH_LINE => panels.push(OpenPanel {
                layout: panel_of_fields(&fields[1..]),
                closed_when: flag_value(fields.get(4).copied(), CLOSED_WHEN),
                switched: flag_value(fields.get(4).copied(), SWITCHED),
                each: fields.get(1).copied(),
                parent: fields.get(6).copied().filter(|parent| !parent.is_empty()),
                shown: fields.get(5).is_none_or(|condition| binding.holds(condition)),
                header: Vec::new(),
                body: Vec::new(),
            }),
            PANEL_LINE => panels.push(OpenPanel {
                each: None,
                closed_when: flag_value(fields.get(3).copied(), CLOSED_WHEN),
                switched: flag_value(fields.get(3).copied(), SWITCHED),
                layout: panel_of_fields(&fields),
                parent: fields.get(5).copied().filter(|parent| !parent.is_empty()),
                shown: fields.get(4).is_none_or(|condition| binding.holds(condition)),
                header: Vec::new(),
                body: Vec::new(),
            }),
            NODE_LINE => {
                let (Some(open), Some(parsed)) = (panels.last_mut(), form_line_of(&fields)) else { continue };

                if parsed.header {
                    open.header.push(parsed);
                } else {
                    open.body.push(parsed);
                }
            }
            _ => {}
        }
    }

    let mut built: Vec<(Option<String>, PanelLayout)> = Vec::new();

    for open in panels.iter().filter(|open| open.shown) {
        let entries: Vec<Option<&ListedEntry>> = match open.each {
            Some(list) => snapshot.list(list).iter().map(Some).collect(),
            None => vec![None],
        };

        for entry in entries {
            let bound = Binding { snapshot, entry, typed_choices };
            let closed = match open.closed_when {
                Some(condition) => bound.holds(condition),
                None => open.layout.closed,
            };
            let mut header = nested(&open.header, &bound);
            let mut body = nested(&open.body, &bound);

            if let Some(switch) = open.switched {
                let switch = bound.bound(switch);

                if !snapshot.flag(&switch) {
                    body = body.into_iter().map(disabled).collect();
                }

                header.insert(0, toggle(&switch, ""));
            }

            let layout = PanelLayout {
                id: bound.bound(&open.layout.id),
                title: bound.bound(&open.layout.title),
                closed,
                header,
                body,
                ..open.layout.clone()
            };

            built.push((open.parent.map(|parent| bound.bound(parent)), layout));
        }
    }

    while let Some(index) = built.iter().rposition(|(parent, _)| parent.is_some()) {
        let (parent, child) = built.remove(index);

        if let Some((_, owner)) = built.iter_mut().find(|(_, owner)| parent.as_deref() == Some(owner.id.as_str())) {
            owner.children.insert(0, child);
        }
    }

    let top = built.into_iter().map(|(_, layout)| layout).collect();

    if stacked { stacked_form(top) } else { form(top) }
}

fn flag_value<'table>(flags: Option<&'table str>, prefix: &str) -> Option<&'table str> {
    flags?.split(FLAG_SEPARATOR).find_map(|flag| flag.strip_prefix(prefix))
}

fn panel_of_fields(fields: &[&str]) -> PanelLayout {
    let field = |index: usize| fields.get(index).copied().unwrap_or_default();
    let has_flag = |wanted: &str| field(3).split(FLAG_SEPARATOR).any(|flag| flag == wanted);

    PanelLayout { closed: has_flag(CLOSED), hides_header: has_flag(HEADLESS), ..panel(field(1), field(2), Vec::new()) }
}

fn form_line_of<'table>(fields: &[&'table str]) -> Option<FormLine<'table>> {
    Some(FormLine {
        header: *fields.get(1)? == HEADER_SECTION,
        depth: fields.get(2)?.parse().ok()?,
        condition: fields.get(3).copied().filter(|condition| !condition.is_empty()),
        kind: fields.get(4)?,
        arguments: fields.get(5..).map(<[&str]>::to_vec).unwrap_or_default(),
    })
}

fn unit_of(text: &str) -> Option<String> {
    Some(text).filter(|unit| !unit.is_empty()).map(str::to_owned)
}

fn number_of(text: &str) -> f64 {
    text.parse().unwrap_or_default()
}

fn precision_of(text: &str) -> u8 {
    text.parse().unwrap_or_default()
}

fn options_of(text: &str) -> Vec<(&str, &str)> {
    text.split(OPTION_SEPARATOR)
        .filter(|option| !option.is_empty())
        .map(|option| option.split_once(OPTION_PAIR).unwrap_or((option, option)))
        .collect()
}

struct NumberLimits {
    minimum: f64,
    maximum: f64,
    step: f64,
    precision: u8,
}

fn number_control(limits: NumberLimits, unit: Option<String>, soft_range: Option<SoftRange>) -> PropertyControl {
    let NumberLimits { minimum, maximum, step, precision } = limits;

    PropertyControl::Number { minimum, maximum, step, precision, unit, soft_range }
}

fn tone_of(kind: &str) -> LabelTone {
    match kind {
        "error" => LabelTone::Error,
        "warning" => LabelTone::Warning,
        "info" => LabelTone::Info,
        "dimmed" => LabelTone::Dimmed,
        _ => LabelTone::Normal,
    }
}

fn alignment_of(side: &str) -> LabelAlignment {
    match side {
        "right" => LabelAlignment::Right,
        _ => LabelAlignment::Left,
    }
}

fn styled(text: &str, alignment: LabelAlignment, tone: LabelTone) -> PanelRow {
    PanelRow::StyledLabel { text: text.to_owned(), icon: None, alignment, tone }
}

fn iconed_property(path: &str, control: PropertyControl, icon: &str) -> PanelRow {
    PanelRow::Property {
        field: PanelField::of(path.to_owned()),
        label: String::new(),
        control,
        icon: Some(icon.to_owned()),
        enabled: true,
    }
}

fn parse_form_leaf(kind: &str, arguments: &[String], snapshot: &AppWindowSnapshot) -> Option<PanelRow> {
    let argument = |index: usize| arguments.get(index).map_or("", String::as_str);
    let number = |index: usize| number_of(argument(index));
    let precision = |index: usize| precision_of(argument(index));
    let limits = |step: f64, precision: u8| NumberLimits { minimum: number(2), maximum: number(3), step, precision };

    let node = match kind {
        "toggle" => toggle(argument(0), argument(1)),
        "icon_toggle" => iconed_property(argument(0), PropertyControl::Toggle, argument(1)),
        "whole" => property(argument(0), argument(1), number_control(limits(1.0, 0), unit_of(argument(4)), None)),
        "real" => property(
            argument(0),
            argument(1),
            number_control(limits(number(4), precision(5)), unit_of(argument(6)), None),
        ),
        "soft" => {
            let soft = SoftRange { minimum: number(4), maximum: number(5) };

            property(argument(0), argument(1), number_control(limits(number(6), precision(7)), None, Some(soft)))
        }
        "slider" => {
            let control =
                PropertyControl::Slider { minimum: number(2), maximum: number(3), precision: precision(4), unit: None };

            property(argument(0), argument(1), control)
        }
        "choice" | "segmented" => {
            let control = PropertyControl::Choice {
                options: choice_options(&options_of(argument(2))),
                expanded: kind == "segmented",
            };

            property(argument(0), argument(1), control)
        }
        "colour" => property(argument(0), argument(1), PropertyControl::Colour { has_alpha: argument(2) == "1" }),
        "vector" => {
            let control = PropertyControl::Vector {
                length: precision(2),
                minimum: number(3),
                maximum: number(4),
                precision: precision(5),
                unit: None,
            };

            property(argument(0), argument(1), control)
        }
        "text" => text_field(argument(0), argument(1)),
        "icon_text" => iconed_property(argument(0), PropertyControl::Text, argument(1)),
        "operator" => PanelRow::Operator {
            operation: PressedOperation::parsed(argument(0))?,
            label: argument(1).to_owned(),
            icon: unit_of(argument(2)),
            enabled: true,
        },
        "bound_operator" => PanelRow::Operator {
            operation: snapshot.operation(argument(0))?.clone(),
            label: argument(1).to_owned(),
            icon: unit_of(argument(2)),
            enabled: true,
        },
        "styled" => PanelRow::StyledLabel {
            text: argument(0).to_owned(),
            icon: None,
            alignment: if argument(1) == RIGHT_WORD { LabelAlignment::Right } else { LabelAlignment::Left },
            tone: if argument(2) == DIMMED_WORD { LabelTone::Dimmed } else { LabelTone::Normal },
        },
        "label" => label(argument(0)),
        "picture" => picture_marker(PictureId(number(0) as u64), number(1) as f32, number(2) as f32, argument(3)),
        "heading" => heading(argument(0)),
        "dimmed" => styled(argument(0), LabelAlignment::Left, LabelTone::Dimmed),
        "dimmed_or" => styled(
            if argument(0).is_empty() { argument(1) } else { argument(0) },
            LabelAlignment::Left,
            LabelTone::Dimmed,
        ),
        "stated" => {
            let stated = match snapshot.text(argument(0)) {
                "" => argument(1),
                stated => stated,
            };

            styled(stated, LabelAlignment::Left, LabelTone::Dimmed)
        }
        "toned" => styled(argument(0), alignment_of(argument(2)), tone_of(argument(1))),
        "thumbnail" => PanelRow::Picture { picture: number(0) as u64, height_points: number(1) as f32 },
        "progress" => PanelRow::Progress { text: argument(0).to_owned(), fraction: number(1) as f32 },
        "label_tooltip" => label_with_tooltip(argument(0), argument(1)),
        "label_icon" => PanelRow::Label { text: argument(0).to_owned(), icon: Some(argument(1).to_owned()) },
        "arriving" => arriving(argument(0), argument(1)),
        "separator" => PanelRow::Separator,
        "curve" => curve_of(snapshot, argument(0), argument(1)),
        "scope" => PanelRow::Scope {
            shape: snapshot.scopes.get(argument(0))?.clone(),
            height_points: number_of(argument(1)) as f32,
        },
        "bound_property" => bound_property(snapshot, argument(0), argument(1), argument(2), argument(3))?,
        "ranged" => ranged_number(snapshot, argument(0), argument(1), (number(2), precision(3)), unit_of(argument(4))),
        "ranged_whole" => ranged_number(snapshot, argument(0), argument(1), (1.0, 0), None),
        "listed" | "listed_segmented" => {
            let options = entry_options(snapshot.list(&choices_list_name(argument(0))));
            let control = PropertyControl::Choice { options, expanded: kind == "listed_segmented" };

            property(argument(0), argument(1), control)
        }
        "options_choice" | "options_segmented" => {
            let options = entry_options(snapshot.list(&format!("{OPTIONS_LIST_PREFIX}{}", argument(2))));
            let control = PropertyControl::Choice { options, expanded: kind == "options_segmented" };

            property(argument(0), argument(1), control)
        }
        "arriving_toggle" => PanelRow::Row {
            children: vec![disabled(toggle(argument(0), argument(1))), label(&format!("Arrives with {}", argument(2)))],
            aligned: true,
        },
        "choice_reason" => {
            choice_with_reason(argument(0), argument(1), &options_of(argument(2)), argument(3), argument(4))
        }
        _ => return None,
    };

    Some(node)
}

fn bound_property(snapshot: &AppWindowSnapshot, path: &str, title: &str, key: &str, icon: &str) -> Option<PanelRow> {
    let control = snapshot.control(key)?.clone();

    Some(PanelRow::Property {
        field: PanelField::of(path.to_owned()),
        label: title.to_owned(),
        control,
        icon: unit_of(icon),
        enabled: true,
    })
}

fn reals_of(snapshot: &AppWindowSnapshot, key: &str) -> Vec<f64> {
    match snapshot.values.get(key) {
        Some(ShownValue::Reals(reals)) => reals.clone(),
        _ => Vec::new(),
    }
}

fn curve_of(snapshot: &AppWindowSnapshot, control_id: &str, key: &str) -> PanelRow {
    let points_at = |part: &str| -> Vec<[f32; 2]> {
        reals_of(snapshot, &format!("{key}{part}"))
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| [pair[0] as f32, pair[1] as f32])
            .collect()
    };
    let selected = match snapshot.values.get(&format!("{key}{CURVE_SELECTED}")) {
        Some(ShownValue::Flags(flags)) => flags.clone(),
        _ => Vec::new(),
    };
    let shown_view = reals_of(snapshot, &format!("{key}{CURVE_VIEW}"));
    let mut view = [0.0; 4];

    for (slot, real) in view.iter_mut().zip(shown_view) {
        *slot = real as f32;
    }

    PanelRow::CurveMapping {
        control_id: control_id.to_owned(),
        curves: vec![CurvePoints {
            points: points_at(CURVE_POINTS),
            selected,
            line: points_at(CURVE_LINE),
            ground: points_at(CURVE_GROUND),
            ..CurvePoints::default()
        }],
        active_curve: 0,
        view,
        enabled: true,
    }
}

fn entry_options(entries: &[ListedEntry]) -> Vec<ChoiceOption> {
    entries
        .iter()
        .map(|entry| ChoiceOption {
            identifier: entry.id.clone(),
            label: entry.label.clone(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect()
}

fn ranged_number(
    snapshot: &AppWindowSnapshot,
    path: &str,
    title: &str,
    (step, precision): (f64, u8),
    unit: Option<String>,
) -> PanelRow {
    let bounds = host_bounds(snapshot, path);
    let (minimum, maximum) = bounds.unwrap_or_default();
    let node = property(path, title, number_control(NumberLimits { minimum, maximum, step, precision }, unit, None));

    if bounds.is_some() { node } else { disabled(node) }
}

fn choice_with_reason(path: &str, title: &str, options: &[(&str, &str)], marked: &str, reason: &str) -> PanelRow {
    let mut shown = choice_options(options);

    if !reason.is_empty()
        && let Some(option) = shown.iter_mut().find(|option| option.identifier == marked)
    {
        option.arrives = Some(reason.to_owned());
        option.tooltip = Some(reason.to_owned());
    }

    property(path, title, PropertyControl::Choice { options: shown, expanded: false })
}

fn picture_marker(picture_id: PictureId, width_points: f32, height_points: f32, operator_id: &str) -> PanelRow {
    let PictureId(picture) = picture_id;
    let marker = format!("{PICTURE_ICON_PREFIX}{picture}:{width_points}:{height_points}:{operator_id}");
    let rows = (height_points / PICTURE_ROW_POINTS).ceil().max(1.0) as usize;
    let mut children = vec![PanelRow::Label { text: String::new(), icon: Some(marker) }];

    children.extend((1..rows).map(|_| label("")));

    PanelRow::Column { children, aligned: true, heading: None }
}

fn headed_column(heading_text: &str, children: Vec<PanelRow>) -> PanelRow {
    let mut nodes = vec![label(heading_text)];

    nodes.extend(children);

    PanelRow::Column { children: nodes, aligned: true, heading: None }
}

fn headed(heading_text: &str, nodes: Vec<PanelRow>) -> PanelRow {
    let rows = nodes
        .into_iter()
        .enumerate()
        .map(|(index, node)| {
            let shown_heading = if index == 0 { heading_text } else { "" };

            PanelRow::Split {
                factor: PROPERTY_SPLIT_FACTOR,
                children: vec![heading(shown_heading), PanelRow::Row { children: vec![node], aligned: false }],
            }
        })
        .collect();

    PanelRow::Column { children: rows, aligned: true, heading: None }
}

fn grid_rows(columns: usize, cells: Vec<PanelRow>) -> Vec<PanelRow> {
    let columns = columns.max(1);
    let mut rows = Vec::new();
    let mut cells = cells.into_iter().peekable();

    while cells.peek().is_some() {
        let mut line: Vec<PanelRow> = cells.by_ref().take(columns).collect();

        line.resize_with(columns, || label(""));
        rows.push(PanelRow::Row { children: line, aligned: false });
    }

    rows
}

fn container_of(kind: &str, arguments: &[String], children: Vec<PanelRow>, binding: &Binding<'_>) -> Option<PanelRow> {
    let argument = |index: usize| arguments.get(index).cloned().unwrap_or_default();

    let node = match kind {
        "headed_column" => headed_column(&argument(0), children),
        "headed" => headed(&argument(0), children),
        "row" => PanelRow::Row { children, aligned: true },
        "spaced_row" => PanelRow::Row { children, aligned: false },
        "column" => PanelRow::Column { children, aligned: true, heading: None },
        "boxed" => PanelRow::Boxed { children },
        "pulldown" => PanelRow::Pulldown { children },
        "spaced_column" => PanelRow::Column { children, aligned: false, heading: None },
        "bar" => PanelRow::Bar { children },
        "split" => PanelRow::Split { factor: number_of(&argument(0)) as f32, children },
        "inactive" => PanelRow::Inactive { children },
        "inactive_when" if binding.holds(&argument(0)) => {
            PanelRow::Inactive { children: vec![single_or_column(children)] }
        }
        "inactive_when" => single_or_column(children),
        "active" => PanelRow::ActiveWhen { condition: argument(0).into(), children },
        "tooltip" => PanelRow::Tooltip { text: argument(0), children },
        "presented" => PanelRow::Presented { look: binding.snapshot.look(&argument(0)).cloned()?, children },
        _ => return None,
    };

    Some(node)
}

fn single_or_column(mut children: Vec<PanelRow>) -> PanelRow {
    match children.len() {
        1 => children.remove(0),
        _ => PanelRow::Column { children, aligned: true, heading: None },
    }
}

fn nested(lines: &[FormLine<'_>], binding: &Binding<'_>) -> Vec<PanelRow> {
    let mut built = Vec::new();
    let mut index = 0;

    while index < lines.len() {
        let line = &lines[index];
        let start = index + 1;
        let end =
            lines[start..].iter().position(|next| next.depth <= line.depth).map_or(lines.len(), |found| start + found);
        let children = &lines[start..end];

        index = end;
        if line.condition.is_some_and(|condition| !binding.holds(condition)) {
            continue;
        }

        let arguments: Vec<String> = line.arguments.iter().map(|text| binding.bound(text)).collect();

        match line.kind {
            "enabled" => {
                let enabled = binding.holds(arguments.first().map_or("", String::as_str));
                let shown = nested(children, binding);

                built.extend(shown.into_iter().map(|child| if enabled { child } else { disabled(child) }));
            }
            "group" => built.extend(nested(children, binding)),
            GRID_LINE => built.extend(grid_rows(
                number_of(arguments.first().map_or("", String::as_str)) as usize,
                nested(children, binding),
            )),
            "lines" => built.extend(arguments.first().map_or("", String::as_str).lines().map(label)),
            "disabled" => built.extend(nested(children, binding).into_iter().map(disabled)),
            "each" => {
                let list = arguments.first().map_or("", String::as_str);

                for entry in binding.snapshot.list(list) {
                    built.extend(nested(
                        children,
                        &Binding {
                            snapshot: binding.snapshot,
                            entry: Some(entry),
                            typed_choices: binding.typed_choices,
                        },
                    ));
                }
            }
            TYPED_CHOICE => {
                let argument = |index: usize| arguments.get(index).map_or("", String::as_str);
                let control =
                    PropertyControl::Choice { options: (binding.typed_choices)(argument(2)), expanded: false };

                built.push(property(argument(0), argument(1), control));
            }
            kind => {
                let node = match parse_form_leaf(kind, &arguments, binding.snapshot) {
                    Some(leaf) => Some(leaf),
                    None => container_of(kind, &arguments, nested(children, binding), binding),
                };

                built.extend(node);
            }
        }
    }

    built
}

pub fn form_of_prefixed_table(table: &str, snapshot: &AppWindowSnapshot, prefix: &str) -> RegionLayout {
    form_of_table(&table.replace("{prefix}", prefix), snapshot)
}

pub fn form_of_prefixed_typed_table(
    table: &str,
    snapshot: &AppWindowSnapshot,
    prefix: &str,
    typed_choices: TypedChoices,
) -> RegionLayout {
    form_of_typed_table(&table.replace("{prefix}", prefix), snapshot, typed_choices)
}

pub fn property(path: &str, title: &str, control: PropertyControl) -> PanelRow {
    PanelRow::Property {
        field: PanelField::of(path.to_owned()),
        label: title.to_owned(),
        control,
        icon: None,
        enabled: true,
    }
}

pub fn toggle(path: &str, title: &str) -> PanelRow {
    property(path, title, PropertyControl::Toggle)
}

pub fn real_number(path: &str, title: &str, minimum: f64, maximum: f64, step: f64, precision: u8) -> PanelRow {
    property(path, title, number_control(NumberLimits { minimum, maximum, step, precision }, None, None))
}

pub fn text_field(path: &str, title: &str) -> PanelRow {
    property(path, title, PropertyControl::Text)
}

pub fn operator(operation: PressedOperation, title: &str) -> PanelRow {
    PanelRow::Operator { operation, label: title.to_owned(), icon: None, enabled: true }
}

pub fn label(text: &str) -> PanelRow {
    PanelRow::Label { text: text.to_owned(), icon: None }
}

pub fn heading(text: &str) -> PanelRow {
    styled(text, LabelAlignment::Right, LabelTone::Normal)
}

pub fn label_with_tooltip(text: &str, tooltip: &str) -> PanelRow {
    PanelRow::Tooltip { text: tooltip.to_owned(), children: vec![label(text)] }
}

pub fn pressable_picture(picture_id: PictureId, width_points: f32, height_points: f32, operator_id: &str) -> PanelRow {
    picture_marker(picture_id, width_points, height_points, operator_id)
}

fn arriving(label_text: &str, issue: &str) -> PanelRow {
    let operation = PressedOperation::Arriving { issue: issue.to_owned(), label: label_text.to_owned() };

    if label_text.is_empty() {
        return disabled(operator(operation, &format!("Arrives with {issue}")));
    }

    PanelRow::Tooltip {
        text: format!("{label_text}: arrives with {issue}"),
        children: vec![disabled(operator(operation, label_text))],
    }
}

pub fn disabled(node: PanelRow) -> PanelRow {
    let off = |children: Vec<PanelRow>| -> Vec<PanelRow> { children.into_iter().map(disabled).collect() };

    match node {
        PanelRow::Property { field, label, control, icon, .. } => {
            PanelRow::Property { field, label, control, icon, enabled: false }
        }
        PanelRow::Operator { operation, label, icon, .. } => {
            PanelRow::Operator { operation, label, icon, enabled: false }
        }
        PanelRow::Row { children, aligned } => PanelRow::Row { children: off(children), aligned },
        PanelRow::Column { children, aligned, heading } => {
            PanelRow::Column { children: off(children), aligned, heading }
        }
        PanelRow::Split { factor, children } => PanelRow::Split { factor, children: off(children) },
        PanelRow::Boxed { children } => PanelRow::Boxed { children: off(children) },
        PanelRow::Shown { condition, children } => PanelRow::Shown { condition, children: off(children) },
        PanelRow::ColourRamp { control_id, stops, active, .. } => {
            PanelRow::ColourRamp { control_id, stops, active, enabled: false }
        }
        PanelRow::CurveMapping { control_id, curves, active_curve, view, .. } => {
            PanelRow::CurveMapping { control_id, curves, active_curve, view, enabled: false }
        }
        PanelRow::Tooltip { text, children } => PanelRow::Tooltip { text, children: off(children) },
        PanelRow::ActiveWhen { condition, children } => PanelRow::ActiveWhen { condition, children: off(children) },
        PanelRow::EnabledWhen { condition, children } => PanelRow::EnabledWhen { condition, children: off(children) },
        PanelRow::Indented { levels, children } => PanelRow::Indented { levels, children: off(children) },
        PanelRow::Inactive { children } => PanelRow::Inactive { children: off(children) },
        PanelRow::Pulldown { children } => PanelRow::Pulldown { children: off(children) },
        PanelRow::Bar { children } => PanelRow::Bar { children: off(children) },
        PanelRow::Presented { look, children } => PanelRow::Presented { look, children: off(children) },
        other @ (PanelRow::Label { .. }
        | PanelRow::StyledLabel { .. }
        | PanelRow::Separator
        | PanelRow::FlexibleSpace
        | PanelRow::Picture { .. }
        | PanelRow::Scope { .. }
        | PanelRow::Progress { .. }) => other,
    }
}

struct TooltipSource<'source> {
    definition: &'source FormDefinition,
    snapshot: &'source AppWindowSnapshot,
}

impl TooltipSource<'_> {
    fn tooltip_of(&self, control_id: &str) -> Option<String> {
        let supplied = self.snapshot.text(&format!("{TOOLTIP_TEXT_PREFIX}{control_id}"));
        if !supplied.is_empty() {
            return Some(supplied.to_owned());
        }

        self.definition.parse_tooltip(control_id).map(|tooltip| tooltip.0.to_owned())
    }

    fn with_tooltip(&self, node: PanelRow) -> PanelRow {
        match node {
            PanelRow::Property { ref field, .. } => self.wrapped(field.path().to_owned(), node),
            PanelRow::Operator { ref operation, .. } => self.wrapped(operation.control_id(), node),
            PanelRow::Row { children, aligned } => PanelRow::Row { children: self.with_tooltips(children), aligned },
            PanelRow::Column { children, aligned, heading } => {
                PanelRow::Column { children: self.with_tooltips(children), aligned, heading }
            }
            PanelRow::Split { factor, children } => PanelRow::Split { factor, children: self.with_tooltips(children) },
            PanelRow::Boxed { children } => PanelRow::Boxed { children: self.with_tooltips(children) },
            PanelRow::Shown { condition, children } => {
                PanelRow::Shown { condition, children: self.with_tooltips(children) }
            }
            other => other,
        }
    }

    fn wrapped(&self, control_id: String, node: PanelRow) -> PanelRow {
        match self.tooltip_of(&control_id) {
            Some(text) => PanelRow::Tooltip { text, children: vec![node] },
            None => node,
        }
    }

    fn with_tooltips(&self, nodes: Vec<PanelRow>) -> Vec<PanelRow> {
        nodes.into_iter().map(|node| self.with_tooltip(node)).collect()
    }

    fn attach_to_panel(&self, panel: &mut PanelLayout) {
        panel.header = self.with_tooltips(std::mem::take(&mut panel.header));
        panel.body = self.with_tooltips(std::mem::take(&mut panel.body));

        for child in &mut panel.children {
            self.attach_to_panel(child);
        }
    }
}

pub fn attach_tooltips(layout: &mut RegionLayout, definition: &FormDefinition, snapshot: &AppWindowSnapshot) {
    let source = TooltipSource { definition, snapshot };

    for panel in &mut layout.panels {
        source.attach_to_panel(panel);
    }
}

pub struct LabelMeasure<'atlas> {
    pub atlas: &'atlas mut TextMeasure,
    pub text_size_points: f32,
    pub widget_unit_points: f32,
}

fn wrapped_lines(text: &str, width_points: f32, measure: &mut LabelMeasure<'_>) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();

    for word in text.split_whitespace() {
        let mut candidate = line.clone();

        if !candidate.is_empty() {
            candidate.push(' ');
        }

        candidate.push_str(word);

        let fits = measure.atlas.measure_width_points(&candidate, measure.text_size_points) <= width_points;

        if fits || line.is_empty() {
            line = candidate;
        } else {
            lines.push(std::mem::take(&mut line));
            line.push_str(word);
        }
    }

    if !line.is_empty() {
        lines.push(line);
    }

    lines
}

fn wrap_node(node: &PanelRow, width_points: f32, measure: &mut LabelMeasure<'_>) -> PanelRow {
    match node {
        PanelRow::Label { text, icon: None }
            if measure.atlas.measure_width_points(text, measure.text_size_points) > width_points =>
        {
            let children = wrapped_lines(text, width_points, measure).iter().map(|line| label(line)).collect();

            PanelRow::Column { children, aligned: true, heading: None }
        }
        PanelRow::Column { children, aligned, heading } => PanelRow::Column {
            children: children.iter().map(|child| wrap_node(child, width_points, measure)).collect(),
            aligned: *aligned,
            heading: heading.clone(),
        },
        PanelRow::Boxed { children } => {
            PanelRow::Boxed { children: children.iter().map(|child| wrap_node(child, width_points, measure)).collect() }
        }
        other => other.clone(),
    }
}

pub fn wrap_long_labels(layout: &mut RegionLayout, region_width_points: f32, measure: &mut LabelMeasure<'_>) {
    let width_points = (region_width_points - PANEL_INSET_UNITS * measure.widget_unit_points).max(1.0);

    for panel in &mut layout.panels {
        let wrapped = panel.body.iter().map(|node| wrap_node(node, width_points, measure)).collect();

        panel.body = wrapped;
    }
}
