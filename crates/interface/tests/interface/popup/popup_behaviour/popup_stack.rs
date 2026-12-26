use melyth_interface::popup::form_rows::FormRow;
use melyth_interface::popup::form_rows::FormSpec;
use melyth_interface::popup::popup_error::PopupError;
use melyth_interface::popup::popup_geometry::{POPUP_REGION_MARGIN_POINTS, PopupPlacement, SpecRect};
use melyth_interface::popup::popup_painter::shadow_room_points;
use melyth_interface::popup::popup_spec::{PopupContent, PopupSpec};
use melyth_interface::popup::popup_stack::PopupStack;
use melyth_interface::popup::text_bubble_region::TextBubbleSpec;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_json_edge::embedded_data::decoded_document;

use crate::support::{TestOutcome, at, load_system_atlas, open_in, screen, spec_of};

fn note(text: &str) -> PopupContent {
    PopupContent::Form(FormSpec {
        title: None,
        rows: vec![FormRow::Text { text: text.to_owned(), secondary: false }],
        width_points: Some(200.0),
    })
}

#[test]
fn the_frame_covers_every_popup_with_shadow_room_and_the_draw_list_starts_at_it() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_in(&mut stack, &mut atlas, spec_of(note("First"), at(300.0, 300.0), PopupPlacement::CentredOnAnchor))?;

    let report = PopupContent::Report(TextBubbleSpec { lines: vec!["Report".to_owned()], ..TextBubbleSpec::default() });
    let (_, opened) =
        open_in(&mut stack, &mut atlas, spec_of(report, at(700.0, 500.0), PopupPlacement::HangingFromAnchor))?;

    let frame = opened.frame.ok_or("no frame")?;
    let form = stack.popups().first().ok_or("no form")?.rect;
    let composed = stack.composed(&mut atlas).ok_or("nothing composed")?;
    let first_box = composed.items.iter().find_map(|drawn| match drawn {
        DrawItem::RoundBox(shape) => Some(shape.rect),
        _ => None,
    });

    assert_eq!(stack.popups().len(), 2, "a report opens beside a modal popup");
    assert!(frame.x <= form.x - POPUP_REGION_MARGIN_POINTS + 1.0 && frame.max_y() >= 520.0);
    assert!(
        first_box.is_some_and(|rect| rect.x >= 0.0 && rect.x < POPUP_REGION_MARGIN_POINTS + 1.0),
        "the region leaves UI_POPUP_MARGIN = 12 at the sides (interface_intern.hh:1504,          interface_region_popup.cc:863)"
    );

    Ok(())
}

#[test]
fn a_new_modal_popup_replaces_the_open_ones_and_closing_empties_the_frame() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let (first, _) =
        open_in(&mut stack, &mut atlas, spec_of(note("First"), at(300.0, 300.0), PopupPlacement::CentredOnAnchor))?;
    let (second, replaced) =
        open_in(&mut stack, &mut atlas, spec_of(note("Second"), at(300.0, 300.0), PopupPlacement::CentredOnAnchor))?;

    let closed = stack.close(second);

    assert_eq!(replaced.closed, vec![first]);
    assert_eq!(closed.closed, vec![second]);
    assert!(closed.frame.is_none() && stack.composed(&mut atlas).is_none());

    Ok(())
}

#[test]
fn bad_descriptions_are_refused_where_they_enter() {
    let empty = PopupSpec {
        anchor: at(1.0, 1.0),
        confine: screen(),
        placement: PopupPlacement::CentredOnAnchor,
        opened_seconds: 0.0,
        closes_on_leave: false,
        anchor_shows_text: true,
        content: note("x"),
    };
    let no_area = PopupSpec { confine: SpecRect { x: 0.0, y: 0.0, width: 0.0, height: 10.0 }, ..empty.clone() };
    let nothing = PopupSpec { content: PopupContent::Report(TextBubbleSpec::default()), ..empty.clone() };

    assert!(matches!(no_area.validated(), Err(PopupError::InvalidArea)));
    assert!(matches!(nothing.validated(), Err(PopupError::NothingToShow)));
    assert!(empty.validated().is_ok());
}

#[test]
fn a_description_reads_from_json() -> TestOutcome {
    let text = r#"{
        "anchor": {"x": 10, "y": 10, "width": 0, "height": 0},
        "confine": {"x": 0, "y": 0, "width": 800, "height": 600},
        "placement": "first_row_on_anchor",
        "opened_seconds": 1.5,
        "content": {"kind": "menu_list", "rows": [{"key": "tool.move", "label": "Move", "chord": {"key": "g"}}]}
    }"#;

    let spec: PopupSpec = decoded_document(text)?;
    let spec = spec.validated()?;

    assert_eq!(spec.placement, PopupPlacement::FirstRowOnAnchor);
    assert!(matches!(spec.content, PopupContent::MenuList(ref list) if list.rows.len() == 1));

    Ok(())
}

#[test]
fn the_request_area_names_a_bad_spec_and_answers_carry_the_popup_and_its_frame() -> TestOutcome {
    use melyth_interface::popup::popup_requests::{PopupAnswer, PopupReply, PopupRequest, answer_popup_request};

    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let empty = PopupSpec {
        anchor: at(1.0, 1.0),
        confine: screen(),
        placement: PopupPlacement::CentredOnAnchor,
        opened_seconds: 0.0,
        closes_on_leave: false,
        anchor_shows_text: true,
        content: PopupContent::Report(TextBubbleSpec::default()),
    };
    let (popup, opened) =
        open_in(&mut stack, &mut atlas, spec_of(note("Shown"), at(300.0, 300.0), PopupPlacement::CentredOnAnchor))?;

    let problem = answer_popup_request(PopupRequest::SpecProblem { spec: empty });
    let answer = PopupAnswer { popup: Some(popup.0), ..PopupAnswer::of(&opened) };

    assert_eq!(problem, PopupReply::SpecProblem(Some("nothing_to_show".to_owned())));
    assert_eq!(answer.popup, Some(popup.0));
    assert!(answer.frame.is_some_and(|frame| frame.width > 200.0));

    Ok(())
}

#[test]
fn the_shadow_fades_outwards_and_stays_inside_the_shadow_room() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    let (_, opened) =
        open_in(&mut stack, &mut atlas, spec_of(note("First"), at(300.0, 300.0), PopupPlacement::CentredOnAnchor))?;

    let frame = opened.frame.ok_or("no frame")?;
    let form = stack.popups().first().ok_or("no form")?.rect;
    let composed = stack.composed(&mut atlas).ok_or("nothing composed")?;
    let shadow: Vec<(f32, f32)> = composed
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::RoundBox(shape) => Some((shape.rect.x, shape.fill_top.alpha, shape.outline.alpha)),
            _ => None,
        })
        .take_while(|(_, _, outline)| *outline == 0.0)
        .map(|(x, alpha, _)| (x, alpha))
        .collect();

    assert_eq!(shadow.len(), 6, "the shadow is drawn as six rings");
    assert!(shadow.windows(2).all(|pair| pair[0].0 < pair[1].0), "each ring sits inside the one before it");
    assert!(shadow.windows(2).all(|pair| pair[0].1 < pair[1].1), "and is fainter than it");
    assert!(shadow[0].0 >= form.x - frame.x - shadow_room_points(), "no ring reaches past the room the frame leaves");
    assert!(shadow[5].1 < 0.1, "the strongest ring is a shadow, not a border");

    Ok(())
}
