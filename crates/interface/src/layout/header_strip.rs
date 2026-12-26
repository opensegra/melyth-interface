use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitAction, HitTarget, TextEditing, WidgetKind, WidgetStates};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::tree::placed_tree::{PlacedTree, PlacedWidget};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_draw_list::widget_colours::{InterfaceTheme, WidgetColours};
use melyth_interface_draw::draw_list::{
    DrawItem, DrawList, IconMark, LineSegment, MenuChevron, RoundBox, RoundedCorners, TextRun, TextStyle,
};
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::layout::header_number_field::{PaintedNumber, number_width_points, push_number};
use crate::layout::header_widget::{
    BUTTON_HEIGHT_POINTS, HeaderControl, HeaderGroup, NumberFace, NumberFill, number_colours_of, widget_box_of,
};
use crate::layout::interface_metrics::InterfaceMetrics;
use crate::layout::text_icon_pad::{ICON_MENU_PAD, LABEL_PAD, MENU_PAD, OPERATOR_PAD, POPOVER_PAD, TextIconPad};
use crate::layout::widget_identity::{widget_id_of, widget_id_of_element};
use crate::layout::widget_look::{WidgetFlags, WidgetLook};
use crate::layout::widget_shape_presets::{menu_arrow_text_room_points, menu_chevron};
use melyth_foundation::data_block_store::Store;
use melyth_foundation::interface_theme::space_colours::{SpaceKind, space_colours};
use melyth_foundation::interface_theme::text_caret::text_caret_colour;
use melyth_screen_values::screen_geometry::header_metrics::HEADER_POINTS;

pub const HEADER_HEIGHT_POINTS: f32 = HEADER_POINTS;
pub const EDGE_INSET_POINTS: f32 = 8.0;
pub const ITEM_GAP_POINTS: f32 = 5.0;
pub const SEPARATOR_WIDTH_POINTS: f32 = 6.0;

const ICON_POINTS: f32 = 16.0;
const TEXT_MARGIN_FACTOR: f32 = 0.4;
const SPACER_WIDTH_UNITS: f32 = 0.3;
const SPACER_PAD_FACTOR: f32 = 8.0;
const ICON_LABEL_GAP_POINTS: f32 = 2.0;
const DIMMED_ALPHA: f32 = 0.5;
const CURSOR_WIDTH_POINTS: f32 = 1.5;
const CLEAR_ICON: &str = "PANEL_CLOSE";
const CLEAR_TOOLTIP: &str = "Clear the search";
pub const CLEAR_SUFFIX: &str = ".clear";

#[derive(Clone, Debug, PartialEq)]
pub enum HeaderItem {
    Menu(HeaderControl),
    Button(HeaderControl),
    Toggle {
        control: HeaderControl,
        on: bool,
    },
    Field {
        control: HeaderControl,
        text: String,
        placeholder: String,
        width_points: f32,
        editing: Option<TextEditing>,
        clears: bool,
    },
    Number {
        control: HeaderControl,
        value_text: String,
        editing: Option<TextEditing>,
    },
    Choice {
        control: HeaderControl,
        options: Vec<ChoiceOption>,
        current: String,
        hovered_option: Option<usize>,
    },
    Swatch {
        control: HeaderControl,
        colour: Rgba,
    },
    Mark(HeaderControl),
    Separator,
    Gap(f32),
    Flexible,
}

#[derive(Clone, Copy, Debug)]
pub struct HeaderShown<'shown> {
    pub scrolled_points: f32,
    pub hovered: Option<&'shown str>,
    pub space: SpaceKind,
}

impl HeaderShown<'_> {
    pub fn in_space(space: SpaceKind) -> HeaderShown<'static> {
        HeaderShown { scrolled_points: 0.0, hovered: None, space }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LaidOutHeader {
    pub draw: DrawList,
    pub targets: Store<HitTarget>,
    pub items: Vec<PlacedWidget>,
    pub content_width_points: f32,
    pub room_width_points: f32,
    pub opening_end: (usize, usize),
    pub fixed_end: Option<(usize, usize)>,
}

impl LaidOutHeader {
    pub fn hidden_points(&self) -> f32 {
        (self.content_width_points - self.room_width_points).max(0.0)
    }

    pub fn scrolls(&self) -> bool {
        self.hidden_points() > 0.5
    }
}

