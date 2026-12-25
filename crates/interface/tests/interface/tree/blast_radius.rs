#![cfg(test)]

use std::hint::black_box;
use std::time::Instant;

use melyth_action_values::data_keys::DataKey;
use melyth_foundation::heap_tally::counted_allocator::CountedAllocator;
use melyth_interface::tree::interface_node::InterfaceNodeKind;
use melyth_interface::tree::interface_tree::InterfaceTree;
use melyth_interface::tree::node_id::{InterfaceNodeId, TreePartId};
use melyth_interface::tree::node_rect::TreeNodeRect;
use melyth_interface::tree::paint_instance::PaintInstance;
use melyth_interface::tree::widget_content::WidgetContent;

const AREAS: usize = 6;
const REGIONS_PER_AREA: usize = 4;
const WIDGETS_PER_PANEL: usize = 12;
const READERS_PER_KEY: usize = 3;
const BATCHES: usize = 7;

const VALUE_CHANGE_BUDGET_MICROSECONDS: f64 = 1.0;
const SIZE_CHANGE_BUDGET_MICROSECONDS: f64 = 30.0;
const BYTES_PER_WIDGET_BUDGET: usize = 800;
const INDEX_BYTES_PER_WIDGET_BUDGET: usize = 40;

#[derive(Clone, Copy)]
struct LabelContent {
    glyph_count: u16,
    line_count: u16,
    shade: u8,
}

impl WidgetContent for LabelContent {
    type Item = PaintInstance;
    type PaintContext<'frame> = ();

    fn measure_height(&self, _width: f32, _context: &mut ()) -> f32 {
        20.0 * f32::from(self.line_count)
    }

    fn paint_items(&self, rect: TreeNodeRect, _context: &mut (), items: &mut Vec<PaintInstance>) {
        for position in 0..2 + usize::from(self.glyph_count) {
            items.push(PaintInstance {
                rect: [rect.x + position as f32 * 7.0, rect.y + 4.0, 7.0, 12.0],
                colour: [self.shade, 230, 230, 255],
                atlas_region: [position as u16, 0, 7, 12],
                ..PaintInstance::default()
            });
        }
    }
}

struct BuiltWindow {
    tree: InterfaceTree<LabelContent>,
    panels: Vec<InterfaceNodeId>,
    first_widget_of_panel: Vec<(InterfaceNodeId, DataKey)>,
    key_count: u32,
}

fn build_window(widgets: usize) -> BuiltWindow {
    let part = TreePartId::TEST;
    let key_count = (widgets / READERS_PER_KEY).max(1) as u32;
    let panels_total = widgets.div_ceil(WIDGETS_PER_PANEL);
    let panels_per_region = panels_total.div_ceil(AREAS * REGIONS_PER_AREA);
    let mut tree = InterfaceTree::with_capacity(widgets * 11 / 10);
    let mut panels = Vec::new();
    let mut first_widget_of_panel = Vec::new();
    let mut regions = Vec::new();
    let mut made = 0usize;

    let window = tree.add_window(part);
    let workspace = tree.add_container(window, InterfaceNodeKind::Workspace, part).expect("workspace");

    for _ in 0..AREAS {
        let area = tree.add_container(workspace, InterfaceNodeKind::Area, part).expect("area");
        for _ in 0..REGIONS_PER_AREA {
            let region = tree.add_container(area, InterfaceNodeKind::Region, part).expect("region");

            regions.push(region);

            for _ in 0..panels_per_region {
                if made >= widgets {
                    break;
                }

                let panel = tree.add_container(region, InterfaceNodeKind::Panel, part).expect("panel");

                panels.push(panel);

                for position in 0..WIDGETS_PER_PANEL.min(widgets - made) {
                    let content = LabelContent { glyph_count: 8 + (made % 16) as u16, line_count: 1, shade: 0 };
                    let key = DataKey { owner_id: 1, field: (made as u32) % key_count };
                    let widget = tree.add_widget(panel, part, content, &[key]).expect("widget");

                    if position == 0 {
                        first_widget_of_panel.push((widget, key));
                    }

                    made += 1;
                }
            }
        }
    }

    for region in regions {
        tree.set_region_rect(region, TreeNodeRect { x: 0.0, y: 0.0, width: 400.0, height: 100_000.0 }, &mut ())
            .expect("rect");
    }

    tree.clear_frame_changes();

    BuiltWindow { tree, panels, first_widget_of_panel, key_count }
}

fn best_microseconds_per_step(steps: usize, mut step: impl FnMut(usize)) -> f64 {
    let mut best = f64::MAX;

    for batch in 0..BATCHES {
        let start = Instant::now();

        for position in 0..steps {
            step(batch * steps + position);
        }

        best = best.min(start.elapsed().as_secs_f64() * 1e6 / steps as f64);
    }

    best
}

struct Measured {
    widgets: usize,
    value_change_per_reader_microseconds: f64,
    value_change_heap_growth_bytes: usize,
    size_change_microseconds: f64,
    size_change_widgets_repainted: u32,
    region_rebuild_microseconds: f64,
    bytes_per_widget: usize,
    index_bytes_per_widget: usize,
}

