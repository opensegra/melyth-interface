use std::collections::BTreeSet;

use melyth_action_values::rigging::anim_data::NlaStripKind;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_interface::animation_editors::animation_editor_paths::{
    ACTION_CYCLIC, ACTION_END, ACTION_MANUAL_RANGE, ACTION_START, CURSOR_FRAME, CURSOR_VALUE, SHAPE_KEY_RELATIVE_TO,
    SHAPE_KEY_SLIDER_MAX, SHAPE_KEY_SLIDER_MIN, SHAPE_KEY_VALUE, SHAPE_KEY_VERTEX_GROUP, SHOW_CURSOR, SLOT_NAME,
    STRIP_ACTION, STRIP_INERTIAL, STRIP_INFLUENCE, STRIP_SLOT, STRIP_TIME,
};
use melyth_interface::animation_editors::animation_editors_region::AnimationEditorsRegion;
use melyth_interface::animation_editors::animation_sidebar_tab::AnimationSidebarTab;
use melyth_interface::animation_editors::animation_snapshot::{AnimationEditorsSnapshot, FrameRange};
use melyth_interface::animation_editors::editor_property::{ActionRangeField, EditorProperty, StripField};
use melyth_interface::animation_editors::sidebar_cards::{
    ACTION_CLIP_PANEL, ANIM_DATA_PANEL, SHAPE_KEY_PANEL, STRIP_ACTION_PANEL, STRIP_MODIFIERS_PANEL, STRIP_NAME_PANEL,
    STRIP_PANEL,
};
use melyth_interface::animation_editors::sidebar_facts::{
    ActionRangeFacts, ActiveStripFacts, AnimDataFacts, ShapeKeyFacts, SlotFacts,
};
use melyth_interface::animation_editors::sidebar_layout::sidebar_content_of;
use melyth_interface::animation_editors::sidebar_tables::{
    ACTION_PANEL, ACTION_PROPERTIES_PANEL, DOPE_SHEET_ACTION_TAB, GRAPH_VIEW_TAB, SLOT_PANEL, SidebarTables, VIEW_PANEL,
};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::panels::panel_row::{PanelLayout, PanelRow};
use melyth_interface::panels::recorded_tables::{RecordedRowKind, recorded_panels_of_tab};
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_interface_draw::point_rect::RegionPoint;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 600.0, scroll_y_points: 0.0 };

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn property_rows(rows: &[PanelRow], found: &mut Vec<(String, String)>) {
    for row in rows {
        match row {
            PanelRow::Property { field, label, .. } => found.push((field.path().to_owned(), label.clone())),
            PanelRow::Row { children, .. }
            | PanelRow::Column { children, .. }
            | PanelRow::Split { children, .. }
            | PanelRow::Boxed { children }
            | PanelRow::Shown { children, .. }
            | PanelRow::ActiveWhen { children, .. }
            | PanelRow::EnabledWhen { children, .. }
            | PanelRow::Tooltip { children, .. } => property_rows(children, found),
            _ => {}
        }
    }
}

fn panel_properties(panel: &PanelLayout) -> Vec<(String, String)> {
    let mut found = Vec::new();

    property_rows(&panel.body, &mut found);

    found
}

fn recorded_property_titles(tab: &str, panel_id: &str) -> Vec<String> {
    recorded_panels_of_tab(tab)
        .iter()
        .filter(|panel| panel.id == panel_id)
        .flat_map(|panel| panel.body.iter())
        .filter(|row| row.kind == RecordedRowKind::Property)
        .map(|row| row.title.clone())
        .collect()
}

fn dope_sheet_with_action() -> AnimationEditorsSnapshot {
    let mut snapshot =
        AnimationEditorsSnapshot { view_range: Some(FrameRange { first: 0.0, last: 100.0 }), ..Default::default() };

    snapshot.sidebar.has_active_object = true;
    snapshot.sidebar.action_range =
        Some(ActionRangeFacts { name: "CubeAction".to_owned(), manual: false, start: 1.0, end: 40.0, cyclic: false });
    snapshot.sidebar.slot = Some(SlotFacts { name: "OBCube".to_owned(), id_type: "Object".to_owned() });

    snapshot
}