pub fn scrolled_by(offset_points: f32, by_points: f32, hidden_points: f32) -> f32 {
    (offset_points + by_points).clamp(0.0, hidden_points)
}

const SETTLED_POINTS: f32 = 0.01;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HeaderStrip {
    offset_points: f32,
    hidden_points: f32,
    tree: PlacedTree,
}

impl HeaderStrip {
    pub fn laid_out(
        &mut self,
        bar: PointRect,
        items: &[HeaderItem],
        hovered: Option<&str>,
        space: SpaceKind,
        theme: &InterfaceTheme,
        atlas: &mut TextMeasure,
    ) -> LaidOutHeader {
        let laid = lay_out_header(
            bar,
            items,
            HeaderShown { scrolled_points: self.offset_points, hovered, space },
            theme,
            atlas,
        );

        self.adopt_laid(&laid);

        laid
    }

    pub fn adopt_laid(&mut self, laid: &LaidOutHeader) {
        let targets: Vec<HitTarget> = laid.targets.iter().cloned().collect();

        self.adopt_room(laid.hidden_points());
        self.tree = PlacedTree::of_placed(&laid.draw.items, &targets, &laid.items);
    }

    pub fn tree(&self) -> &PlacedTree {
        &self.tree
    }

    pub fn adopt_room(&mut self, hidden_points: f32) {
        self.hidden_points = hidden_points;
        self.offset_points = self.offset_points.min(hidden_points);
    }

    pub fn adopt_measured(&mut self, content_points: f32, shown_points: f32) {
        self.adopt_room((content_points - shown_points).max(0.0).ceil());
    }

    pub fn hidden_points(&self) -> f32 {
        self.hidden_points
    }

    pub fn offset_points(&self) -> f32 {
        self.offset_points
    }

    pub fn scrolls(&self) -> bool {
        self.hidden_points > 0.5
    }

    pub fn scrolled(&mut self, delta_x_points: f32, delta_y_points: f32) -> bool {
        let sideways = if delta_x_points.abs() > delta_y_points.abs() { delta_x_points } else { delta_y_points };

        self.nudged(-sideways)
    }

    pub fn nudged(&mut self, by_points: f32) -> bool {
        let wanted = scrolled_by(self.offset_points, by_points, self.hidden_points);

        if (wanted - self.offset_points).abs() < SETTLED_POINTS {
            return false;
        }

        self.offset_points = wanted;

        true
    }
}

pub fn choice_shown(path: &str, options: Vec<ChoiceOption>, current: ShownValue) -> HitAction {
    HitAction::SetProperty {
        field: path.to_owned().into(),
        control: PropertyControl::Choice { options, expanded: false },
        current,
        element: None,
    }
}

pub fn flag_held(path: &str, on: bool) -> HitAction {
    HitAction::SetProperty {
        field: path.to_owned().into(),
        control: PropertyControl::Toggle,
        current: ShownValue::Flag(on),
        element: None,
    }
}

pub fn text_held(path: &str, text: &str) -> HitAction {
    HitAction::SetProperty {
        field: path.to_owned().into(),
        control: PropertyControl::Text,
        current: ShownValue::Text(text.to_owned()),
        element: None,
    }
}

pub fn arrives_tooltip(title: &str, arrives: &str) -> String {
    if arrives.is_empty() { title.to_owned() } else { format!("{title} arrives with {arrives}") }
}

pub fn offered_choice(identifier: &str, label: &str, icon: Option<&str>) -> ChoiceOption {
    ChoiceOption {
        identifier: identifier.to_owned(),
        label: label.to_owned(),
        icon: icon.map(str::to_owned),
        tooltip: None,
        arrives: None,
    }
}

fn kind_of(placed: &HeaderItem) -> WidgetKind {
    match placed {
        HeaderItem::Menu(_) => WidgetKind::Menu,
        HeaderItem::Toggle { .. } => WidgetKind::Toggle,
        HeaderItem::Field { .. } => WidgetKind::TextField,
        HeaderItem::Number { control, .. } => match control.number_fill {
            Some(NumberFill { face: NumberFace::Slider, .. }) => WidgetKind::Slider,
            _ => WidgetKind::Number,
        },
        HeaderItem::Choice { .. } => WidgetKind::Tab,
        HeaderItem::Swatch { .. } => WidgetKind::Colour,
        _ => WidgetKind::Button,
    }
}