fn measure_window(widgets: usize) -> Measured {
    let mut built = build_window(widgets);
    let bytes_per_widget = built.tree.tree_and_instance_bytes() / widgets;
    let index_bytes_per_widget = built.tree.key_index_bytes() / widgets;

    let key_count = built.key_count;

    for field in 0..key_count {
        built.tree.apply_change_set(&[DataKey { owner_id: 1, field }], |_, _, content| content.shade = 1, &mut ());
        built.tree.clear_frame_changes();
    }

    let heap_before = CountedAllocator::in_use();
    let value_change_per_change = best_microseconds_per_step(2_000, |step| {
        let key = DataKey { owner_id: 1, field: (step as u32 * 7) % key_count };
        let radius =
            built.tree.apply_change_set(&[key], |_, _, content| content.shade = content.shade.wrapping_add(1), &mut ());

        black_box(radius);
        built.tree.clear_frame_changes();
    });
    let value_change_heap_growth_bytes = CountedAllocator::in_use().saturating_sub(heap_before);

    let middle = built.panels.len() / 2;
    let panel = built.panels[middle];
    let (first_widget, first_widget_key) = built.first_widget_of_panel[middle];
    let mut size_change_widgets_repainted = 0;
    let size_change_microseconds = best_microseconds_per_step(50, |step| {
        let radius = built.tree.apply_change_set(
            &[first_widget_key],
            |_, id, content| {
                if id == first_widget {
                    content.line_count = 1 + (step % 2) as u16;
                }
            },
            &mut (),
        );

        size_change_widgets_repainted = radius.widgets_repainted;
        built.tree.clear_frame_changes();
    });

    let region = InterfaceNodeId { index: built.tree.node(panel).expect("panel").parent, generation: 0 };
    let region_rebuild_microseconds = best_microseconds_per_step(20, |_| {
        black_box(built.tree.rebuild_region_whole(region, &mut ()).expect("rebuild"));
        built.tree.clear_frame_changes();
    });

    Measured {
        widgets,
        value_change_per_reader_microseconds: value_change_per_change / READERS_PER_KEY as f64,
        value_change_heap_growth_bytes,
        size_change_microseconds,
        size_change_widgets_repainted,
        region_rebuild_microseconds,
        bytes_per_widget,
        index_bytes_per_widget,
    }
}

fn record_measurements(measured: &[Measured]) {
    let Ok(directory) = std::env::var("MELYTH_RECORD_MEASUREMENTS") else { return };

    let mut figures = Vec::new();

    for window in measured {
        let widgets = window.widgets;

        figures.push(format!(
            "{{\"measure\": \"value change, {widgets} widgets, per reading widget\", \"figure\": \"{:.3} µs, heap growth after each region's first frame {} B\", \"verdict\": \"budget {VALUE_CHANGE_BUDGET_MICROSECONDS} µs\"}}",
            window.value_change_per_reader_microseconds, window.value_change_heap_growth_bytes
        ));
        figures.push(format!(
            "{{\"measure\": \"size change in one panel, {widgets} widgets\", \"figure\": \"{:.2} µs, {} widgets repainted\", \"verdict\": \"budget {SIZE_CHANGE_BUDGET_MICROSECONDS} µs\"}}",
            window.size_change_microseconds, window.size_change_widgets_repainted
        ));
        figures.push(format!(
            "{{\"measure\": \"whole region rebuilt (the reference's model), {widgets} widgets\", \"figure\": \"{:.2} µs\", \"verdict\": \"for comparison\"}}",
            window.region_rebuild_microseconds
        ));
        figures.push(format!(
            "{{\"measure\": \"tree and instances, {widgets} widgets\", \"figure\": \"{} bytes per widget\", \"verdict\": \"budget {BYTES_PER_WIDGET_BUDGET}\"}}",
            window.bytes_per_widget
        ));
        figures.push(format!(
            "{{\"measure\": \"data key index, {widgets} widgets\", \"figure\": \"{} bytes per widget\", \"verdict\": \"budget {INDEX_BYTES_PER_WIDGET_BUDGET}\"}}",
            window.index_bytes_per_widget
        ));
    }

    let recorded = format!(
        "{{\"test\": \"packages/interface-tree/tests/blast_radius.rs\", \"figures\": [\n  {}\n]}}\n",
        figures.join(",\n  ")
    );

    std::fs::write(std::path::Path::new(&directory).join("part-0.1.json"), recorded).expect("measurements written");
}

#[test]
fn every_change_redoes_only_its_blast_radius_within_budget() {
    let measured: Vec<Measured> = [2_000, 20_000].into_iter().map(measure_window).collect();

    record_measurements(&measured);

    for window in &measured {
        assert!(
            window.value_change_per_reader_microseconds < VALUE_CHANGE_BUDGET_MICROSECONDS,
            "value change at {} widgets: {:.3} µs per reader",
            window.widgets,
            window.value_change_per_reader_microseconds
        );
        assert_eq!(
            window.value_change_heap_growth_bytes, 0,
            "a value change grew the heap at {} widgets",
            window.widgets
        );
        assert!(
            window.size_change_microseconds < SIZE_CHANGE_BUDGET_MICROSECONDS,
            "size change at {} widgets: {:.2} µs",
            window.widgets,
            window.size_change_microseconds
        );
        assert!(window.size_change_microseconds < window.region_rebuild_microseconds);
        assert!(window.bytes_per_widget < BYTES_PER_WIDGET_BUDGET, "{} bytes per widget", window.bytes_per_widget);
        assert!(
            window.index_bytes_per_widget < INDEX_BYTES_PER_WIDGET_BUDGET,
            "{} index bytes per widget",
            window.index_bytes_per_widget
        );
    }
}
