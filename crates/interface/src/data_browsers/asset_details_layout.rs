use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::data_browsers::browser_colours::{header_edge, side_back};
use crate::data_browsers::file_browser_commands::{
    ASSET_CATALOG_ID_PATH, ASSET_CATALOG_NAME_PATH, ASSET_FIELD_PREFIX, ASSET_IMPORT_METHOD_PATH, ASSET_METADATA_ROOT,
    ASSET_NAME_PATH, ASSET_PREFERS_OWN_IMPORT_PATH, ASSET_ROOT, ASSET_SOURCE_PATH,
};
use crate::data_browsers::file_browser_snapshot::{AssetDetails, AssetImportShown, BrowserKind, FileBrowserSnapshot};
use crate::data_browsers::region_painter::RegionPainter;
use crate::layout::panel_reordering::PanelReordering;
use crate::layout::region_layout::lay_out_region;
use crate::layout::region_view::RegionView;
use crate::panels::condition_clause::read_only_path;
use crate::panels::panel_definition::PanelDefinition;
use crate::panels::panel_row::RegionLayout;
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::properties_content::{ListContent, PropertiesContent};
use crate::panels::template_texts::{TemplateText, template_text};
use crate::region::draw_translation::moved_target;
use crate::region::live_property::LiveProperty;
use crate::region::tab_layout::{panels_of_tab, region_layout_of};

pub const METADATA_TAB: &str = "sidebar.assetbrowser.metadata";
pub const IMPORT_TAB: &str = "sidebar.assetbrowser.import";
pub const METADATA_PANEL: &str = "ASSETBROWSER_PT_metadata";
pub const PREVIEW_PANEL: &str = "ASSETBROWSER_PT_metadata_preview";
pub const TAGS_PANEL: &str = "ASSETBROWSER_PT_metadata_tags";
pub const IMPORT_PANEL: &str = "ASSETBROWSER_PT_import";
pub const TAGS_LIST: &str = "tags";
const ACTIVE_ASSET: &str = "context.asset";
const ACTIVE_FILE: &str = "context.active_file";
const FILE_ASSET: &str = "FileSelectEntry.asset_data";
const BROWSE_MODE: &str = "SpaceFileBrowser.browse_mode";
const LOCAL_ASSET: &str = "AssetRepresentation.local_id";
const ONLINE_ASSET: &str = "AssetRepresentation.is_online";
const DEVELOPER_INTERFACE: &str = "PreferencesView.show_developer_ui";
const ASSET_DEBUG_INFO: &str = "PreferencesExperimental.show_asset_debug_info";
const RECORDED_METADATA: &str = "AssetMetaData";
const RECORDED_PREFERS_OWN_IMPORT: &str = "AssetMetaData.use_preferred_import_method";
const OWNER_ROOTS: [(&str, &str); 4] = [
    ("ID", ASSET_ROOT),
    ("AssetRepresentation", ASSET_ROOT),
    ("WindowManager", ASSET_ROOT),
    (RECORDED_METADATA, ASSET_METADATA_ROOT),
];

fn details_content(details: Option<&AssetDetails>) -> PropertiesContent {
    let mut content = PropertiesContent {
        owner_roots: OWNER_ROOTS.iter().map(|(owner, root)| ((*owner).to_owned(), (*root).to_owned())).collect(),
        ..PropertiesContent::default()
    };

    if let Some(details) = details {
        let icon_key = template_text(TemplateText::AssetIconKey).to_owned();

        match details.preview {
            Some(picture) => content.pictures.push((icon_key, picture.0)),
            None => content.computed_texts.push((icon_key, details.kind_icon.clone())),
        }

        content.add_list((
            TAGS_LIST.to_owned(),
            ListContent {
                rows: details.tags.iter().map(|tag| tag.name.clone()).collect(),
                active: details.tags.iter().position(|tag| tag.active),
                arrival: None,
                checks: Vec::new(),
                icons: Vec::new(),
            },
        ));
    }

    content
}

fn shown_panels(details: Option<&AssetDetails>) -> Vec<PanelDefinition> {
    let content = details_content(details);

    [METADATA_TAB, IMPORT_TAB].into_iter().flat_map(|tab| panels_of_tab(tab, &content)).collect()
}

fn opened_panels(details: &AssetDetails) -> HashMap<String, bool> {
    HashMap::from([
        (PREVIEW_PANEL.to_owned(), details.preview_expanded),
        (TAGS_PANEL.to_owned(), details.tags_expanded),
        (IMPORT_PANEL.to_owned(), details.import_expanded),
    ])
}

fn import_options(import: &AssetImportShown) -> Vec<ChoiceOption> {
    import
        .methods
        .iter()
        .map(|method| ChoiceOption {
            identifier: method.identifier.clone(),
            label: method.title.clone(),
            icon: None,
            tooltip: None,
            arrives: method.arrives.clone(),
        })
        .collect()
}