fn control_of(placed: &HeaderItem) -> Option<&HeaderControl> {
    match placed {
        HeaderItem::Menu(control) | HeaderItem::Button(control) | HeaderItem::Mark(control) => Some(control),
        HeaderItem::Toggle { control, .. }
        | HeaderItem::Field { control, .. }
        | HeaderItem::Number { control, .. }
        | HeaderItem::Choice { control, .. }
        | HeaderItem::Swatch { control, .. } => Some(control),
        HeaderItem::Separator | HeaderItem::Gap(_) | HeaderItem::Flexible => None,
    }
}

fn pad_of(placed: &HeaderItem, control: &HeaderControl) -> TextIconPad {
    match placed {
        HeaderItem::Mark(_) => LABEL_PAD,
        HeaderItem::Menu(_) if !control.shows_arrow() => MENU_PAD,
        HeaderItem::Menu(_) if control.icon.is_some() => ICON_MENU_PAD,
        HeaderItem::Menu(_) => POPOVER_PAD,
        _ => OPERATOR_PAD,
    }
}

fn width_of(placed: &HeaderItem, theme: &InterfaceTheme, atlas: &mut TextMeasure) -> f32 {
    match placed {
        HeaderItem::Separator => SEPARATOR_WIDTH_POINTS,
        HeaderItem::Gap(points) => *points,
        HeaderItem::Flexible => SPACER_WIDTH_UNITS * theme.widget_unit_points,
        HeaderItem::Field { width_points, .. } => *width_points,
        HeaderItem::Number { control, .. } => number_width_points(control, theme, atlas),
        HeaderItem::Choice { options, .. } => options.len() as f32 * BUTTON_HEIGHT_POINTS,
        _ => {
            let Some(control) = control_of(placed) else { return 0.0 };

            if let Some(width_points) = control.fixed_width_points {
                return width_points;
            }

            let label = control.label.as_deref().unwrap_or_default();
            let text_points = atlas.measure_width_points(label, theme.text_size_points);
            let padded = pad_of(placed, control).padded_width_points(
                theme.widget_unit_points * control.scale_x,
                control.label.is_some(),
                control.icon.is_some(),
                text_points,
            );

            padded.max(control.least_width_points) * control.scale_x
        }
    }
}

fn square_in(rect: PointRect, x: f32, side_points: f32) -> PointRect {
    PointRect::new(x.floor(), (rect.y + (rect.height - side_points) / 2.0).floor(), side_points, side_points)
}

fn push_backdrop(list: &mut DrawList, bar: PointRect, space: SpaceKind) {
    let back = Rgba { alpha: 1.0, ..space_colours(space).header };

    list.push(DrawItem::RoundBox(RoundBox {
        rect: bar,
        radius_points: 0.0,
        corners: RoundedCorners::NONE,
        fill_top: back,
        fill_bottom: back,
        outline: back,
        emboss: None,
    }));
}

fn is_pulldown(placed: &HeaderItem) -> bool {
    matches!(placed, HeaderItem::Menu(control) if !control.paints_box_when_idle())
}

fn lit_flags_of(placed: &HeaderItem, flags: WidgetFlags) -> WidgetFlags {
    if !is_pulldown(placed) {
        return flags;
    }

    WidgetFlags { hovered: false, selected: flags.selected || flags.hovered, disabled: flags.disabled, standing: None }
}

fn colours_for<'theme>(placed: &HeaderItem, theme: &'theme InterfaceTheme) -> &'theme WidgetColours {
    match placed {
        HeaderItem::Menu(_) if is_pulldown(placed) => &theme.pulldown,
        HeaderItem::Menu(_) => &theme.menu,
        HeaderItem::Field { .. } => &theme.text_field,
        HeaderItem::Number { control, .. } => number_colours_of(control, theme),
        HeaderItem::Toggle { .. } | HeaderItem::Choice { .. } => &theme.toggle,
        _ => &theme.regular,
    }
}

fn flags_of(placed: &HeaderItem, hovered: bool) -> WidgetFlags {
    let Some(control) = control_of(placed) else { return WidgetFlags::default() };

    let selected = control.held
        || matches!(placed, HeaderItem::Toggle { on: true, .. })
        || matches!(placed, HeaderItem::Field { editing: Some(_), .. });

    WidgetFlags { hovered: hovered && control.enabled, selected, disabled: !control.enabled, standing: None }
}