fn shown_region(
    editor: AnimationEditorKind,
    snapshot: AnimationEditorsSnapshot,
    atlas: &mut GlyphAtlas,
) -> AnimationEditorsRegion {
    let mut region = AnimationEditorsRegion::new(editor, "area.1");

    region.adopt(snapshot);
    region.respond(&RegionEvent::Resized { width_points: 1200.0, height_points: 600.0, pixels_per_point: 2.0 });
    region.set_sidebar_shown(true);
    region.laid_out(&REGION_VIEW, atlas);

    region
}

fn centre_of(region: &mut AnimationEditorsRegion, atlas: &mut GlyphAtlas, control_id: &str) -> Option<RegionPoint> {
    let laid = region.laid_out(&REGION_VIEW, atlas);
    let target = laid.hits.targets.iter().find(|target| target.control_id == control_id)?;

    Some(RegionPoint { x: target.rect.x + 0.5 * target.rect.width, y: target.rect.y + 0.5 * target.rect.height })
}

fn clicked(region: &mut AnimationEditorsRegion, atlas: &mut GlyphAtlas, at: RegionPoint) -> Vec<RegionCommand> {
    let modifiers = KeyModifiers::default();
    let mut commands = Vec::new();

    for event in [
        RegionEvent::PointerPressed { point: at, button: LogicalPointerButton::Primary, modifiers, clicks: 1 },
        RegionEvent::PointerReleased { point: at, button: LogicalPointerButton::Primary, modifiers },
    ] {
        commands.extend(region.respond(&event).commands);
        region.laid_out(&REGION_VIEW, atlas);
    }

    commands
}

#[test]
fn the_graph_view_panel_is_built_from_its_generated_table_with_every_recorded_row() {
    let tables = SidebarTables::of_editor(AnimationEditorKind::Graph);
    let tabled = tables.tabled_panels(&AnimationEditorsSnapshot::default(), &BTreeSet::new());
    let view = tabled.panels.iter().find(|panel| panel.id == VIEW_PANEL);
    let rows = view.map(panel_properties).unwrap_or_default();
    let titles: Vec<String> = rows.iter().map(|(_, label)| label.clone()).collect();
    let paths: Vec<&str> = rows.iter().map(|(path, _)| path.as_str()).collect();

    assert_eq!(titles, recorded_property_titles(GRAPH_VIEW_TAB, VIEW_PANEL));
    assert_eq!(titles, vec!["Show Cursor", "Cursor X", "Y"]);
    assert_eq!(paths, vec![SHOW_CURSOR, CURSOR_FRAME, CURSOR_VALUE]);
    assert_eq!(
        tabled.values.get(SHOW_CURSOR),
        Some(&ShownValue::Flag(AnimationEditorsSnapshot::default().display.show_cursor))
    );

    for path in paths {
        assert!(EditorProperty::of_path(path).is_some(), "{path} routes to a typed editor property");
    }
}

#[test]
fn the_graph_sidebar_show_cursor_row_edits_its_typed_property() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let snapshot = AnimationEditorsSnapshot {
        view_range: Some(FrameRange { first: 0.0, last: 100.0 }),
        ..AnimationEditorsSnapshot::default()
    };
    let shown = snapshot.display.show_cursor;
    let mut region = shown_region(AnimationEditorKind::Graph, snapshot, &mut atlas);

    assert!(centre_of(&mut region, &mut atlas, SHOW_CURSOR).is_none(), "the Graph Editor opens on its F-Curve tab");

    let view_tab = centre_of(&mut region, &mut atlas, &AnimationSidebarTab::View.control_id()).ok_or("no View tab")?;

    clicked(&mut region, &mut atlas, view_tab);

    assert_eq!(region.sidebar_tab(), Some(AnimationSidebarTab::View));

    let toggle = centre_of(&mut region, &mut atlas, SHOW_CURSOR).ok_or("the Show Cursor row is not drawn")?;

    assert!(toggle.x > 1200.0 - 220.0, "the row sits in the sidebar at {toggle:?}");

    let commands = clicked(&mut region, &mut atlas, toggle);
    let edits: Vec<&ShownValue> = commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::SetProperty { field, value: shown, .. } if *field == SHOW_CURSOR => Some(shown),
            _ => None,
        })
        .collect();

    assert_eq!(edits, vec![&ShownValue::Flag(!shown)], "one click is one edit of the row's property: {commands:?}");
    assert_eq!(EditorProperty::of_path(SHOW_CURSOR), Some(EditorProperty::ShowCursor));

    Ok(())
}

