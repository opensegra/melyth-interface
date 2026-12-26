use crate::viewport_chrome::tool_slots::ToolGroup;

type ToolBrushes = (&'static str, &'static str, &'static [&'static str]);

const SPECIAL_TOOL_BRUSHES: &[ToolBrushes] = &[
    ("brush_sculpt", "Mask", &["Mask"]),
    ("brush_sculpt", "Draw Face Sets", &["Face Set Paint"]),
    (
        "brush_sculpt",
        "Paint",
        &[
            "Airbrush",
            "Blend Hard",
            "Blend Soft",
            "Blend Square",
            "Paint Blend",
            "Paint Hard",
            "Paint Hard Pressure",
            "Paint Soft",
            "Paint Soft Pressure",
            "Paint Square",
        ],
    ),
    ("brush_sculpt", "Density", &["Density"]),
    ("brush_sculpt", "Multires Displacement Eraser", &["Erase Multires Displacement"]),
    ("brush_sculpt", "Multires Displacement Smear", &["Smear Multires Displacement"]),
    ("brush_vertex_paint", "Blur", &["Blur"]),
    ("brush_vertex_paint", "Average", &["Average"]),
    ("brush_vertex_paint", "Smear", &["Smear"]),
    ("brush_texture_paint", "Blur", &["Blur"]),
    ("brush_texture_paint", "Smear", &["Smear"]),
    ("brush_texture_paint", "Clone", &["Clone"]),
    ("brush_texture_paint", "Fill", &["Fill"]),
    ("brush_texture_paint", "Mask", &["Mask"]),
    ("brush_weight_paint", "Blur", &["Blur"]),
    ("brush_weight_paint", "Average", &["Average"]),
    ("brush_weight_paint", "Smear", &["Smear"]),
    ("brush_sculpt_curves", "Selection Paint", &["Select"]),
    ("brush_sculpt_curves", "Density", &["Density"]),
    ("brush_sculpt_curves", "Add", &["Add"]),
    ("brush_sculpt_curves", "Delete", &["Delete"]),
    ("brush_gpencil_paint", "Fill", &["Fill"]),
    ("brush_gpencil_paint", "Erase", &["Eraser Hard", "Eraser Soft", "Eraser Stroke"]),
    ("brush_gpencil_sculpt", "Clone", &["Clone"]),
    ("brush_gpencil_weight", "Blur", &["Blur"]),
    ("brush_gpencil_weight", "Average", &["Average"]),
    ("brush_gpencil_weight", "Smear", &["Smear"]),
    ("brush_gpencil_vertex", "Blur", &["Blur"]),
    ("brush_gpencil_vertex", "Average", &["Average"]),
    ("brush_gpencil_vertex", "Smear", &["Smear"]),
    ("brush_gpencil_vertex", "Replace", &["Replace"]),
];

const STROKE_SHELF: &str = "brush_gpencil_paint";
const STROKE_SHAPE_TOOLS: [&str; 6] = ["Box", "Circle", "Line", "Polyline", "Arc", "Curve"];
const STROKE_SHAPE_BRUSHES: [&str; 8] =
    ["Airbrush", "Ink Pen", "Ink Pen Rough", "Marker Bold", "Marker Chisel", "Pen", "Pencil", "Pencil Soft"];

#[derive(Clone, Debug, PartialEq)]
pub struct ShelfToolFilter {
    pub tool: String,
    pub groups: Vec<ToolGroup>,
}

impl ShelfToolFilter {
    fn uses_brushes(&self, title: &str) -> bool {
        self.groups
            .iter()
            .flat_map(|group| &group.slots)
            .flat_map(|slot| &slot.members)
            .any(|member| member.uses_brushes && member.title == title)
    }

