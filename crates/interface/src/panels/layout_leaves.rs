use crate::panels::panel_definition::PanelDefinition;
use crate::panels::panel_row::{PanelLayout, PanelRow, RegionLayout};

pub type LeafMap<'map> = &'map dyn Fn(PanelRow) -> Option<PanelRow>;

pub fn mapped_leaves(nodes: Vec<PanelRow>, map: LeafMap<'_>) -> Vec<PanelRow> {
    nodes
        .into_iter()
        .filter_map(|node| match node {
            PanelRow::Row { children, aligned } => {
                Some(PanelRow::Row { children: mapped_leaves(children, map), aligned })
            }
            PanelRow::Column { children, aligned, heading } => {
                Some(PanelRow::Column { children: mapped_leaves(children, map), aligned, heading })
            }
            PanelRow::Boxed { children } => Some(PanelRow::Boxed { children: mapped_leaves(children, map) }),
            PanelRow::Split { factor, children } => {
                Some(PanelRow::Split { factor, children: mapped_leaves(children, map) })
            }
            PanelRow::Shown { condition, children } => {
                Some(PanelRow::Shown { condition, children: mapped_leaves(children, map) })
            }
            leaf => map(leaf),
        })
        .collect()
}

pub fn mapped_panel_leaves(panel: PanelLayout, map: LeafMap<'_>) -> PanelLayout {
    PanelLayout {
        header: mapped_leaves(panel.header, map),
        body: mapped_leaves(panel.body, map),
        children: panel.children.into_iter().map(|child| mapped_panel_leaves(child, map)).collect(),
        ..panel
    }
}

pub fn mapped_region_leaves(layout: RegionLayout, map: LeafMap<'_>) -> RegionLayout {
    let panels = layout.panels.into_iter().map(|panel| mapped_panel_leaves(panel, map)).collect::<Vec<_>>();

    RegionLayout { panels: panels.into(), ..layout }
}

pub fn mapped_definition_leaves(definitions: Vec<PanelDefinition>, map: LeafMap<'_>) -> Vec<PanelDefinition> {
    definitions
        .into_iter()
        .map(|definition| PanelDefinition {
            header: mapped_leaves(definition.header, map),
            body: mapped_leaves(definition.body, map),
            ..definition
        })
        .collect()
}