#[test]
fn the_dope_sheet_action_tab_is_built_from_its_generated_table_and_polls_the_active_action() {
    let tables = SidebarTables::of_editor(AnimationEditorKind::DopeSheet);
    let tabled = tables.tabled_panels(&dope_sheet_with_action(), &BTreeSet::new());
    let ids: Vec<&str> = tabled.panels.iter().map(|panel| panel.id.as_str()).collect();

    assert_eq!(ids, vec![ACTION_PANEL, SLOT_PANEL, ACTION_PROPERTIES_PANEL]);

    for (panel_id, expected) in [
        (ACTION_PANEL, vec![ACTION_MANUAL_RANGE, ACTION_START, ACTION_END, ACTION_CYCLIC]),
        (SLOT_PANEL, vec![SLOT_NAME]),
    ] {
        let rows = tabled.panels.iter().find(|panel| panel.id == panel_id).map(panel_properties).unwrap_or_default();
        let titles: Vec<String> = rows.iter().map(|(_, label)| label.clone()).collect();
        let paths: Vec<&str> = rows.iter().map(|(path, _)| path.as_str()).collect();

        assert_eq!(titles, recorded_property_titles(DOPE_SHEET_ACTION_TAB, panel_id), "{panel_id}");
        assert_eq!(paths, expected, "{panel_id}");
    }

    assert_eq!(tabled.values.get(ACTION_END), Some(&ShownValue::Real(40.0)));
    assert_eq!(tabled.values.get(SLOT_NAME), Some(&ShownValue::Text("OBCube".to_owned())));
    assert_eq!(
        EditorProperty::of_path(ACTION_MANUAL_RANGE),
        Some(EditorProperty::ActionRange(ActionRangeField::Manual))
    );

    let without_action = tables.tabled_panels(&AnimationEditorsSnapshot::default(), &BTreeSet::new());

    assert!(without_action.panels.is_empty(), "the action and slot panels poll the active action");
}

#[test]
fn the_dope_sheet_manual_range_row_edits_its_typed_property() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = shown_region(AnimationEditorKind::DopeSheet, dope_sheet_with_action(), &mut atlas);
    let toggle =
        centre_of(&mut region, &mut atlas, ACTION_MANUAL_RANGE).ok_or("the Manual Frame Range row is not drawn")?;
    let commands = clicked(&mut region, &mut atlas, toggle);

    assert!(
        commands.iter().any(|command| matches!(
            command,
            RegionCommand::SetProperty { field, value: ShownValue::Flag(true), .. } if *field == ACTION_MANUAL_RANGE
        )),
        "the row edits the action's manual frame range: {commands:?}"
    );

    Ok(())
}

