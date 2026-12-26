use melyth_action_values::operator_connection::OperatorId;
use melyth_interface::data_browsers::asset_details_layout::{
    IMPORT_PANEL, IMPORT_TAB, METADATA_PANEL, METADATA_TAB, PREVIEW_PANEL, TAGS_PANEL, asset_details_layout,
};
use melyth_interface::data_browsers::file_browser_region::FileBrowserRegion;
use melyth_interface::data_browsers::file_browser_snapshot::{
    AssetDetails, AssetImportShown, AssetMetadataField, AssetTagShown, BrowserChoice, BrowserKind, FileBrowserSnapshot,
};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::HitTarget;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::panels::panel_row::PanelRow;
use melyth_interface::panels::panel_tables::tab_of_panel;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::RegionPoint;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const VIEW: RegionView = RegionView { width_points: 900.0, height_points: 600.0, scroll_y_points: 0.0 };

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn field(identifier: &str, text: &str, editable: bool) -> AssetMetadataField {
    AssetMetadataField {
        identifier: identifier.to_owned(),
        label: identifier.to_owned(),
        text: text.to_owned(),
        editable,
    }
}

fn details() -> AssetDetails {
    AssetDetails {
        name: "Suzanne".to_owned(),
        name_is_editable: true,
        source_path: "/libraries/heads.melyth".to_owned(),
        is_local: false,
        is_online: false,
        fields: vec![
            field("description", "", true),
            field("license", "CC0", false),
            field("copyright", "", false),
            field("author", "", true),
        ],
        import: Some(AssetImportShown {
            prefers_own_method: true,
            method: "APPEND_REUSE".to_owned(),
            methods: vec![BrowserChoice {
                identifier: "APPEND_REUSE".to_owned(),
                title: "Append (Reuse Data)".to_owned(),
                arrives: None,
            }],
            method_is_editable: true,
        }),
        preview: None,
        kind_icon: "OBJECT_DATA".to_owned(),
        catalogue: None,
        tags: vec![AssetTagShown { name: "head".to_owned(), active: true }],
        import_expanded: true,
        preview_expanded: true,
        tags_expanded: true,
    }
}

fn browsing(shown: Option<AssetDetails>, shows_asset_details: bool) -> FileBrowserSnapshot {
    FileBrowserSnapshot {
        kind: BrowserKind::Assets,
        directory: "/libraries".to_owned(),
        shows_asset_details,
        asset_details: shown,
        ..FileBrowserSnapshot::default()
    }
}

fn region_with(shown: FileBrowserSnapshot, atlas: &mut GlyphAtlas) -> FileBrowserRegion {
    let mut region = FileBrowserRegion::new();

    region.adopt(shown);
    region.laid_out(&VIEW, atlas);

    region
}

fn target(hits: &[HitTarget], control_id: &str) -> Option<HitTarget> {
    hits.iter().find(|found| found.control_id == control_id).cloned()
}

fn click(
    region: &mut FileBrowserRegion,
    atlas: &mut GlyphAtlas,
    control_id: &str,
) -> Result<Vec<RegionCommand>, Box<dyn std::error::Error>> {
    let found = target(&region.laid_out(&VIEW, atlas).hits.targets, control_id).ok_or("missing control")?;
    let at = RegionPoint { x: found.rect.x + 0.5 * found.rect.width, y: found.rect.y + 0.5 * found.rect.height };
    let modifiers = KeyModifiers::default();
    let mut commands = region
        .respond(&RegionEvent::PointerPressed {
            point: at,
            button: LogicalPointerButton::Primary,
            modifiers,
            clicks: 1,
        })
        .commands;

    region.laid_out(&VIEW, atlas);
    commands.extend(
        region
            .respond(&RegionEvent::PointerReleased { point: at, button: LogicalPointerButton::Primary, modifiers })
            .commands,
    );

    Ok(commands)
}