fn menu_chevron_of(placed: &HeaderItem, rect: PointRect, colour: Rgba) -> Option<MenuChevron> {
    if !control_of(placed).is_some_and(|control| control.shows_arrow()) {
        return None;
    }

    menu_chevron(rect, colour)
}

fn left_text_pad_points(placed: &HeaderItem, control: &HeaderControl, theme: &InterfaceTheme) -> f32 {
    if matches!(placed, HeaderItem::Mark(_)) && control.icon.is_none() {
        return InterfaceMetrics::from_theme(theme).pixel;
    }

    TEXT_MARGIN_FACTOR * theme.widget_unit_points
}

fn text_clip_of(rect: PointRect, bar: PointRect, arrow_room: f32) -> PointRect {
    let left = rect.x.max(bar.x);
    let right = (rect.max_x() - arrow_room).min(bar.max_x());

    PointRect::new(left, rect.y, (right - left).max(0.0), rect.height)
}

struct PaintedControl<'painted> {
    placed: &'painted HeaderItem,
    rect: PointRect,
    bar: PointRect,
    hovered: bool,
    space: SpaceKind,
}

fn push_control(list: &mut DrawList, painted: &PaintedControl<'_>, theme: &InterfaceTheme, atlas: &mut TextMeasure) {
    let Some(control) = control_of(painted.placed) else { return };

    let flags = flags_of(painted.placed, painted.hovered);
    let mut look = WidgetLook::resolve(colours_for(painted.placed, theme), lit_flags_of(painted.placed, flags));

    if matches!(painted.placed, HeaderItem::Mark(_)) {
        let colours = space_colours(painted.space);
        let label = if flags.selected { colours.header_text_highlighted } else { colours.header_text };

        look.text = label;
        look.mark = label;
    }

    if control.dim {
        look.mark.alpha *= DIMMED_ALPHA;
        look.text.alpha *= DIMMED_ALPHA;
    }

    let rect = painted.rect;
    let shown = shown_text(painted.placed, control);
    let arrow_room = if control.shows_arrow() { menu_arrow_text_room_points(rect.height) } else { 0.0 };
    let clip = text_clip_of(rect, painted.bar, arrow_room);
    let mut text_x = rect.x + left_text_pad_points(painted.placed, control, theme);

    let roundness = colours_for(painted.placed, theme).roundness;
    let boxed = !matches!(painted.placed, HeaderItem::Mark(_)) && control.draws_widget_box(flags);

    if boxed {
        list.push(DrawItem::RoundBox(widget_box_of(rect, control.group, &look, theme, roundness)));
    }

    if let HeaderItem::Swatch { colour, .. } = painted.placed {
        let mut swatch = widget_box_of(rect, control.group, &look, theme, roundness);

        swatch.fill_top = *colour;
        swatch.fill_bottom = *colour;
        list.push(DrawItem::RoundBox(swatch));
    }

    if let Some(icon) = control.icon.as_deref() {
        let centred = shown.is_none();
        let icon_x = if centred {
            rect.x + (rect.width - arrow_room - ICON_POINTS) / 2.0
        } else {
            text_x - ICON_LABEL_GAP_POINTS
        };

        list.push(DrawItem::Icon(IconMark {
            rect: square_in(rect, icon_x, ICON_POINTS),
            icon: icon.to_owned(),
            tint: look.mark,
            is_idle_tool: false,
        }));
        text_x += ICON_POINTS;
    }

    if let Some(label) = shown {
        let metrics = atlas.line_metrics(theme.text_size_points);
        let baseline_y = rect.y + (rect.height + metrics.ascent_points - metrics.descent_points.abs()) / 2.0;
        let dimmed = label_is_placeholder(painted.placed);

        list.push(DrawItem::Text(TextRun {
            baseline_origin: RegionPoint { x: text_x.floor(), y: baseline_y.floor() },
            text: label.to_owned(),
            size_points: theme.text_size_points,
            colour: if dimmed { theme.text_dimmed } else { look.text },
            clip: Some(clip),
            style: TextStyle::Widget,
        }));
    }

    if let Some(chevron) = menu_chevron_of(painted.placed, rect, look.mark) {
        list.push(DrawItem::MenuChevron(chevron));
    }

    push_cursor(list, painted.placed, rect, theme, atlas);
}

