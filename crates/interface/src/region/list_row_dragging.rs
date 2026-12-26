use melyth_actions::grease_pencil_data_action::LayerDropPlace;
use melyth_engine_session::part_lists::{BoneCollectionTree, StrokeTreeNodeKind, StrokeTreeRow};
use melyth_interface_draw::point_rect::RegionPoint;

use crate::hit_path::hit_list::{HitAction, HitList, HitTarget};
use crate::hit_path::list_row_drop::{ListRowDrop, RowLanding};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::{LogicalPointerButton, RegionEvent};
use crate::interface_widgets::pointer_thresholds::PointerThresholds;
use crate::panels::bone_collection_rows::BONE_COLLECTIONS;
use crate::panels::properties_content::{ListRowOperator, PropertiesContent};
use crate::panels::stroke_layer_rows::LAYER_TREE_LIST;
use crate::region::melyth_region_lists::SHAPE_KEYS;

const GROUP_MENU: &str = "GREASE_PENCIL_MT_group_context_menu";
const SHAPE_KEY_MENU: &str = "MESH_MT_shape_key_tree_context_menu";
const BONE_COLLECTION_MENU: &str = "ARMATURE_MT_collection_tree_context_menu";
const CANCEL_KEY: &str = "escape";

#[derive(Clone, Debug, PartialEq)]
struct HeldRow {
    row: ListRowOperator,
    pressed_at: RegionPoint,
    moves: bool,
    landing: Option<RowLanding>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RowDragStep {
    Started(ListRowOperator),
    Moved,
    Dropped(Option<ListRowDrop>),
    Cancelled,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListRowDrag {
    held: Option<HeldRow>,
    thresholds: PointerThresholds,
}

fn row_of(target: &HitTarget) -> Option<&ListRowOperator> {
    match &target.action {
        HitAction::RunOperator { operation: PressedOperation::ListRow(row) } if target.enabled => Some(row),
        _ => None,
    }
}

fn half_of(fraction: f32) -> LayerDropPlace {
    if fraction < 0.5 { LayerDropPlace::Above } else { LayerDropPlace::Below }
}

fn holds_rows(depths: &[usize], group: usize) -> bool {
    depths.get(group).zip(depths.get(group + 1)).is_some_and(|(group, next)| next > group)
}

fn is_inside(depths: &[usize], group: usize, row: usize) -> bool {
    let Some(depth) = depths.get(group) else { return false };

    row > group && depths.get(group + 1..=row).is_some_and(|between| between.iter().all(|found| found > depth))
}

fn third_of(depths: &[usize], onto: usize, fraction: f32) -> LayerDropPlace {
    if fraction < 1.0 / 3.0 {
        LayerDropPlace::Above
    } else if fraction < 2.0 / 3.0 || holds_rows(depths, onto) {
        LayerDropPlace::Into
    } else {
        LayerDropPlace::Below
    }
}

fn layer_place(tree: &[StrokeTreeRow], from: usize, onto: usize, fraction: f32) -> Option<LayerDropPlace> {
    let depths: Vec<usize> = tree.iter().map(|row| row.depth).collect();

    if is_inside(&depths, from, onto) {
        return None;
    }

    Some(match tree.get(onto)?.kind {
        StrokeTreeNodeKind::Layer => half_of(fraction),
        StrokeTreeNodeKind::Group(_) => third_of(&depths, onto, fraction),
    })
}

fn collection_place(tree: &BoneCollectionTree, from: usize, onto: usize, fraction: f32) -> Option<LayerDropPlace> {
    let depths: Vec<usize> = tree.rows.iter().map(|row| row.depth).collect();

    (!is_inside(&depths, from, onto)).then(|| third_of(&depths, onto, fraction))
}

fn place_of(content: &PropertiesContent, held: &ListRowOperator, onto: usize, fraction: f32) -> Option<LayerDropPlace> {
    if held.index == onto {
        return None;
    }

    match held.list.as_str() {
        LAYER_TREE_LIST => layer_place(&content.stroke_layers.as_ref()?.tree, held.index, onto, fraction),
        BONE_COLLECTIONS => collection_place(content.bone_collections.as_ref()?, held.index, onto, fraction),
        SHAPE_KEYS => Some(half_of(fraction)).filter(|place| onto > 0 || *place == LayerDropPlace::Below),
        _ => None,
    }
}

fn can_be_dragged(row: &ListRowOperator) -> bool {
    match row.list.as_str() {
        LAYER_TREE_LIST | BONE_COLLECTIONS => true,
        SHAPE_KEYS => row.index > 0,
        _ => false,
    }
}

fn landing_at(
    hits: &HitList,
    content: &PropertiesContent,
    held: &ListRowOperator,
    point: RegionPoint,
) -> Option<RowLanding> {
    hits.targets.iter().find_map(|target| {
        let row = row_of(target).filter(|row| row.list == held.list)?;
        let rect = target.rect;

        if point.y < rect.y || point.y >= rect.max_y() {
            return None;
        }

        let place = place_of(content, held, row.index, (point.y - rect.y) / rect.height)?;

        Some(RowLanding { widget: target.widget, row: row.index, place })
    })
}

pub fn row_menu_at<'hits>(
    hits: &'hits HitList,
    content: &PropertiesContent,
    point: RegionPoint,
) -> Option<(&'hits ListRowOperator, &'static str)> {
    let row = row_of(hits.target_at(point)?)?;

    match row.list.as_str() {
        SHAPE_KEYS => Some((row, SHAPE_KEY_MENU)),
        BONE_COLLECTIONS => Some((row, BONE_COLLECTION_MENU)),
        LAYER_TREE_LIST => {
            let node = content.stroke_layers.as_ref()?.tree.get(row.index)?;

            matches!(node.kind, StrokeTreeNodeKind::Group(_)).then_some((row, GROUP_MENU))
        }
        _ => None,
    }
}

impl ListRowDrag {
    pub fn landing(&self) -> Option<RowLanding> {
        self.held.as_ref()?.landing
    }