#[test]
fn the_strip_panel_shows_the_inertial_transition_toggle_only_for_a_transition_strip() {
    let tables = SidebarTables::of_editor(AnimationEditorKind::NonlinearAnimation);
    let strip_rows = |inertial: Option<bool>| {
        let mut snapshot = AnimationEditorsSnapshot::default();

        snapshot.sidebar.has_active_object = true;
        snapshot.sidebar.active_strip = Some(ActiveStripFacts {
            name: "Transition".to_owned(),
            start: 10.0,
            end: 20.0,
            inertial,
            ..Default::default()
        });

        let content =
            sidebar_content_of(AnimationEditorKind::NonlinearAnimation, &snapshot, &BTreeSet::new(), &tables, None);
        let rows = (&content.layout.panels)
            .into_iter()
            .find(|panel| panel.id == STRIP_PANEL)
            .map(panel_properties)
            .unwrap_or_default();

        (rows, content.values.get(STRIP_INERTIAL).cloned())
    };

    let (transition_rows, shown) = strip_rows(Some(true));

    assert!(
        transition_rows.iter().any(|(path, label)| path == STRIP_INERTIAL && label == "Inertial Transition"),
        "a transition strip shows the toggle: {transition_rows:?}"
    );
    assert_eq!(shown, Some(ShownValue::Flag(true)));

    let (clip_rows, clip_shown) = strip_rows(None);

    assert!(clip_rows.iter().all(|(path, _)| path != STRIP_INERTIAL), "a clip has no inertial toggle: {clip_rows:?}");
    assert_eq!(clip_shown, None);
    assert_eq!(EditorProperty::of_path(STRIP_INERTIAL), Some(EditorProperty::Strip(StripField::Inertial)));
}

fn nla_with_strip(strip: ActiveStripFacts) -> AnimationEditorsSnapshot {
    let mut snapshot = dope_sheet_with_action();

    if strip.kind != NlaStripKind::Clip {
        snapshot.sidebar.action_range = None;
    }

    snapshot.sidebar.active_strip = Some(strip);

    snapshot
}

fn nla_panels(
    snapshot: &AnimationEditorsSnapshot,
    toggled: &BTreeSet<String>,
    tab: AnimationSidebarTab,
) -> Vec<PanelLayout> {
    let tables = SidebarTables::of_editor(AnimationEditorKind::NonlinearAnimation);

    sidebar_content_of(AnimationEditorKind::NonlinearAnimation, snapshot, toggled, &tables, Some(tab))
        .layout
        .panels
        .into_vec()
}

fn ids_of(panels: &[PanelLayout]) -> Vec<&str> {
    panels.iter().map(|panel| panel.id.as_str()).collect()
}

#[test]
fn the_nla_strip_tab_shows_the_panels_its_strip_type_has() {
    let shown = |kind: NlaStripKind| {
        let snapshot = nla_with_strip(ActiveStripFacts { kind, ..Default::default() });

        nla_panels(&snapshot, &BTreeSet::new(), AnimationSidebarTab::Strip)
    };
    let clip = shown(NlaStripKind::Clip);
    let sound = shown(NlaStripKind::Sound);

    assert_eq!(ids_of(&clip), [STRIP_NAME_PANEL, STRIP_PANEL, ACTION_CLIP_PANEL, STRIP_ACTION_PANEL]);
    assert_eq!(ids_of(&clip[1].children), ["NLA_PT_evaluation", "NLA_PT_animated_strip_time"]);
    assert_eq!(ids_of(&shown(NlaStripKind::Meta)), [STRIP_NAME_PANEL, STRIP_PANEL]);
    assert_eq!(ids_of(&sound), [STRIP_NAME_PANEL, STRIP_PANEL]);
    assert!(sound[1].children.is_empty());
    assert_eq!(panel_properties(&sound[1]).len(), 2, "a sound strip has only its extent");
}

#[test]
fn the_nla_tabs_follow_the_active_strip() {
    let clip = nla_with_strip(ActiveStripFacts::default());
    let mut without_strip = AnimationEditorsSnapshot::default();

    without_strip.sidebar.anim_data = Some(AnimDataFacts::default());

    assert_eq!(ids_of(&nla_panels(&clip, &BTreeSet::new(), AnimationSidebarTab::Modifiers)), [STRIP_MODIFIERS_PANEL]);
    assert_eq!(
        ids_of(&nla_panels(&without_strip, &BTreeSet::new(), AnimationSidebarTab::Strip)),
        [ANIM_DATA_PANEL],
        "without a strip the Edited Action tab is the only one"
    );
}