fn shown_text<'placed>(placed: &'placed HeaderItem, control: &'placed HeaderControl) -> Option<&'placed str> {
    match placed {
        HeaderItem::Field { text, placeholder, editing, .. } => match editing {
            Some(editing) => Some(editing.text.as_str()),
            None if text.is_empty() => Some(placeholder.as_str()),
            None => Some(text.as_str()),
        },
        _ => control.label.as_deref(),
    }
}

fn label_is_placeholder(placed: &HeaderItem) -> bool {
    matches!(placed, HeaderItem::Field { text, editing: None, .. } if text.is_empty())
}

fn push_cursor(
    list: &mut DrawList,
    placed: &HeaderItem,
    rect: PointRect,
    theme: &InterfaceTheme,
    atlas: &mut TextMeasure,
) {
    let HeaderItem::Field { editing: Some(editing), control, .. } = placed else { return };

    let icon = if control.icon.is_some() { ICON_POINTS } else { 0.0 };
    let before: String = editing.text.chars().take(editing.cursor_chars).collect();
    let text_x = rect.x + TEXT_MARGIN_FACTOR * theme.widget_unit_points + icon;
    let cursor_x = (text_x + atlas.measure_width_points(&before, theme.text_size_points)).min(rect.max_x() - 2.0);

    list.push(DrawItem::Line(LineSegment {
        from: RegionPoint { x: cursor_x, y: rect.y + 3.0 },
        to: RegionPoint { x: cursor_x, y: rect.max_y() - 3.0 },
        width_points: CURSOR_WIDTH_POINTS,
        colour: text_caret_colour(),
    }));
}

struct PaintedChoice<'painted> {
    control: &'painted HeaderControl,
    options: &'painted [ChoiceOption],
    current: &'painted str,
    hovered_option: Option<usize>,
    rect: PointRect,
    bar: PointRect,
}

fn push_choice(laid: &mut LaidOutHeader, painted: &PaintedChoice<'_>, theme: &InterfaceTheme, atlas: &mut TextMeasure) {
    let colours = &theme.toggle;
    let count = painted.options.len();
    let metrics = atlas.line_metrics(theme.text_size_points);

    for (index, option) in painted.options.iter().enumerate() {
        let element = u8::try_from(index).unwrap_or(u8::MAX);
        let rect = PointRect::new(
            painted.rect.x + index as f32 * BUTTON_HEIGHT_POINTS,
            painted.rect.y,
            BUTTON_HEIGHT_POINTS,
            painted.rect.height,
        );
        let flags = WidgetFlags {
            hovered: painted.hovered_option == Some(index),
            selected: option.identifier == painted.current,
            disabled: !painted.control.enabled,
            standing: None,
        };
        let look = WidgetLook::resolve(colours, flags);
        let group = HeaderGroup::in_row(index, count);

        laid.draw.push(DrawItem::RoundBox(widget_box_of(rect, group, &look, theme, colours.roundness)));

        match option.icon.as_deref() {
            Some(icon) => laid.draw.push(DrawItem::Icon(IconMark {
                rect: square_in(rect, rect.x + (rect.width - ICON_POINTS) / 2.0, ICON_POINTS),
                icon: icon.to_owned(),
                tint: look.mark,
                is_idle_tool: false,
            })),
            None => {
                let text_width = atlas.measure_width_points(&option.label, theme.text_size_points);
                let baseline_y = rect.y + (rect.height + metrics.ascent_points - metrics.descent_points.abs()) / 2.0;

                laid.draw.push(DrawItem::Text(TextRun {
                    baseline_origin: RegionPoint {
                        x: (rect.x + (rect.width - text_width) / 2.0).floor(),
                        y: baseline_y.floor(),
                    },
                    text: option.label.clone(),
                    size_points: theme.text_size_points,
                    colour: look.text,
                    clip: Some(rect),
                    style: TextStyle::Widget,
                }));
            }
        }

        let Some(touchable) = clipped_to_bar(rect, painted.bar) else {
            continue;
        };

        laid.targets.push(HitTarget {
            rect: touchable,
            widget: widget_id_of_element(&painted.control.control_id, element),
            kind: WidgetKind::Tab,
            control_id: painted.control.control_id.clone(),
            tooltip: Some(format!("{}: {}", painted.control.tooltip, option.label)),
            action: HitAction::SetProperty {
                field: painted.control.control_id.clone().into(),
                control: PropertyControl::Choice { options: painted.options.to_vec(), expanded: true },
                current: ShownValue::Choice(painted.current.to_owned()),
                element: Some(element),
            },
            enabled: painted.control.enabled,
            ..HitTarget::default()
        });
    }
}

