use crate::panels::panel_definition::PanelDefinition;
use crate::panels::panel_row::PanelRow;
use melyth_interface_draw::layout_tree::PropertyControl;

fn query_words(query: &str) -> Vec<String> {
    query.to_lowercase().split_whitespace().map(str::to_owned).collect()
}

fn names_every_word(text: &str, words: &[String]) -> bool {
    let lowered = text.to_lowercase();

    words.iter().all(|word| lowered.contains(word.as_str()))
}

fn node_matches(node: &PanelRow, words: &[String]) -> bool {
    match node {
        PanelRow::Property { label, control, .. } => {
            names_every_word(label, words)
                || matches!(control, PropertyControl::Choice { options, expanded: true }
                    if options.iter().any(|option| names_every_word(&option.label, words)))
        }
        PanelRow::Operator { label, .. } => names_every_word(label, words),
        PanelRow::Label { text, .. } | PanelRow::StyledLabel { text, .. } => names_every_word(text, words),
        PanelRow::Row { children, .. }
        | PanelRow::Column { children, .. }
        | PanelRow::Split { children, .. }
        | PanelRow::Boxed { children }
        | PanelRow::Shown { children, .. }
        | PanelRow::Tooltip { children, .. }
        | PanelRow::ActiveWhen { children, .. }
        | PanelRow::EnabledWhen { children, .. }
        | PanelRow::Inactive { children }
        | PanelRow::Pulldown { children }
        | PanelRow::Bar { children }
        | PanelRow::Presented { children, .. }
        | PanelRow::Indented { children, .. } => children.iter().any(|child| node_matches(child, words)),
        PanelRow::Separator
        | PanelRow::FlexibleSpace
        | PanelRow::Picture { .. }
        | PanelRow::Scope { .. }
        | PanelRow::Progress { .. }
        | PanelRow::ColourRamp { .. }
        | PanelRow::CurveMapping { .. } => false,
    }
}

fn panel_matches(panel: &PanelDefinition, words: &[String]) -> bool {
    names_every_word(&panel.title, words)
        || panel.header.iter().chain(&panel.body).any(|node| node_matches(node, words))
}

pub fn has_search_match(panels: &[PanelDefinition], query: &str) -> bool {
    let words = query_words(query);

    words.is_empty() || panels.iter().any(|panel| panel_matches(panel, &words))
}

fn faded_rows(nodes: Vec<PanelRow>, words: &[String]) -> Vec<PanelRow> {
    nodes
        .into_iter()
        .map(|node| match node {
            PanelRow::Column { children, aligned, heading } => {
                PanelRow::Column { children: faded_rows(children, words), aligned, heading }
            }
            PanelRow::Shown { condition, children } => {
                PanelRow::Shown { condition, children: faded_rows(children, words) }
            }
            PanelRow::Separator => PanelRow::Separator,
            other if node_matches(&other, words) => other,
            other => PanelRow::Inactive { children: vec![other] },
        })
        .collect()
}

pub fn searched_panel(panel: PanelDefinition, query: &str) -> PanelDefinition {
    let words = query_words(query);
    if words.is_empty() || names_every_word(&panel.title, &words) {
        return PanelDefinition { closed_at_first: panel.closed_at_first && words.is_empty(), ..panel };
    }

    PanelDefinition { closed_at_first: false, body: faded_rows(panel.body, &words), ..panel }
}

pub fn unmatched_panel_ids(panels: &[PanelDefinition], query: &str) -> Vec<String> {
    let words = query_words(query);
    if words.is_empty() {
        return Vec::new();
    }

    let by_id: std::collections::HashMap<&str, _> = panels.iter().map(|panel| (panel.id.as_str(), panel)).collect();
    let mut kept: std::collections::HashSet<&str> = std::collections::HashSet::new();

    for panel in panels.iter().filter(|panel| panel_matches(panel, &words)) {
        let mut current = Some(panel);

        while let Some(found) = current {
            kept.insert(found.id.as_str());

            current = found.parent.as_deref().and_then(|parent| by_id.get(parent).copied());
        }
    }

    panels.iter().filter(|panel| !kept.contains(&panel.id.as_str())).map(|panel| panel.id.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn panel(id: &str, title: &str, parent: Option<&str>, labels: &[&str]) -> PanelDefinition {
        PanelDefinition {
            id: id.to_owned(),
            tab: "object".to_owned(),
            title: title.to_owned(),
            parent: parent.map(str::to_owned),
            closed_at_first: false,
            hides_header: false,
            shown_when: None,
            header: Vec::new(),
            body: labels.iter().map(|text| PanelRow::Label { text: (*text).to_owned(), icon: None }).collect(),
        }
    }

    fn object_panels() -> Vec<PanelDefinition> {
        vec![
            panel("transform", "Transform", None, &["Location", "Rotation"]),
            panel("delta", "Delta Transform", Some("transform"), &["Delta Location"]),
            panel("relations", "Relations", None, &["Parent", "Parent Type"]),
        ]
    }

    #[test]
    fn an_empty_search_hides_nothing() {
        assert!(unmatched_panel_ids(&object_panels(), "  ").is_empty());
    }

    #[test]
    fn every_word_must_be_named() {
        assert_eq!(unmatched_panel_ids(&object_panels(), "parent type"), ["transform", "delta"]);
        assert_eq!(unmatched_panel_ids(&object_panels(), "PARENT"), ["transform", "delta"]);
    }

    #[test]
    fn a_matching_sub_panel_keeps_its_parent() {
        assert_eq!(unmatched_panel_ids(&object_panels(), "delta location"), ["relations"]);
    }

    #[test]
    fn rows_that_do_not_match_fade_and_the_panel_opens() {
        let mut relations = panel("relations", "Relations", None, &["Parent", "Collection"]);

        relations.closed_at_first = true;

        let searched = searched_panel(relations, "parent");

        assert!(!searched.closed_at_first);
        assert!(matches!(&searched.body[0], PanelRow::Label { .. }));
        assert!(matches!(&searched.body[1], PanelRow::Inactive { .. }));
        assert!(has_search_match(&object_panels(), "parent"));
        assert!(!has_search_match(&object_panels(), "zzzz"));
    }

    #[test]
    fn nothing_named_hides_every_panel() {
        assert_eq!(unmatched_panel_ids(&object_panels(), "zzzz").len(), 3);
    }
}
