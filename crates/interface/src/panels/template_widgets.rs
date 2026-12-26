use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

use crate::fields::panel_field::PanelField;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::operations::row_operation::{PanelTemplate, RampEdit};
use crate::panels::brush_texture_template::brush_texture_rows;
use crate::panels::keymap_rows::{keymap_line_rows, keymap_preset_rows, keymap_setting_rows};
use crate::panels::matrix_rows::matrix_rows;
use crate::panels::palette_rows::palette_template_rows;
use crate::panels::panel_row::PanelRow;
use crate::panels::physics_add_grid::{physics_add_grid, rigid_body_world_button};
use crate::panels::properties_content::{CurveContent, PropertiesContent};
use crate::panels::studio_light_rows::studio_light_rows;
use crate::panels::template_texts::{TemplateText, template_pairs, template_text};
use melyth_interface_draw::layout_tree::RampStop;

const PREVIEW_HEIGHT_POINTS: f32 = 200.0;
const ICON_TEMPLATE_POINTS: f32 = 100.0;
const BRUSH_CARD_POINTS: f32 = 136.0;
const TRACK_PREVIEW_POINTS: f32 = 120.0;

pub const IMAGE_INFORMATION: &str = "image_information";
pub const REGISTRATION_ERRORS: &str = "node_operator_registration_errors";
pub const SPLINE_MESSAGES: &str = "spline_messages";
const ERROR_ICON: &str = "ERROR";
const INFORMATION_ICON: &str = "INFO";
pub const BEVEL_PROFILE_CURVE: &str = "bevel_profile";

pub fn texture_user_path() -> &'static str {
    template_text(TemplateText::TextureUserPath)
}

pub fn ramp_position_suffix() -> &'static str {
    template_text(TemplateText::RampPositionSuffix)
}

pub fn ramp_colour_suffix() -> &'static str {
    template_text(TemplateText::RampColourSuffix)
}

pub fn brush_card_key() -> &'static str {
    template_text(TemplateText::BrushCardKey)
}

pub fn header_preset_nodes(operation: PressedOperation, title: &str) -> Vec<PanelRow> {
    vec![PanelRow::Separator, icon_only_operator(operation, title, template_text(TemplateText::PresetIcon))]
}

pub fn icon_only_operator(operation: PressedOperation, title: &str, icon: &str) -> PanelRow {
    PanelRow::Tooltip {
        text: title.to_owned(),
        children: vec![PanelRow::Operator {
            operation,
            label: String::new(),
            icon: Some(icon.to_owned()),
            enabled: true,
        }],
    }
}

pub struct TemplateSite<'site> {
    pub template: PanelTemplate,
    pub panel_id: &'site str,
    pub previous_identifier: Option<&'site str>,
    pub family: &'site str,
}