#[test]
fn a_strips_child_panels_start_closed_and_open_when_toggled() {
    let clip = nla_with_strip(ActiveStripFacts::default());
    let toggled = BTreeSet::from(["NLA_PT_evaluation".to_owned(), ACTION_CLIP_PANEL.to_owned()]);
    let closed = |toggled: &BTreeSet<String>| {
        let panels = nla_panels(&clip, toggled, AnimationSidebarTab::Strip);

        [panels[1].closed, panels[1].children[0].closed, panels[1].children[1].closed, panels[2].closed]
    };

    assert_eq!(closed(&BTreeSet::new()), [false, true, true, true]);
    assert_eq!(closed(&toggled), [false, false, true, false]);
}

#[test]
fn influence_and_strip_time_are_editable_only_while_they_are_animated() {
    let editable = |animated: bool| {
        let strip =
            ActiveStripFacts { animated_influence: animated, animated_time: animated, ..ActiveStripFacts::default() };
        let panels = nla_panels(&nla_with_strip(strip), &BTreeSet::new(), AnimationSidebarTab::Strip);

        panels[1]
            .children
            .iter()
            .flat_map(|panel| &panel.body)
            .map(|row| match row {
                PanelRow::Property { field, enabled, .. } => (field.path().to_owned(), *enabled),
                other => panic!("{other:?} is not a setting"),
            })
            .collect::<Vec<_>>()
    };

    for animated in [false, true] {
        assert_eq!(editable(animated), [(STRIP_INFLUENCE.to_owned(), animated), (STRIP_TIME.to_owned(), animated)]);
    }
}

#[test]
fn the_action_clip_panel_offers_a_slot_only_with_an_action_and_locks_while_tweaking() {
    let action_rows = |snapshot: &AnimationEditorsSnapshot| {
        let panels = nla_panels(snapshot, &BTreeSet::new(), AnimationSidebarTab::Strip);

        panels.into_iter().find(|panel| panel.id == ACTION_CLIP_PANEL).unwrap_or_else(|| panic!("no Action Clip"))
    };
    let locked = nla_with_strip(ActiveStripFacts { action_locked: true, ..Default::default() });
    let mut empty = nla_with_strip(ActiveStripFacts::default());

    empty.sidebar.action_range = None;

    let has_slot = |panel: &PanelLayout| panel_properties(panel).iter().any(|(path, _)| path == STRIP_SLOT);

    assert!(has_slot(&action_rows(&locked)) && !has_slot(&action_rows(&empty)));
    assert!(matches!(
        &action_rows(&locked).body[0],
        PanelRow::Property { field, enabled: false, .. } if field.path() == STRIP_ACTION
    ));
}

#[test]
fn the_dope_sheet_shape_key_tab_holds_the_active_keys_settings() {
    let mut snapshot = dope_sheet_with_action();

    snapshot.sidebar.shape_key =
        Some(ShapeKeyFacts { slider_min: -0.5, slider_max: 2.0, takes_values: true, ..ShapeKeyFacts::default() });

    let tables = SidebarTables::of_editor(AnimationEditorKind::DopeSheet);
    let content = sidebar_content_of(
        AnimationEditorKind::DopeSheet,
        &snapshot,
        &BTreeSet::new(),
        &tables,
        Some(AnimationSidebarTab::ShapeKey),
    );
    let panels = content.layout.panels.into_vec();
    let rows = panel_properties(&panels[0]);
    let paths: Vec<&str> = rows.iter().map(|(path, _)| path.as_str()).collect();

    assert_eq!(ids_of(&panels), [SHAPE_KEY_PANEL]);
    assert_eq!(content.tabs.tabs, [AnimationSidebarTab::Action, AnimationSidebarTab::ShapeKey]);
    assert_eq!(
        paths,
        [SHAPE_KEY_VALUE, SHAPE_KEY_SLIDER_MIN, SHAPE_KEY_SLIDER_MAX, SHAPE_KEY_VERTEX_GROUP, SHAPE_KEY_RELATIVE_TO]
    );
    assert!(paths.iter().all(|path| EditorProperty::of_path(path).is_some()));
    assert!(
        matches!(
            &panels[0].body[0],
            PanelRow::Property { control: PropertyControl::Slider { minimum, maximum, .. }, .. }
                if (*minimum, *maximum) == (-0.5, 2.0)
        ),
        "the value slides between the key's own limits"
    );
}