fn target_for(placed: &HeaderItem, rect: PointRect) -> Option<HitTarget> {
    if matches!(placed, HeaderItem::Mark(_)) {
        return None;
    }

    let control = control_of(placed)?;
    let action = control.action.clone().unwrap_or(HitAction::ShowTooltip);

    Some(HitTarget {
        rect,
        widget: widget_id_of(&control.control_id),
        kind: kind_of(placed),
        control_id: control.control_id.clone(),
        tooltip: (!control.tooltip.is_empty()).then(|| control.tooltip.clone()),
        label: control.tooltip_label.clone(),
        drawn_text: control.label.clone().unwrap_or_default(),
        action,
        enabled: control.enabled,
    })
}

fn clear_rect_of(placed: &HeaderItem, rect: PointRect) -> Option<PointRect> {
    let HeaderItem::Field { text, editing, clears: true, .. } = placed else { return None };

    let drawn = editing.as_ref().map_or(text.as_str(), |editing| editing.text.as_str());
    if drawn.is_empty() {
        return None;
    }

    Some(square_in(rect, rect.max_x() - ICON_POINTS - ICON_LABEL_GAP_POINTS, ICON_POINTS))
}

fn push_clear(laid: &mut LaidOutHeader, placed: &HeaderItem, clear: PointRect, theme: &InterfaceTheme) {
    let Some(control) = control_of(placed) else { return };
    let Some(HitAction::SetProperty { field, .. }) = &control.action else { return };

    let control_id = format!("{}{CLEAR_SUFFIX}", control.control_id);
    let unset = PressedOperation::UnsetProperty { path: field.path().to_owned() };

    laid.draw.push(DrawItem::Icon(IconMark {
        rect: clear,
        icon: CLEAR_ICON.to_owned(),
        tint: theme.text_field.text,
        is_idle_tool: false,
    }));
    laid.targets.push(HitTarget {
        rect: clear,
        widget: widget_id_of(&control_id),
        kind: WidgetKind::Button,
        control_id,
        tooltip: Some(CLEAR_TOOLTIP.to_owned()),
        action: HitAction::RunOperator { operation: unset },
        enabled: control.enabled,
        ..HitTarget::default()
    });
}

fn gap_after(placed: &HeaderItem) -> f32 {
    match control_of(placed) {
        Some(control) if control.group.has_right => 0.0,
        _ => ITEM_GAP_POINTS,
    }
}

pub fn spread_of(items: &[HeaderItem], theme: &InterfaceTheme, atlas: &mut TextMeasure) -> (Vec<f32>, Vec<f32>) {
    let widths: Vec<f32> = items.iter().map(|placed| width_of(placed, theme, atlas)).collect();
    let last_placed = items.iter().rposition(|placed| !matches!(placed, HeaderItem::Flexible));
    let gaps = items
        .iter()
        .enumerate()
        .map(|(index, placed)| if Some(index) == last_placed { 0.0 } else { gap_after(placed) })
        .collect();

    (widths, gaps)
}

pub fn join_neighbours(items: &mut [HeaderItem]) {
    let runs: Vec<(usize, usize)> = run_spans_of(items);

    for (start, length) in runs {
        for (offset, placed) in items[start..start + length].iter_mut().enumerate() {
            if let Some(control) = control_in(placed) {
                control.group = HeaderGroup::in_row(offset, length);
            }
        }
    }
}

fn run_spans_of(items: &[HeaderItem]) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let mut run: Option<(usize, usize)> = None;

    for (index, placed) in items.iter().enumerate() {
        match (control_of(placed).is_some(), run) {
            (true, Some((start, length))) => run = Some((start, length + 1)),
            (true, None) => run = Some((index, 1)),
            (false, Some(span)) => {
                spans.push(span);
                run = None;
            }
            (false, None) => {}
        }
    }

    spans.extend(run);

    spans
}

