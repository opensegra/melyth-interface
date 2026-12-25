use std::collections::HashMap;

use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::panels::properties_content::PropertiesContent;
use crate::region::annotation_canvas::AnnotationCanvasShown;
use crate::region::annotation_rows::{AnnotationSubject, add_annotation_content, annotation_poll_reads};
use crate::region::live_property::LiveProperty;
use crate::region::live_property_reading::live_property_of;

const TOOL_OWNER: &str = "ToolSettings";
const TOOL_ROOT: &str = "scene.tool_settings";
const SPACE_TYPE_READ: &str = "Space.type";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnnotationPanelShown {
    pub content: PropertiesContent,
    pub live: HashMap<String, LiveProperty>,
    pub canvas: AnnotationCanvasShown,
}

pub fn side_panel_annotation_content(
    engine: &dyn SnapshotReads,
    subject: Option<AnnotationSubject>,
) -> PropertiesContent {
    let mut content = PropertiesContent::default();

    if let Some(subject) = subject {
        add_annotation_content(engine, subject, &mut content);
        content.owner_roots.push((TOOL_OWNER.to_owned(), TOOL_ROOT.to_owned()));
    }

    content
}

pub fn annotation_panel_shown(
    engine: &dyn SnapshotReads,
    subject: Option<AnnotationSubject>,
    space_type: &str,
) -> AnnotationPanelShown {
    let unsettable = |shown: ShownValue| LiveProperty { value: shown, control: None, settable: false, arrives: None };
    let paths = subject.map(AnnotationSubject::setting_paths).unwrap_or_default();

    let mut live: HashMap<String, LiveProperty> =
        paths.into_iter().map(|path| (path.clone(), live_property_of(engine, &path))).collect();

    live.extend(annotation_poll_reads(engine, subject).map(|(path, shown)| (path.to_owned(), unsettable(shown))));
    live.insert(SPACE_TYPE_READ.to_owned(), unsettable(ShownValue::Choice(space_type.to_owned())));

    AnnotationPanelShown {
        content: side_panel_annotation_content(engine, subject),
        live,
        canvas: AnnotationCanvasShown::of(engine, subject),
    }
}