    pub fn is_moving(&self) -> bool {
        self.held.as_ref().is_some_and(|held| held.moves)
    }

    pub fn respond(&mut self, event: &RegionEvent, hits: &HitList, content: &PropertiesContent) -> Option<RowDragStep> {
        match event {
            RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, clicks, .. } => {
                self.held = hits
                    .target_at(*point)
                    .and_then(row_of)
                    .filter(|row| *clicks < 2 && can_be_dragged(row))
                    .map(|row| HeldRow { row: row.clone(), pressed_at: *point, moves: false, landing: None });

                None
            }
            RegionEvent::PointerMoved { point, .. } => self.move_held(*point, hits, content),
            RegionEvent::PointerReleased { .. } => {
                let held = self.held.take().filter(|held| held.moves)?;
                let dropped = held.landing.map(|landing| ListRowDrop {
                    list: held.row.list,
                    from: held.row.index,
                    onto: landing.row,
                    place: landing.place,
                });

                Some(RowDragStep::Dropped(dropped))
            }
            RegionEvent::PointerPressed { .. } => self.cancelled(),
            RegionEvent::KeyPressed { key, .. } if key == CANCEL_KEY => self.cancelled(),
            _ => None,
        }
    }

    fn cancelled(&mut self) -> Option<RowDragStep> {
        self.held.take().filter(|held| held.moves).map(|_| RowDragStep::Cancelled)
    }

