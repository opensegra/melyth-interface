use crate::components::breadcrumb_row::{Crumb, CrumbEnd, breadcrumb_row};
use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::WidgetStates;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::layout_leaf::LeafNeighbours;
use crate::layout::shown_row_values::{RowPaint, ShownRowValues};
use crate::panels::panel_row::PanelRow;
use crate::panels::template_texts::{TemplateText, template_text};
use melyth_action_values::operator_connection::OperatorId;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::PointRect;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;

use crate::region::properties_navigation::{ContextCrumb, PropertiesNavigation};

const PANEL_SPACE_UNITS: f32 = 0.4;

pub struct ContextRowShown<'shown> {
    pub shown_tab: &'shown str,
    pub is_pinned: bool,
    pub states: &'shown WidgetStates,
    pub theme: &'shown InterfaceTheme,
}

pub fn context_row_height_points(widget_unit_points: f32) -> f32 {
    widget_unit_points + 2.0 * (PANEL_SPACE_UNITS * widget_unit_points).round()
}

fn item_row(row: PointRect, unit: f32) -> PointRect {
    let space = (PANEL_SPACE_UNITS * unit).round();

    PointRect::new(row.x + space, row.y + space, (row.width - 2.0 * space).max(0.0), unit)
}

pub fn context_row_of(crumbs: &[ContextCrumb], is_pinned: bool) -> PanelRow {
    let shown: Vec<Crumb<'_>> = crumbs.iter().map(|crumb| Crumb { title: &crumb.title, icon: &crumb.icon }).collect();
    let pin = CrumbEnd {
        operation: PressedOperation::of_operator(OperatorId::BUTTONS_TOGGLE_PIN),
        icon: template_text(if is_pinned { TemplateText::PinnedIcon } else { TemplateText::UnpinnedIcon }),
        tooltip: template_text(TemplateText::PinTooltip),
    };

    breadcrumb_row(&shown, &pin)
}

pub fn lay_out_context_row(
    navigation: &PropertiesNavigation,
    row: PointRect,
    shown: &ContextRowShown<'_>,
    atlas: &mut TextMeasure,
) -> LaidOutRegion {
    if row.width <= 0.0 || row.height <= 0.0 {
        return LaidOutRegion::default();
    }

    let crumbs = navigation.find_tab(shown.shown_tab).map(|tab| tab.crumbs.as_slice()).unwrap_or_default();
    let context_row = context_row_of(crumbs, shown.is_pinned);
    let paint = RowPaint { states: shown.states, theme: shown.theme, atlas };
    let items = item_row(row, shown.theme.widget_unit_points);
    let mut laid = ShownRowValues::default().painted(&context_row, items, LeafNeighbours::default(), paint);

    laid.draw.items.insert(0, DrawItem::ClipPush(row));
    laid.draw.push(DrawItem::ClipPop);

    laid
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_context_row_is_crumbs_left_and_the_pin_after_a_stretchy_gap() {
        let crumbs = [
            ContextCrumb { title: "Cube".to_owned(), icon: "OBJECT_DATA".to_owned() },
            ContextCrumb { title: "Material".to_owned(), icon: "MATERIAL".to_owned() },
        ];
        let PanelRow::Row { children, aligned: false } = context_row_of(&crumbs, true) else {
            panic!("a row that is not aligned");
        };

        assert_eq!(context_row_height_points(20.0), 36.0);
        assert_eq!(children.len(), 5);
        assert!(
            matches!(&children[1], PanelRow::Label { text, icon: Some(icon) } if text.is_empty() && icon == "RIGHTARROW")
        );
        assert!(matches!(children[3], PanelRow::FlexibleSpace));
        assert!(format!("{:?}", children[4]).contains(template_text(TemplateText::PinnedIcon)));
    }
}