pub fn curve_key_of(site: &TemplateSite<'_>) -> Option<&'static str> {
    let by_panel = template_pairs(TemplateText::CurvePanels).find(|(panel, _)| *panel == site.panel_id);
    let by_field = || {
        let previous = site.previous_identifier?;

        template_pairs(TemplateText::CurveFields).find(|(field, _)| *field == previous)
    };

    by_panel.or_else(by_field).map(|(_, curve)| curve)
}

pub fn curve_node(curve: &CurveContent) -> PanelRow {
    PanelRow::CurveMapping {
        control_id: curve.control_id.clone(),
        curves: curve.curves.clone(),
        active_curve: curve.active_curve,
        view: curve.view,
        enabled: true,
    }
}

pub fn template_widget_nodes(site: &TemplateSite<'_>, content: &PropertiesContent) -> Option<Vec<PanelRow>> {
    match site.template {
        PanelTemplate::Preview => {
            let picture = content.picture_of(site.family)?;

            Some(vec![PanelRow::Picture { picture, height_points: PREVIEW_HEIGHT_POINTS }])
        }
        PanelTemplate::Icon => {
            let key = template_text(TemplateText::AssetIconKey);
            let picture = content
                .picture_of(key)
                .map(|picture| PanelRow::Picture { picture, height_points: ICON_TEMPLATE_POINTS });
            let icon = || {
                content
                    .computed_text_of(key)
                    .map(|icon| PanelRow::Label { text: String::new(), icon: Some(icon.to_owned()) })
            };

            Some(vec![picture.or_else(icon)?])
        }
        PanelTemplate::ColorRamp => {
            let ramp = content.ramp_of(site.family)?;

            Some(ramp_nodes(&ramp.control_id, ramp.stops.clone(), ramp.active))
        }
        PanelTemplate::CurveMapping => Some(vec![curve_node(content.curve_of(curve_key_of(site)?)?)]),
        PanelTemplate::Curveprofile => Some(vec![curve_node(content.curve_of(BEVEL_PROFILE_CURVE)?)]),
        PanelTemplate::Metadata => Some(metadata_nodes(&content.picture_metadata)),
        PanelTemplate::Track => {
            let preview = content.picture_of(template_text(TemplateText::TrackPreviewKey));
            let shown = preview.map(|picture| PanelRow::Picture { picture, height_points: TRACK_PREVIEW_POINTS });

            Some(shown.into_iter().collect())
        }
        PanelTemplate::MovieclipInformation => {
            Some(information_nodes(template_text(TemplateText::ClipInformationKey), content))
        }
        PanelTemplate::NodeOperatorRegistrationErrors => Some(registration_error_nodes(content)),
        PanelTemplate::SplineMessages => Some(spline_message_nodes(content)),
        PanelTemplate::ImageInformation => Some(information_nodes(IMAGE_INFORMATION, content)),
        PanelTemplate::TextureUser => Some(texture_user_nodes(content)),
        PanelTemplate::Palette => Some(palette_template_rows(content.palette)),
        PanelTemplate::KeymapLines => Some(keymap_line_rows(content.keymap.as_ref())),
        PanelTemplate::KeymapPresets => Some(keymap_preset_rows(content.keymap.as_ref())),
        PanelTemplate::KeymapSettings => Some(keymap_setting_rows(content.keymap.as_ref())),
        PanelTemplate::StudioLights => Some(studio_light_rows(site.panel_id, &content.studio_lights)),
        PanelTemplate::IdPreview => Some(brush_texture_rows(site.panel_id, content)),
        PanelTemplate::PhysicsButtons => physics_add_grid(content),
        PanelTemplate::RigidBodyWorld => rigid_body_world_button(content),
        PanelTemplate::Matrix => Some(vec![matrix_rows(content.parent_inverse.as_ref()?)]),
        PanelTemplate::AssetShelfPopover | PanelTemplate::ActiveToolName => {
            let (picture, text, icon) = computed_label_of(site.template, content);
            let label = text.map(|text| PanelRow::Label { text, icon });
            let picture = picture.map(|picture| PanelRow::Picture { picture, height_points: BRUSH_CARD_POINTS });

            Some(picture.into_iter().chain(label).collect())
        }
        _ => None,
    }
}

fn metadata_nodes(fields: &[(String, String)]) -> Vec<PanelRow> {
    let labelled = |text: &String| PanelRow::Label { text: text.clone(), icon: None };

    fields
        .iter()
        .map(|(name, text)| PanelRow::Row { children: vec![labelled(name), labelled(text)], aligned: false })
        .collect()
}

fn registration_error_nodes(content: &PropertiesContent) -> Vec<PanelRow> {
    content
        .computed_texts
        .iter()
        .filter(|(found, _)| found == REGISTRATION_ERRORS)
        .map(|(_, text)| PanelRow::Label { text: text.clone(), icon: Some(ERROR_ICON.to_owned()) })
        .collect()
}

fn spline_message_nodes(content: &PropertiesContent) -> Vec<PanelRow> {
    let messages: Vec<PanelRow> = content
        .computed_texts
        .iter()
        .filter(|(found, _)| found == SPLINE_MESSAGES)
        .map(|(_, text)| PanelRow::Label { text: text.clone(), icon: Some(INFORMATION_ICON.to_owned()) })
        .collect();

    if messages.is_empty() {
        return messages;
    }

    std::iter::once(PanelRow::Separator).chain(messages).collect()
}

fn information_nodes(key: &str, content: &PropertiesContent) -> Vec<PanelRow> {
    content
        .computed_texts
        .iter()
        .filter(|(found, _)| found == key)
        .map(|(_, text)| PanelRow::Label { text: text.clone(), icon: None })
        .collect()
}

fn computed_label_of(
    template: PanelTemplate,
    content: &PropertiesContent,
) -> (Option<u64>, Option<String>, Option<String>) {
    if template != PanelTemplate::ActiveToolName {
        let key = brush_card_key();

        return (content.picture_of(key), content.computed_text_of(key).map(str::to_owned), None);
    }

    let spacing = template_text(TemplateText::ActiveToolIconSpacing);
    let name =
        content.computed_text_of(template_text(TemplateText::ActiveToolNameKey)).map(|name| format!("{spacing}{name}"));
    let icon = content
        .computed_text_of(template_text(TemplateText::ActiveToolIconKey))
        .filter(|icon| !icon.is_empty())
        .map(str::to_owned);

    (None, name, icon)
}

pub fn with_active_tool_texts(content: &mut PropertiesContent, name: &str, icon: &str) {
    content.computed_texts.push((template_text(TemplateText::ActiveToolNameKey).to_owned(), name.to_owned()));
    content.computed_texts.push((template_text(TemplateText::ActiveToolIconKey).to_owned(), icon.to_owned()));
}

pub fn ramp_nodes(control_id: &str, stops: Vec<RampStop>, active: Option<usize>) -> Vec<PanelRow> {
    let operator = |edit: RampEdit, icon: TemplateText, label: TemplateText| PanelRow::Operator {
        operation: PressedOperation::RampStop { ramp: control_id.to_owned(), edit },
        label: template_text(label).to_owned(),
        icon: Some(template_text(icon).to_owned()),
        enabled: true,
    };
    let has_active = active.is_some();

    vec![
        PanelRow::Row {
            children: vec![
                operator(RampEdit::AddStop, TemplateText::RampAddIcon, TemplateText::RampAddLabel),
                operator(RampEdit::RemoveStop, TemplateText::RampRemoveIcon, TemplateText::RampRemoveLabel),
            ],
            aligned: true,
        },
        PanelRow::ColourRamp { control_id: control_id.to_owned(), stops, active, enabled: true },
        PanelRow::Row {
            children: vec![
                PanelRow::Property {
                    field: PanelField::of(format!("{control_id}{}", ramp_position_suffix())),
                    label: template_text(TemplateText::RampPositionLabel).to_owned(),
                    control: PropertyControl::Slider { minimum: 0.0, maximum: 1.0, precision: 3, unit: None },
                    icon: None,
                    enabled: has_active,
                },
                PanelRow::Property {
                    field: PanelField::of(format!("{control_id}{}", ramp_colour_suffix())),
                    label: String::new(),
                    control: PropertyControl::Colour { has_alpha: true },
                    icon: None,
                    enabled: has_active,
                },
            ],
            aligned: false,
        },
    ]
}

fn texture_user_nodes(content: &PropertiesContent) -> Vec<PanelRow> {
    let options: Vec<ChoiceOption> = content
        .texture_users
        .iter()
        .map(|(title, path)| ChoiceOption {
            identifier: path.clone(),
            label: title.clone(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect();
    let has_users = !options.is_empty();
    let chooser = PanelRow::Property {
        field: PanelField::of(texture_user_path().to_owned()),
        label: if has_users { String::new() } else { template_text(TemplateText::NoTextureUsers).to_owned() },
        control: PropertyControl::Choice { options, expanded: false },
        icon: None,
        enabled: has_users,
    };
    let Some(user_path) = content.chosen_texture_user.clone() else { return vec![chooser] };

    vec![
        chooser,
        PanelRow::Property {
            field: PanelField::of(user_path),
            label: template_text(TemplateText::TextureLabel).to_owned(),
            control: PropertyControl::Text,
            icon: None,
            enabled: true,
        },
    ]
}

#[cfg(test)]
mod tests {
    use melyth_foundation::interface_draw_list::rgba::Rgba;
    use melyth_interface_draw::layout_tree::RampStop;

    use super::*;
    use crate::panels::properties_content::{CurveContent, RampContent};

    fn site<'site>(template: PanelTemplate, panel_id: &'site str, previous: Option<&'site str>) -> TemplateSite<'site> {
        TemplateSite { template, panel_id, previous_identifier: previous, family: "tool" }
    }

    #[test]
    fn brush_curves_follow_their_panel_or_the_row_before() {
        assert_eq!(
            curve_key_of(&site(PanelTemplate::CurveMapping, "VIEW3D_PT_tools_brush_falloff", None)),
            Some("distance_falloff")
        );
        assert_eq!(
            curve_key_of(&site(PanelTemplate::CurveMapping, "VIEW3D_PT_tools_brush_settings", Some("blend"))),
            Some("size")
        );
        assert_eq!(curve_key_of(&site(PanelTemplate::CurveMapping, "VIEW3D_PT_tools_brush_settings", None)), None);
    }

    #[test]
    fn the_metadata_template_lists_one_row_per_field_with_its_name_and_text() {
        let content = PropertiesContent {
            picture_metadata: vec![
                ("Frame".to_owned(), "001".to_owned()),
                ("Hostname".to_owned(), "studio".to_owned()),
            ],
            ..PropertiesContent::default()
        };
        let label = |text: &str| PanelRow::Label { text: text.to_owned(), icon: None };
        let row = |name: &str, text: &str| PanelRow::Row { children: vec![label(name), label(text)], aligned: false };
        let site = site(PanelTemplate::Metadata, "CLIP_PT_metadata", None);

        assert_eq!(template_widget_nodes(&site, &content), Some(vec![row("Frame", "001"), row("Hostname", "studio")]));
        assert_eq!(template_widget_nodes(&site, &PropertiesContent::default()), Some(Vec::new()));
    }

    #[test]
    fn the_clip_templates_show_the_preview_and_one_label_per_line() {
        let line = |text: &str| ("movieclip_information".to_owned(), text.to_owned());
        let content = PropertiesContent {
            pictures: vec![("track_preview".to_owned(), 7)],
            computed_texts: vec![line("640 x 360"), line("Frame: 3 / 20")],
            ..PropertiesContent::default()
        };
        let label = |text: &str| PanelRow::Label { text: text.to_owned(), icon: None };
        let information = site(PanelTemplate::MovieclipInformation, "CLIP_PT_footage", None);
        let track = site(PanelTemplate::Track, "CLIP_PT_track", None);

        assert_eq!(
            template_widget_nodes(&information, &content),
            Some(vec![label("640 x 360"), label("Frame: 3 / 20")])
        );
        assert_eq!(
            template_widget_nodes(&track, &content),
            Some(vec![PanelRow::Picture { picture: 7, height_points: TRACK_PREVIEW_POINTS }])
        );
        assert_eq!(template_widget_nodes(&track, &PropertiesContent::default()), Some(Vec::new()));
    }

    #[test]
    fn a_ramp_and_a_curve_expand_into_their_widgets() {
        let content = PropertiesContent {
            ramps: vec![(
                "tool".to_owned(),
                RampContent {
                    control_id: "colour_ramp.paint_brush".to_owned(),
                    stops: vec![RampStop { position: 0.0, colour: Rgba::new(0.0, 0.0, 0.0, 1.0) }],
                    active: Some(0),
                    ..RampContent::default()
                },
            )],
            curves: vec![(
                "distance_falloff".to_owned(),
                CurveContent {
                    control_id: "curve_mapping.paint_brush.distance_falloff".to_owned(),
                    ..CurveContent::default()
                },
            )],
            ..PropertiesContent::default()
        };
        let ramp = template_widget_nodes(&site(PanelTemplate::ColorRamp, "any", None), &content);
        let curve =
            template_widget_nodes(&site(PanelTemplate::CurveMapping, "VIEW3D_PT_tools_brush_falloff", None), &content);

        assert!(ramp.is_some_and(|nodes| nodes.iter().any(|node| matches!(node, PanelRow::ColourRamp { .. }))));
        assert!(curve.is_some_and(|nodes| matches!(nodes.first(), Some(PanelRow::CurveMapping { .. }))));
    }
}