#[test]
fn the_asset_details_region_is_drawn_only_when_it_is_shown() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut hidden = region_with(browsing(Some(details()), false), &mut atlas);
    let hidden_targets = hidden.laid_out(&VIEW, &mut atlas).hits.targets.clone();

    assert!(
        target(&hidden_targets, OperatorId::ASSET_TAG_ADD.idname()).is_none(),
        "space_file.cc:323-335 hides the TOOL_PROPS region in the asset browser by default"
    );

    let mut shown = region_with(browsing(Some(details()), true), &mut atlas);
    let shown_targets = shown.laid_out(&VIEW, &mut atlas).hits.targets.clone();

    assert!(target(&shown_targets, OperatorId::ASSET_TAG_ADD.idname()).is_some(), "the Tags panel's Add button");
    assert!(target(&shown_targets, OperatorId::ASSET_TAG_REMOVE.idname()).is_some(), "the Tags panel's Remove button");

    Ok(())
}

#[test]
fn an_asset_browser_with_no_active_asset_draws_the_note_and_no_panel() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(browsing(None, true), &mut atlas);
    let targets = region.laid_out(&VIEW, &mut atlas).hits.targets.clone();

    for control in [
        OperatorId::ASSET_TAG_ADD.idname(),
        OperatorId::ASSET_TAG_REMOVE.idname(),
        OperatorId::ED_LIB_ID_GENERATE_PREVIEW.idname(),
    ] {
        assert!(
            target(&targets, control).is_none(),
            "space_filebrowser.py:772-775 draws No active asset and returns, so {control} is not drawn"
        );
    }

    Ok(())
}

#[test]
fn the_preview_and_tag_buttons_run_the_references_operators() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(browsing(Some(details()), true), &mut atlas);

    for control in [
        OperatorId::ED_LIB_ID_LOAD_CUSTOM_PREVIEW.idname(),
        OperatorId::ED_LIB_ID_GENERATE_PREVIEW.idname(),
        OperatorId::ASSET_TAG_ADD.idname(),
        OperatorId::ASSET_TAG_REMOVE.idname(),
    ] {
        let commands = click(&mut region, &mut atlas, control)?;

        assert!(
            commands.iter().any(|command| matches!(command, RegionCommand::RunOperator { operation } if operation.control_id() == control)),
            "{control} runs its operator"
        );
    }

    let menu = click(&mut region, &mut atlas, "menu.ASSETBROWSER_MT_metadata_preview_menu")?;

    assert!(
        menu.iter().any(|command| matches!(command, RegionCommand::OpenRecordedMenu { menu, .. }
            if menu == "ASSETBROWSER_MT_metadata_preview_menu")),
        "space_filebrowser.py:869 draws the preview menu"
    );

    Ok(())
}

#[test]
fn a_metadata_field_is_drawn_only_when_it_is_set_or_can_be_changed() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(browsing(Some(details()), true), &mut atlas);
    let targets = region.laid_out(&VIEW, &mut atlas).hits.targets.clone();

    for shown in ["file_browser.asset_metadata.description", "file_browser.asset_metadata.license"] {
        assert!(target(&targets, shown).is_some(), "{shown} is either set or editable");
    }

    assert!(
        target(&targets, "file_browser.asset_metadata.copyright").is_none(),
        "space_filebrowser.py:766-769 leaves an empty, non-editable field out"
    );

    Ok(())
}

#[test]
fn the_import_panel_is_drawn_only_when_its_method_is_used_or_editable() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut unused = details();

    unused.import = Some(AssetImportShown {
        prefers_own_method: false,
        method: "APPEND_REUSE".to_owned(),
        methods: Vec::new(),
        method_is_editable: false,
    });

    let mut region = region_with(browsing(Some(unused), true), &mut atlas);
    let targets = region.laid_out(&VIEW, &mut atlas).hits.targets.clone();

    assert!(
        target(&targets, "file_browser.asset_metadata.preferred_import_method").is_none(),
        "space_filebrowser.py:826-834 polls the Import panel away when the method is neither used nor editable"
    );

    let mut used = region_with(browsing(Some(details()), true), &mut atlas);
    let drawn = used.laid_out(&VIEW, &mut atlas).hits.targets.clone();

    assert!(
        target(&drawn, "file_browser.asset_metadata.preferred_import_method").is_some(),
        "the Preferred Method choice"
    );
    assert!(
        target(&drawn, "file_browser.asset_metadata.use_preferred_import_method").is_some(),
        "space_filebrowser.py:847-848 draws the checkbox when the method can be edited"
    );

    Ok(())
}