pub fn apply_widget_states(items: &mut [HeaderItem], states: &WidgetStates) -> Option<String> {
    let mut hovered_id = None;

    for placed in items.iter_mut() {
        if let HeaderItem::Choice { control, options, hovered_option, .. } = placed {
            *hovered_option = options.iter().enumerate().position(|(index, _)| {
                u8::try_from(index)
                    .is_ok_and(|element| states.hovered == Some(widget_id_of_element(&control.control_id, element)))
            });
        }
        if let HeaderItem::Field { control, editing, .. } | HeaderItem::Number { control, editing, .. } = placed
            && states.editing.widget == Some(widget_id_of(&control.control_id))
        {
            *editing = Some(states.editing.clone());
        }

        let Some(control) = control_in(placed) else { continue };

        let widget = widget_id_of(&control.control_id);

        if states.pressed == Some(widget) {
            control.held = true;
        }
        if states.hovered == Some(widget) {
            hovered_id = Some(control.control_id.clone());
        }
    }

    hovered_id
}

pub fn control_in(placed: &mut HeaderItem) -> Option<&mut HeaderControl> {
    match placed {
        HeaderItem::Menu(control) | HeaderItem::Button(control) | HeaderItem::Mark(control) => Some(control),
        HeaderItem::Toggle { control, .. }
        | HeaderItem::Field { control, .. }
        | HeaderItem::Number { control, .. }
        | HeaderItem::Choice { control, .. }
        | HeaderItem::Swatch { control, .. } => Some(control),
        HeaderItem::Separator | HeaderItem::Gap(_) | HeaderItem::Flexible => None,
    }
}

pub fn lay_out_header(
    bar: PointRect,
    items: &[HeaderItem],
    shown: HeaderShown<'_>,
    theme: &InterfaceTheme,
    atlas: &mut TextMeasure,
) -> LaidOutHeader {
    let (widths, gaps) = spread_of(items, theme, atlas);

    place_measured_items(bar, items, (&widths, &gaps), shown, theme, atlas)
}

fn note_placed(laid: &mut LaidOutHeader, placed: &HeaderItem, (draw_from, targets_from): (usize, usize)) {
    let Some(control) = control_of(placed) else { return };

    laid.items.push(PlacedWidget::of_ranges(
        control.control_id.clone(),
        draw_from..laid.draw.items.len(),
        targets_from..laid.targets.len(),
    ));
}

fn clipped_to_bar(rect: PointRect, bar: PointRect) -> Option<PointRect> {
    let left = rect.x.max(bar.x);
    let right = rect.max_x().min(bar.max_x());

    (right > left).then(|| PointRect::new(left, rect.y, right - left, rect.height))
}

fn flexible_offsets(bar_width: f32, items: &[HeaderItem], spread: (&[f32], &[f32]), scale_factor: f32) -> Vec<f32> {
    let (widths, gaps) = spread;
    let mut offsets = vec![0.0; items.len()];
    let spacer_count = items.iter().filter(|placed| matches!(placed, HeaderItem::Flexible)).count();
    if spacer_count == 0 {
        return offsets;
    }

    let pad_points = (SPACER_PAD_FACTOR * scale_factor).trunc();
    let mut lefts = Vec::with_capacity(items.len());
    let mut left = EDGE_INSET_POINTS;

    for index in 0..items.len() {
        lefts.push(left);
        left += widths[index] + gaps[index];
    }

    let last = items.len() - 1;
    let buttons_width = ((lefts[last] + widths[last]).round() + SPACER_PAD_FACTOR * scale_factor).ceil();
    if bar_width <= buttons_width {
        return offsets;
    }

    let spacer_ends: Vec<f32> = items
        .iter()
        .enumerate()
        .filter(|(_, placed)| matches!(placed, HeaderItem::Flexible))
        .map(|(index, _)| (lefts[index] + widths[index]).round() + pad_points)
        .collect();
    let segment_width = bar_width / spacer_count as f32;
    let mut remaining = bar_width - buttons_width;
    let mut grown: f32 = 0.0;
    let mut order = 0;

    for (index, placed) in items.iter().enumerate() {
        offsets[index] = grown.floor();
        if !matches!(placed, HeaderItem::Flexible) {
            continue;
        }

        let overlap = if order + 1 == spacer_count {
            buttons_width - spacer_ends[order]
        } else {
            ((spacer_ends[order + 1] - spacer_ends[order]) / 2.0).trunc()
        };
        let spacer_end = (segment_width * (order + 1) as f32).trunc() - overlap;
        let spacer_start = spacer_ends[order] + grown;

        if spacer_end > spacer_start {
            let step = remaining.min(spacer_end - spacer_start);

            remaining -= step;
            grown += step;
        }

        order += 1;
    }

    offsets
}

pub fn region_scale_of(bar_width_points: f32, content_units: f32, widget_unit_points: f32) -> f32 {
    (bar_width_points / (content_units * widget_unit_points) - 1.0).clamp(0.0, 1.0)
}