    fn move_held(&mut self, point: RegionPoint, hits: &HitList, content: &PropertiesContent) -> Option<RowDragStep> {
        let held = self.held.as_mut()?;
        let starts = !held.moves;

        if starts && !self.thresholds.drags_on_either_axis(held.pressed_at, point) {
            return None;
        }

        held.moves = true;
        held.landing = landing_at(hits, content, &held.row, point);

        Some(if starts { RowDragStep::Started(held.row.clone()) } else { RowDragStep::Moved })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hit_path::hit_list::WidgetId;
    use crate::hit_path::region_event::KeyModifiers;
    use melyth_action_values::grease_pencil::grease_pencil_choices::GroupColorTag;
    use melyth_engine_session::part_lists::{BoneCollectionRow, StrokeLayerLists, StrokeTreeParent};
    use melyth_interface_draw::point_rect::PointRect;

    fn node(name: &str, depth: usize, is_group: bool) -> StrokeTreeRow {
        StrokeTreeRow {
            name: name.to_owned(),
            depth,
            kind: if is_group { StrokeTreeNodeKind::Group(GroupColorTag::None) } else { StrokeTreeNodeKind::Layer },
            is_expanded: true,
            is_editable: true,
            parent: StrokeTreeParent::default(),
        }
    }

    fn content() -> PropertiesContent {
        PropertiesContent {
            stroke_layers: Some(StrokeLayerLists {
                tree: vec![
                    node("Ink", 0, true),
                    node("Lines", 1, false),
                    node("Fills", 0, false),
                    node("Empty", 0, true),
                ],
                ..StrokeLayerLists::default()
            }),
            ..PropertiesContent::default()
        }
    }

    fn hits() -> HitList {
        let targets: Vec<HitTarget> = (0..4_u8)
            .map(|index| HitTarget {
                rect: PointRect::new(0.0, f32::from(index) * 20.0, 100.0, 20.0),
                widget: WidgetId(u32::from(index)),
                control_id: format!("row{index}"),
                action: HitAction::RunOperator {
                    operation: PressedOperation::ListRow(ListRowOperator {
                        list: LAYER_TREE_LIST.to_owned(),
                        index: usize::from(index),
                    }),
                },
                enabled: true,
                ..HitTarget::default()
            })
            .collect();

        HitList { targets: targets.into() }
    }

    fn dragged(from_y: f32, to_y: f32) -> Option<ListRowDrop> {
        let (hits, content, modifiers) = (hits(), content(), KeyModifiers::default());
        let at = |y: f32| RegionPoint { x: 10.0, y };
        let button = LogicalPointerButton::Primary;
        let mut drag = ListRowDrag::default();
        let pressed = RegionEvent::PointerPressed { point: at(from_y), button, modifiers, clicks: 1 };

        assert_eq!(drag.respond(&pressed, &hits, &content), None);
        assert!(matches!(
            drag.respond(&RegionEvent::PointerMoved { point: at(to_y), modifiers }, &hits, &content),
            Some(RowDragStep::Started(_))
        ));

        match drag.respond(&RegionEvent::PointerReleased { point: at(to_y), button, modifiers }, &hits, &content) {
            Some(RowDragStep::Dropped(dropped)) => dropped,
            other => panic!("a moved row is dropped: {other:?}"),
        }
    }

    #[test]
    fn a_layer_lands_above_below_or_inside() {
        let place = |to_y: f32| dragged(50.0, to_y).map(|dropped| (dropped.onto, dropped.place));

        assert_eq!(place(2.0), Some((0, LayerDropPlace::Above)));
        assert_eq!(place(10.0), Some((0, LayerDropPlace::Into)));
        assert_eq!(place(18.0), Some((0, LayerDropPlace::Into)));
        assert_eq!(place(22.0), Some((1, LayerDropPlace::Above)));
        assert_eq!(place(78.0), Some((3, LayerDropPlace::Below)));
        assert_eq!(place(200.0), None);
    }

    #[test]
    fn a_group_does_not_land_on_itself_or_its_own_layers() {
        assert_eq!(dragged(5.0, 18.0), None);
        assert_eq!(dragged(5.0, 30.0), None);
        assert_eq!(dragged(5.0, 55.0).map(|dropped| dropped.onto), Some(2));
    }

    #[test]
    fn a_bone_collection_lands_inside_any_other_but_not_its_own_child() {
        let row = |depth: usize| BoneCollectionRow {
            name: depth.to_string(),
            depth,
            has_children: false,
            is_expanded: true,
            is_visible: true,
            are_ancestors_visible: true,
            is_solo: false,
            is_editable: true,
            holds_active_bone: false,
            holds_selected_bones: false,
        };
        let tree = BoneCollectionTree { rows: vec![row(0), row(1), row(0)], ..BoneCollectionTree::default() };

        assert_eq!(collection_place(&tree, 0, 1, 0.5), None);
        assert_eq!(collection_place(&tree, 2, 1, 0.5), Some(LayerDropPlace::Into));
        assert_eq!(collection_place(&tree, 1, 2, 0.9), Some(LayerDropPlace::Below));
        assert_eq!(collection_place(&tree, 2, 0, 0.9), Some(LayerDropPlace::Into));
    }

    #[test]
    fn the_basis_stays_first() {
        let held = |index| ListRowOperator { list: SHAPE_KEYS.to_owned(), index };

        assert!(!can_be_dragged(&held(0)));
        assert_eq!(place_of(&PropertiesContent::default(), &held(2), 0, 0.2), None);
        assert_eq!(place_of(&PropertiesContent::default(), &held(2), 0, 0.8), Some(LayerDropPlace::Below));
    }

    #[test]
    fn only_a_group_has_the_group_menu() {
        let (hits, content) = (hits(), content());
        let menu = |y: f32| row_menu_at(&hits, &content, RegionPoint { x: 10.0, y }).map(|(_, menu)| menu);

        assert_eq!(menu(5.0), Some(GROUP_MENU));
        assert_eq!(menu(30.0), None);
    }
}
