use melyth_interface_draw::draw_list::{DrawItem, PictureId};
use melyth_interface_draw::point_rect::PointRect;
use melyth_interface::hit_path::menu_choice::MenuChoice;
use melyth_interface::hit_path::region_event::RegionEvent;
use melyth_interface::popup::hosted_key::HostedKey;
use melyth_interface::popup::hosted_region_spec::HostedRegionSpec;
use melyth_interface::popup::icon_grid_region::IconGridRegion;
use melyth_interface::popup::icon_grid_spec::{
    CELLS_PER_ROW, IconGridCell, IconGridSpec, PADDING_SHARE, PREVIEW_ICON_SCALE,
};
use melyth_interface::popup::popup_geometry::PopupPlacement;
use melyth_interface::popup::popup_region::PopupRegion;
use melyth_interface::popup::popup_reply::PickedValue;
use melyth_interface::popup::popup_spec::PopupContent;
use melyth_interface::popup::popup_stack::PopupStack;
use melyth_interface::viewport_chrome::viewport_popup_kind::ViewportPopup;

use crate::support::{TestOutcome, at, load_system_atlas, moved, open_in, pressed, spec_of, target_centre};

const UNIT_POINTS: f32 = 20.0;

fn cell(index: usize) -> IconGridCell {
    IconGridCell {
        identifier: format!("light_{index}.sl"),
        label: format!("Light {index}"),
        picture: 1_000 + index as u64,
        arrives: None,
    }
}

fn lights(count: usize) -> IconGridSpec {
    IconGridSpec {
        cells: (0..count).map(cell).collect(),
        chosen: Some("light_2.sl".to_owned()),
        icon_scale: PREVIEW_ICON_SCALE,
        shows_labels: false,
    }
}

fn grid_of(stack: &PopupStack) -> Option<&IconGridRegion> {
    stack.popups().iter().find_map(|popup| match &popup.region {
        PopupRegion::IconGrid(grid) => Some(grid),
        _ => None,
    })
}

#[test]
fn a_cell_is_a_square_of_the_popup_scale_and_rows_hold_eight() -> TestOutcome {
    let region = IconGridRegion::new(lights(10));
    let cell_side = UNIT_POINTS * PREVIEW_ICON_SCALE;
    let padding = PADDING_SHARE * UNIT_POINTS;

    assert_eq!(cell_side, 60.0);
    assert_eq!(padding, 6.0);
    assert_eq!(
        region.size_points(),
        (CELLS_PER_ROW as f32 * cell_side + 2.0 * padding, 2.0 * cell_side + 2.0 * padding)
    );

    let first = region.cell_rect(0);
    let eighth = region.cell_rect(7);
    let ninth = region.cell_rect(8);

    assert_eq!((first.x, first.y, first.width, first.height), (padding, padding, cell_side, cell_side));
    assert_eq!((eighth.x, eighth.y), (padding + 7.0 * cell_side, padding));
    assert_eq!((ninth.x, ninth.y), (padding, padding + cell_side));

    Ok(())
}

#[test]
fn a_short_row_shrinks_the_popup_to_its_cells() -> TestOutcome {
    let region = IconGridRegion::new(lights(6));
    let cell_side = UNIT_POINTS * PREVIEW_ICON_SCALE;

    assert_eq!(region.size_points(), (6.0 * cell_side + 12.0, cell_side + 12.0));

    Ok(())
}

#[test]
fn every_cell_draws_its_own_preview_picture() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = IconGridRegion::new(lights(10));
    let drawn: Vec<PictureId> = region
        .laid_out(&mut atlas)
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Picture(mark) => Some(mark.picture),
            _ => None,
        })
        .collect();

    assert_eq!(drawn, (0..10).map(|index| PictureId(1_000 + index)).collect::<Vec<_>>());

    Ok(())
}

#[test]
fn the_chosen_cell_is_highlighted_and_the_others_are_not() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = IconGridRegion::new(lights(10));
    let chosen_rect = region.cell_rect(2);
    let highlights = region
        .laid_out(&mut atlas)
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::RoundBox(box_item) => Some(box_item.rect),
            _ => None,
        })
        .filter(|rect| *rect == chosen_rect)
        .count();

    assert_eq!(highlights, 1);

    Ok(())
}

#[test]
fn pressing_a_cell_picks_that_option_and_closes_the_grid() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::IconGrid(lights(10)), at(300.0, 200.0), PopupPlacement::BelowAnchor),
    )?;

    assert_eq!(grid_of(&stack).map(|grid| grid.spec().cells.len()), Some(10));

    let centre = target_centre(&mut stack, &mut atlas, "light_5.sl")?;
    let answered = stack.respond(&pressed(centre.x, centre.y), 0.0, &mut atlas);

    assert_eq!(
        answered.choices.iter().map(|choice| (choice.control_id.clone(), choice.picked.clone())).collect::<Vec<_>>(),
        vec![("light_5.sl".to_owned(), PickedValue::Pressed)]
    );
    assert!(grid_of(&stack).is_none());

    Ok(())
}

#[test]
fn a_grid_opened_under_a_popover_sets_that_popover_property() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let hosted = HostedRegionSpec {
        host: Some(HostedKey::Viewport { view: None, popup: ViewportPopup::Shading }),
        width_points: 240.0,
        height_points: 320.0,
    };
    let (owner, _) = open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::Hosted(hosted), at(400.0, 120.0), PopupPlacement::BelowAnchor),
    )?;
    let path = "view.shading.studio_light";

    stack.open_icon_grid(
        owner,
        path,
        PointRect::new(10.0, 40.0, 120.0, 72.0),
        lights(10).cells,
        Some("light_2.sl".to_owned()),
        &mut atlas,
    );

    let centre = target_centre(&mut stack, &mut atlas, "light_5.sl")?;
    let answered = stack.respond(&pressed(centre.x, centre.y), 0.0, &mut atlas);

    assert_eq!(
        answered.choices.iter().map(|choice| (choice.control_id.clone(), choice.picked.clone())).collect::<Vec<_>>(),
        vec![(path.to_owned(), PickedValue::Choice("light_5.sl".to_owned()))]
    );
    assert_eq!(
        stack.take_hosted_events().into_iter().flat_map(|(_, _, events)| events).collect::<Vec<_>>(),
        vec![RegionEvent::MenuChosen {
            control_id: path.to_owned(),
            choice: MenuChoice::Value("light_5.sl".to_owned())
        }]
    );

    Ok(())
}

#[test]
fn hovering_a_cell_tells_its_name() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::IconGrid(lights(10)), at(300.0, 200.0), PopupPlacement::BelowAnchor),
    )?;

    let centre = target_centre(&mut stack, &mut atlas, "light_3.sl")?;
    let answered = stack.respond(&moved(centre.x, centre.y), 0.0, &mut atlas);

    assert_eq!(answered.tooltip.as_deref(), Some("Light 3"));

    Ok(())
}