fn text_property(text: &str, settable: bool) -> LiveProperty {
    LiveProperty { value: ShownValue::Text(text.to_owned()), control: None, settable, arrives: None }
}

fn detail_values(
    kind: BrowserKind,
    details: Option<&AssetDetails>,
) -> (HashMap<String, ShownValue>, HashMap<String, LiveProperty>) {
    let shows_catalogue = details.is_some_and(|details| details.catalogue.is_some());
    let mut values = HashMap::from([
        (ACTIVE_ASSET.to_owned(), ShownValue::Flag(details.is_some())),
        (ACTIVE_FILE.to_owned(), ShownValue::Flag(details.is_some())),
        (FILE_ASSET.to_owned(), ShownValue::Flag(details.is_some())),
        (BROWSE_MODE.to_owned(), ShownValue::Choice(kind.browse_mode().to_owned())),
        (DEVELOPER_INTERFACE.to_owned(), ShownValue::Flag(shows_catalogue)),
        (ASSET_DEBUG_INFO.to_owned(), ShownValue::Flag(shows_catalogue)),
    ]);
    let mut live = HashMap::new();
    let Some(details) = details else { return (values, live) };

    values.insert(LOCAL_ASSET.to_owned(), ShownValue::Flag(details.is_local));
    values.insert(ONLINE_ASSET.to_owned(), ShownValue::Flag(details.is_online));
    live.insert(ASSET_NAME_PATH.to_owned(), text_property(&details.name, details.name_is_editable));
    live.insert(ASSET_SOURCE_PATH.to_owned(), text_property(&details.source_path, false));

    if let Some(catalogue) = &details.catalogue {
        live.insert(ASSET_CATALOG_ID_PATH.to_owned(), text_property(&catalogue.identifier, details.is_local));
        live.insert(ASSET_CATALOG_NAME_PATH.to_owned(), text_property(&catalogue.simple_name, false));
    }

    for field in &details.fields {
        let recorded = format!("{RECORDED_METADATA}.{}", field.identifier);

        values.insert(recorded.clone(), ShownValue::Text(field.text.clone()));
        values.insert(read_only_path(&recorded), ShownValue::Flag(!field.editable));
        live.insert(format!("{ASSET_FIELD_PREFIX}{}", field.identifier), text_property(&field.text, field.editable));
    }

    if let Some(import) = &details.import {
        values.insert(RECORDED_PREFERS_OWN_IMPORT.to_owned(), ShownValue::Flag(import.prefers_own_method));
        values.insert(read_only_path(RECORDED_PREFERS_OWN_IMPORT), ShownValue::Flag(!import.method_is_editable));
        live.insert(
            ASSET_PREFERS_OWN_IMPORT_PATH.to_owned(),
            LiveProperty {
                value: ShownValue::Flag(import.prefers_own_method),
                control: None,
                settable: import.method_is_editable,
                arrives: None,
            },
        );
        live.insert(
            ASSET_IMPORT_METHOD_PATH.to_owned(),
            LiveProperty {
                value: ShownValue::Choice(import.method.clone()),
                control: Some(PropertyControl::Choice { options: import_options(import), expanded: false }),
                settable: import.method_is_editable,
                arrives: None,
            },
        );
    }

    values.extend(live.iter().map(|(path, property)| (path.clone(), property.value.clone())));

    (values, live)
}

pub fn asset_details_layout(snapshot: &FileBrowserSnapshot) -> (RegionLayout, HashMap<String, ShownValue>) {
    let details = snapshot.asset_details.as_ref();
    let panels = shown_panels(details);
    let opened = details.map(opened_panels).unwrap_or_default();
    let (values, live) = detail_values(snapshot.kind, details);

    let layout = region_layout_of(&panels, &opened, &live, &values, &PanelStateContext::default());

    (layout, values)
}

pub fn lay_out_asset_details(
    painter: &mut RegionPainter<'_>,
    area: PointRect,
    snapshot: &FileBrowserSnapshot,
    scroll_points: f32,
) -> f32 {
    if area.width <= 0.0 || area.height <= 0.0 {
        return 0.0;
    }

    let (layout, values) = asset_details_layout(snapshot);
    let view = RegionView { width_points: area.width, height_points: area.height, scroll_y_points: scroll_points };
    let laid = lay_out_region(
        &layout,
        &values,
        painter.states,
        painter.theme,
        &view,
        &mut *painter.atlas,
        PanelReordering::Fixed,
    );
    let origin = RegionPoint { x: area.x, y: area.y };

    painter.push_flat_box(area, side_back());
    painter.push_vertical_line(area.x + 0.5, area.y, area.max_y(), header_edge());
    painter.push_clip(area);
    painter.draw.items.extend(laid.draw.items.iter().map(|drawn| drawn.moved_by(origin)));
    for target in &laid.hits.targets {
        painter.push_hit(moved_target(target, origin));
    }

    painter.pop_clip();

    laid.content_height_points
}