    pub fn offers(&self, shelf: &str, brush: &str) -> bool {
        if !self.uses_brushes(&self.tool) {
            return true;
        }

        if shelf == STROKE_SHELF && STROKE_SHAPE_TOOLS.contains(&self.tool.as_str()) {
            return STROKE_SHAPE_BRUSHES.contains(&brush);
        }

        let mut of_shelf = SPECIAL_TOOL_BRUSHES.iter().filter(|(owner, _, _)| *owner == shelf);

        if let Some((_, _, brushes)) = of_shelf.clone().find(|(_, title, _)| *title == self.tool) {
            return brushes.contains(&brush);
        }

        !of_shelf.any(|(_, title, brushes)| brushes.contains(&brush) && self.uses_brushes(title))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::popup::stroke_brush_shelf::stroke_shelf_content;
    use crate::viewport_chrome::chrome_mode::ChromeMode;
    use crate::viewport_chrome::melyth_tool_tables::tool_groups_of;
    use melyth_action_values::rigging::object::kind::ObjectMode;
    use melyth_engine_session::tool_mode_facts::ToolModeFacts;
    use melyth_screen_values::screen_layout::asset_shelf_content::AssetShelfContent;

    fn filter(mode: ChromeMode, tool: &str, facts: ToolModeFacts) -> ShelfToolFilter {
        ShelfToolFilter { tool: tool.to_owned(), groups: tool_groups_of(mode, None, facts) }
    }

    #[test]
    fn every_named_brush_is_on_its_shelf() {
        let mut shelves = vec![
            AssetShelfContent::sculpt(),
            AssetShelfContent::texture_paint(),
            AssetShelfContent::vertex_paint(),
            AssetShelfContent::weight_paint(),
            AssetShelfContent::sculpt_curves(),
        ];

        shelves.extend(
            [
                ObjectMode::PaintGreasePencil,
                ObjectMode::SculptGreasePencil,
                ObjectMode::WeightGreasePencil,
                ObjectMode::VertexGreasePencil,
            ]
            .into_iter()
            .filter_map(stroke_shelf_content),
        );

        for (shelf, tool, brushes) in SPECIAL_TOOL_BRUSHES {
            let content = shelves.iter().find(|content| content.id == *shelf);

            for brush in *brushes {
                let listed = content.is_some_and(|content| content.entries.iter().any(|entry| entry.name == *brush));

                assert!(listed, "{shelf} lists {brush} for {tool}");
            }
        }
    }

    #[test]
    fn a_special_tool_shows_its_own_brushes_and_the_brush_tool_the_rest() {
        let mask = filter(ChromeMode::Sculpt, "Mask", ToolModeFacts::default());
        let brush = filter(ChromeMode::Sculpt, "Brush", ToolModeFacts::default());

        assert!(mask.offers("brush_sculpt", "Mask") && !mask.offers("brush_sculpt", "Draw"));
        assert!(brush.offers("brush_sculpt", "Draw") && !brush.offers("brush_sculpt", "Mask"));
    }

    #[test]
    fn a_brush_whose_tool_the_mode_does_not_show_stays_with_the_brush_tool() {
        let plain = filter(ChromeMode::Sculpt, "Brush", ToolModeFacts::default());
        let dynamic =
            filter(ChromeMode::Sculpt, "Brush", ToolModeFacts { dynamic_topology: true, ..ToolModeFacts::default() });

        assert!(plain.offers("brush_sculpt", "Density"));
        assert!(!dynamic.offers("brush_sculpt", "Density"));
    }

    #[test]
    fn a_shape_tool_shows_the_drawing_brushes() {
        let shape = filter(ChromeMode::PaintGreasePencil, "Circle", ToolModeFacts::default());

        assert!(shape.offers("brush_gpencil_paint", "Pencil"));
        assert!(!shape.offers("brush_gpencil_paint", "Tint") && !shape.offers("brush_gpencil_paint", "Eraser Hard"));
    }

    #[test]
    fn a_tool_that_uses_no_brush_hides_nothing() {
        assert!(filter(ChromeMode::Sculpt, "Move", ToolModeFacts::default()).offers("brush_sculpt", "Mask"));
    }
}