fn region_scaled_spread(
    bar_width_points: f32,
    items: &[HeaderItem],
    spread: (&[f32], &[f32]),
    theme: &InterfaceTheme,
) -> (Vec<f32>, Vec<f32>) {
    let (mut widths, mut gaps) = (spread.0.to_vec(), spread.1.to_vec());

    for (index, placed) in items.iter().enumerate() {
        let Some(content_units) = control_of(placed).and_then(|control| control.region_scale_units) else { continue };

        let scale = region_scale_of(bar_width_points, content_units, theme.widget_unit_points);

        widths[index] *= scale;

        if scale <= 0.0 {
            gaps[index] = 0.0;
        }
    }

    (widths, gaps)
}

pub fn place_measured_items(
    bar: PointRect,
    items: &[HeaderItem],
    spread: (&[f32], &[f32]),
    shown: HeaderShown<'_>,
    theme: &InterfaceTheme,
    atlas: &mut TextMeasure,
) -> LaidOutHeader {
    let mut laid =
        LaidOutHeader { room_width_points: (bar.width - 2.0 * EDGE_INSET_POINTS).max(0.0), ..Default::default() };

    if bar.width <= 0.0 || bar.height <= 0.0 {
        return laid;
    }

    push_backdrop(&mut laid.draw, bar, shown.space);
    laid.draw.push(DrawItem::ClipPush(bar));
    laid.opening_end = (laid.draw.items.len(), laid.targets.len());

    let (widths, gaps) = region_scaled_spread(bar.width, items, spread, theme);
    let spread = (widths.as_slice(), gaps.as_slice());

    laid.content_width_points = widths.iter().chain(gaps.iter()).sum();

    let scale_factor = InterfaceMetrics::from_theme(theme).scale_roots.ui_scale_factor;
    let offsets = flexible_offsets(bar.width, items, spread, scale_factor);
    let hidden = (laid.content_width_points - laid.room_width_points).max(0.0);
    let top = bar.y + ((bar.height - BUTTON_HEIGHT_POINTS) / 2.0).floor();
    let scrolled = shown.scrolled_points.clamp(0.0, hidden);
    let mut x = bar.x + EDGE_INSET_POINTS - scrolled;

    for (index, placed) in items.iter().enumerate() {
        let rect = PointRect::new(x + offsets[index], top, widths[index], BUTTON_HEIGHT_POINTS);

        x += widths[index] + gaps[index];
        if matches!(placed, HeaderItem::Flexible) {
            laid.fixed_end.get_or_insert((laid.draw.items.len(), laid.targets.len()));
            continue;
        }

        let Some(touchable) = clipped_to_bar(rect, bar) else {
            continue;
        };

        let placed_from = (laid.draw.items.len(), laid.targets.len());

        let hovered = control_of(placed).is_some_and(|control| shown.hovered == Some(control.control_id.as_str()));

        if let HeaderItem::Choice { control, options, current, hovered_option } = placed {
            push_choice(
                &mut laid,
                &PaintedChoice { control, options, current, hovered_option: *hovered_option, rect, bar },
                theme,
                atlas,
            );
            note_placed(&mut laid, placed, placed_from);

            continue;
        }

        if let HeaderItem::Number { control, value_text, editing } = placed {
            push_number(
                &mut laid.draw,
                &PaintedNumber { control, value_text, editing: editing.as_ref(), rect, hovered, held: control.held },
                theme,
                atlas,
            );

            if let Some(target) = target_for(placed, touchable) {
                laid.targets.push(target);
            }

            note_placed(&mut laid, placed, placed_from);

            continue;
        }

        push_control(&mut laid.draw, &PaintedControl { placed, rect, bar, hovered, space: shown.space }, theme, atlas);

        let clear = clear_rect_of(placed, rect);
        let field_touch = match clear {
            Some(clear) => PointRect::new(touchable.x, touchable.y, (clear.x - touchable.x).max(0.0), touchable.height),
            None => touchable,
        };

        if let Some(target) = target_for(placed, field_touch) {
            laid.targets.push(target);
        }
        if let Some(clear) = clear {
            push_clear(&mut laid, placed, clear, theme);
        }

        note_placed(&mut laid, placed, placed_from);
    }

    laid.draw.push(DrawItem::ClipPop);

    laid
}
