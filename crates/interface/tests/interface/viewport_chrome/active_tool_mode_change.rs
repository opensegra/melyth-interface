use melyth_interface::viewport_chrome::chrome_mode::ChromeMode;
use melyth_interface::viewport_chrome::default_tool::{
    BRUSH_TITLE, SELECT_BOX_TITLE, default_tool_title, shown_tool_title,
};
use melyth_interface::viewport_chrome::tool_slots::{ToolEntry, ToolGroup, ToolSlot};

fn wired(title: &str) -> ToolEntry {
    ToolEntry { title: title.to_owned(), icon: "ops.generic.select_box".to_owned(), arrives: None, uses_brushes: false }
}

fn groups(titles: &[&str]) -> Vec<ToolGroup> {
    vec![ToolGroup { slots: titles.iter().map(|title| ToolSlot { members: vec![wired(title)] }).collect() }]
}

#[test]
fn every_mode_s_first_visit_shows_that_mode_s_own_default_tool() {
    assert_eq!(default_tool_title(ChromeMode::Object), SELECT_BOX_TITLE);
    assert_eq!(default_tool_title(ChromeMode::Edit), SELECT_BOX_TITLE);
    assert_eq!(default_tool_title(ChromeMode::Pose), SELECT_BOX_TITLE);

    for brushing in [ChromeMode::Sculpt, ChromeMode::VertexPaint, ChromeMode::WeightPaint, ChromeMode::TexturePaint] {
        assert_eq!(
            default_tool_title(brushing),
            BRUSH_TITLE,
            "toolsystem_default_tool arms the brush in the sculpt and paint modes (wm_toolsystem.cc:1113-1127)"
        );
    }

    let object = groups(&[SELECT_BOX_TITLE, "Move"]);

    assert_eq!(
        shown_tool_title(ChromeMode::Object, None, &object),
        Some(SELECT_BOX_TITLE),
        "a mode holding no tool of its own shows its default, as WM_toolsystem_ref_ensure writes one"
    );
}

#[test]
fn a_tool_chosen_in_another_mode_never_shows_in_a_mode_that_cannot_run_it() {
    let object = groups(&[SELECT_BOX_TITLE, "Move", "Add Cube"]);

    assert_eq!(
        shown_tool_title(ChromeMode::Object, Some("Knife"), &object),
        Some(SELECT_BOX_TITLE),
        "the knife is an Edit Mode tool, so Object Mode shows its own default instead of highlighting nothing"
    );
    assert_eq!(
        shown_tool_title(ChromeMode::Edit, Some("Knife"), &groups(&[SELECT_BOX_TITLE, "Knife"])),
        Some("Knife"),
        "returning to the mode that has the knife re-arms it, as the reference's per-mode toolref does"
    );
}

#[test]
fn a_tool_whose_condition_went_away_is_replaced_by_the_mode_s_default() {
    let sculpt = groups(&[BRUSH_TITLE, "Box Mask"]);

    assert_eq!(
        shown_tool_title(ChromeMode::Sculpt, Some("Simplify"), &sculpt),
        Some(BRUSH_TITLE),
        "Simplify leaves the list when dyntopo goes off; the reference keeps the dead name and highlights \
         nothing (wm_toolsystem.cc:1095-1107, space_toolsystem_common.py:1094-1102), Melyth arms the default"
    );
    assert_eq!(
        shown_tool_title(ChromeMode::Sculpt, Some("Simplify"), &groups(&["Box Mask"])),
        None,
        "with no default in the list either, nothing is highlighted rather than a tool that is not there"
    );
}
