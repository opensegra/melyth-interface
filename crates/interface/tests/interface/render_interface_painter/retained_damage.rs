use std::ops::Range;

use melyth_interface::render_interface_painter::paint_batch::PaintSegment;
use melyth_interface::render_interface_painter::paint_instance::PaintInstance;
use melyth_interface::render_interface_painter::pixel_clip::{PixelClip, PixelScissor};
use melyth_interface::render_interface_painter::retained_widgets::{BACKGROUND_SLOT, RetainedWidgets};

const SIZE_PIXELS: (u32, u32) = (1280, 800);
const CELL_PIXELS: f32 = 80.0;
const COLUMNS: u64 = 16;
const WIDGETS: u64 = 160;
const INSTANCES_PER_WIDGET: u32 = 3;

fn cell_of(widget: u64) -> PixelClip {
    let x = (widget % COLUMNS) as f32 * CELL_PIXELS;
    let y = (widget / COLUMNS) as f32 * CELL_PIXELS;

    PixelClip { min_x: x, min_y: y, max_x: x + CELL_PIXELS, max_y: y + CELL_PIXELS }
}

fn instances_of(shade: f32) -> Vec<PaintInstance> {
    let instance = PaintInstance { fill_top: [shade, shade, shade, 1.0], ..PaintInstance::default() };

    vec![instance; INSTANCES_PER_WIDGET as usize]
}

fn segments_of(widget: u64) -> Vec<PaintSegment> {
    vec![PaintSegment { scissor: cell_of(widget).scissor(), instances: 0..INSTANCES_PER_WIDGET, picture: None }]
}

fn shown_and_drained() -> RetainedWidgets {
    let mut widgets = RetainedWidgets::new(SIZE_PIXELS);

    for widget in 0..WIDGETS {
        widgets.set_widget(widget, &instances_of(0.4), &segments_of(widget), cell_of(widget));
    }

    let Some(first) = widgets.take_damage() else { panic!("the first frame paints the whole surface") };

    widgets.set_background(PaintInstance::default());
    widgets.take_uploads();
    widgets.segments_in(&first);

    widgets
}

fn uploaded_instances(uploads: &[Range<u32>]) -> u32 {
    uploads.iter().map(|range| range.end - range.start).sum()
}

#[test]
fn the_first_frame_damages_the_whole_surface_and_uploads_every_instance() {
    let mut widgets = RetainedWidgets::new(SIZE_PIXELS);

    for widget in 0..WIDGETS {
        widgets.set_widget(widget, &instances_of(0.4), &segments_of(widget), cell_of(widget));
    }

    let damage = widgets.take_damage().expect("a first frame");
    let uploads = widgets.take_uploads();

    assert_eq!(damage.scissor, PixelScissor { x: 0, y: 0, width: SIZE_PIXELS.0, height: SIZE_PIXELS.1 });
    assert_eq!(uploads, vec![0..(1 + WIDGETS as u32 * INSTANCES_PER_WIDGET)]);
}

#[test]
fn a_frame_with_no_change_has_no_damage_and_uploads_nothing() {
    let mut widgets = shown_and_drained();

    assert_eq!(widgets.take_damage(), None);
    assert!(widgets.take_uploads().is_empty());
}

#[test]
fn a_changed_widget_damages_only_its_rectangle_and_uploads_only_its_range() {
    let mut widgets = shown_and_drained();
    let changed = 37;
    let kept_range = widgets.widget_instances(changed).expect("the widget is retained");

    widgets.set_widget(changed, &instances_of(0.9), &segments_of(changed), cell_of(changed));

    let damage = widgets.take_damage().expect("the change damages the surface");

    widgets.set_background(PaintInstance::default());

    let uploads = widgets.take_uploads();

    assert_eq!(widgets.widget_instances(changed), Some(kept_range.clone()));

    let (widgets_drawn, segments) = widgets.segments_in(&damage);

    assert_eq!(damage.clip, cell_of(changed));
    assert!(uploads.contains(&kept_range));
    assert!(uploads.contains(&(BACKGROUND_SLOT..BACKGROUND_SLOT + 1)));
    assert_eq!(uploaded_instances(&uploads), INSTANCES_PER_WIDGET + 1);
    assert_eq!(widgets_drawn, 1);
    assert!(segments.iter().all(|segment| segment.instances == kept_range));
}

#[test]
fn a_removed_widget_damages_its_rectangle_and_draws_only_its_neighbours_there() {
    let mut widgets = shown_and_drained();
    let removed = 50;

    widgets.remove_widget(removed);

    let damage = widgets.take_damage().expect("a removal damages the surface");
    let (widgets_drawn, _) = widgets.segments_in(&damage);

    assert_eq!(damage.clip, cell_of(removed));
    assert_eq!(widgets.widget_count(), WIDGETS as usize - 1);
    assert!(widgets_drawn <= 4);
    assert!(widgets.take_uploads().is_empty());
}

#[test]
fn a_new_widget_of_a_removed_widgets_size_reuses_its_range() {
    let mut widgets = shown_and_drained();
    let freed = widgets.widget_instances(12).expect("the widget is retained");
    let instances_before = widgets.instance_count();

    widgets.remove_widget(12);
    widgets.set_widget(WIDGETS, &instances_of(0.6), &segments_of(12), cell_of(12));

    assert_eq!(widgets.widget_instances(WIDGETS), Some(freed));
    assert_eq!(widgets.instance_count(), instances_before);
}

#[test]
fn showing_the_surface_again_damages_it_whole_without_rebuilding_a_widget() {
    let mut widgets = shown_and_drained();

    widgets.damage_whole();

    let damage = widgets.take_damage().expect("the whole surface is damaged");
    let uploads = widgets.take_uploads();

    assert_eq!(damage.scissor, PixelScissor { x: 0, y: 0, width: SIZE_PIXELS.0, height: SIZE_PIXELS.1 });
    assert!(uploads.is_empty());
    assert_eq!(widgets.widget_count(), WIDGETS as usize);
}

#[test]
fn a_resize_keeps_every_widget_and_damages_the_new_surface_whole() {
    let mut widgets = shown_and_drained();
    let grown = (1600, 1000);

    widgets.resized(grown);

    let damage = widgets.take_damage().expect("a resized surface is damaged whole");
    let (widgets_drawn, _) = widgets.segments_in(&damage);

    assert_eq!(damage.scissor, PixelScissor { x: 0, y: 0, width: grown.0, height: grown.1 });
    assert_eq!(widgets_drawn, WIDGETS as u32);
    assert!(widgets.take_uploads().is_empty());
}

#[test]
fn a_change_outside_the_surface_keeps_its_upload_for_a_later_frame() {
    let mut widgets = shown_and_drained();
    let outside = PixelClip { min_x: 1400.0, min_y: 900.0, max_x: 1480.0, max_y: 980.0 };

    widgets.set_widget(WIDGETS, &instances_of(0.7), &segments_of(0), outside);

    assert_eq!(widgets.take_damage(), None);

    let kept = widgets.widget_instances(WIDGETS).expect("the widget is retained");

    assert!(widgets.take_uploads().contains(&kept));
}