#[test]
fn the_header_offers_the_asset_details_region_toggle() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(browsing(Some(details()), false), &mut atlas);
    let targets = region.laid_out(&VIEW, &mut atlas).hits.targets.clone();
    let toggle = target(&targets, "property.show_region_tool_props").ok_or("missing Asset Details toggle")?;

    assert!(toggle.enabled, "the Asset Details toggle is offered, not drawn disabled with an arrival");

    Ok(())
}

fn property_paths(rows: &[PanelRow], paths: &mut Vec<String>) {
    for row in rows {
        if let Some(path) = row.property_path() {
            paths.push(path.to_owned());
        }

        property_paths(row.child_rows(), paths);
    }
}

#[test]
fn the_asset_details_panels_and_rows_come_from_the_recorded_sidebar_table() -> TestOutcome {
    let (layout, _) = asset_details_layout(&browsing(Some(details()), true));
    let ids: Vec<&str> = layout.panels.iter().map(|panel| panel.id.as_str()).collect();

    assert_eq!(
        ids,
        vec![METADATA_PANEL, PREVIEW_PANEL, TAGS_PANEL, IMPORT_PANEL],
        "space_filebrowser.py:975-979 registers them in this order"
    );
    assert_eq!(tab_of_panel(METADATA_PANEL), Some(METADATA_TAB));
    assert_eq!(tab_of_panel(IMPORT_PANEL), Some(IMPORT_TAB));

    let metadata = layout.panels.iter().find(|panel| panel.id == METADATA_PANEL).ok_or("no metadata panel")?;
    let mut paths = Vec::new();

    property_paths(&metadata.body, &mut paths);

    assert_eq!(
        paths,
        vec![
            "file_browser.asset.name",
            "file_browser.asset.asset_path_dummy",
            "file_browser.asset_metadata.description",
            "file_browser.asset_metadata.license",
            "file_browser.asset_metadata.author",
        ],
        "space_filebrowser.py:795-815: the name, the source row, then each set or editable metadata field"
    );

    Ok(())
}

#[test]
fn the_preferred_method_heading_is_drawn_in_the_label_column_of_its_checkbox() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(browsing(Some(details()), true), &mut atlas);
    let laid = region.laid_out(&VIEW, &mut atlas);
    let checkbox = target(&laid.hits.targets, "file_browser.asset_metadata.use_preferred_import_method")
        .ok_or("missing the Preferred Method checkbox")?;
    let headings: Vec<_> = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Text(run) if run.text == "Preferred Method" => Some(run.baseline_origin),
            _ => None,
        })
        .collect();

    let [heading] = headings.as_slice() else { return Err("the heading is drawn once".into()) };

    assert!(
        heading.x < checkbox.rect.x,
        "interface_layout.cc:2166-2168 puts the row heading in the split label column"
    );
    assert!(heading.y >= checkbox.rect.y && heading.y <= checkbox.rect.max_y());

    Ok(())
}

#[test]
fn the_asset_panels_follow_their_traced_polls_and_not_a_code_table() {
    let ids_of = |snapshot: &FileBrowserSnapshot| -> Vec<String> {
        asset_details_layout(snapshot).0.panels.iter().map(|panel| panel.id.clone()).collect()
    };
    let without_import = AssetDetails { import: None, ..details() };
    let fixed_import = AssetDetails {
        import: details().import.map(|import| AssetImportShown {
            prefers_own_method: false,
            method_is_editable: false,
            ..import
        }),
        ..details()
    };

    assert_eq!(ids_of(&browsing(None, true)), vec![METADATA_PANEL.to_owned()], "no active file: metadata only");
    assert_eq!(ids_of(&browsing(Some(without_import), true)), vec![METADATA_PANEL, PREVIEW_PANEL, TAGS_PANEL]);
    assert_eq!(ids_of(&browsing(Some(fixed_import), true)), vec![METADATA_PANEL, PREVIEW_PANEL, TAGS_PANEL]);
    assert!(
        ids_of(&FileBrowserSnapshot { kind: BrowserKind::Files, ..browsing(Some(details()), true) }).is_empty(),
        "every asset panel polls browse_mode == ASSETS"
    );
}
