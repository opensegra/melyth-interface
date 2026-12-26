use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::{ChoicePart, OperatorChoice};

use crate::operations::row_operation::PanelTemplate;
use crate::panels::panel_row::PanelRow;
use crate::panels::panel_tables::panel_of_tab;
use crate::panels::properties_content::PropertiesContent;
use crate::panels::repeated_rows::{CAMERA_BACKGROUND_PANEL, choose_operators};

const FORM_FAMILY: &str = "form";
const IMAGE_OWNER: &str = "Image";
const IMAGE_USER_OWNER: &str = "ImageUser";
const IMAGE_OPERATORS: [OperatorId; 5] = [
    OperatorId::IMAGE_SAVE,
    OperatorId::IMAGE_RELOAD,
    OperatorId::IMAGE_PACK,
    OperatorId::IMAGE_UNPACK,
    OperatorId::IMAGE_FILE_BROWSE,
];

struct TemplateForm {
    panel_id: &'static str,
    template: PanelTemplate,
    form: &'static str,
    owner: &'static str,
}

const TEMPLATE_FORMS: [TemplateForm; 7] = [
    TemplateForm {
        panel_id: "TEXTURE_PT_image_settings",
        template: PanelTemplate::Image,
        form: "FORM_image",
        owner: "ImageTexture",
    },
    TemplateForm {
        panel_id: "DATA_PT_empty_image",
        template: PanelTemplate::Image,
        form: "FORM_image_compact",
        owner: IMAGE_OWNER,
    },
    TemplateForm {
        panel_id: CAMERA_BACKGROUND_PANEL,
        template: PanelTemplate::Image,
        form: "FORM_image_compact",
        owner: IMAGE_OWNER,
    },
    TemplateForm {
        panel_id: CAMERA_BACKGROUND_PANEL,
        template: PanelTemplate::ImageStereo3d,
        form: "FORM_stereo_format",
        owner: "Stereo3dFormat",
    },
    TemplateForm {
        panel_id: "RENDER_PT_output",
        template: PanelTemplate::ImageSettings,
        form: "FORM_image_settings",
        owner: "ImageFormatSettings",
    },
    TemplateForm {
        panel_id: "RENDER_PT_output_views",
        template: PanelTemplate::ImageViews,
        form: "FORM_image_views",
        owner: "ImageFormatSettings",
    },
    TemplateForm {
        panel_id: "RENDER_PT_output_color_management",
        template: PanelTemplate::ColormanagedViewSettings,
        form: "FORM_view_settings",
        owner: "ColorManagedViewSettings",
    },
];

fn text_choice(text: String) -> OperatorChoice {
    OperatorChoice::of_parts(vec![ChoicePart::Text(text)])
}

fn form_rows(found: &TemplateForm, family: &str, content: &PropertiesContent) -> Vec<PanelRow> {
    if content.root_of(family, found.owner).is_none() {
        return Vec::new();
    }

    let mut rows = panel_of_tab(FORM_FAMILY, found.form).map(|panel| panel.body.clone()).unwrap_or_default();
    let image = content.root_of(family, IMAGE_OWNER);
    let user = content.root_of(family, IMAGE_USER_OWNER);

    choose_operators(&mut rows, &|operator| {
        if operator == OperatorId::IMAGE_MATCH_MOVIE_LENGTH {
            return user.map(|root| text_choice(root.to_owned()));
        }

        image.filter(|_| IMAGE_OPERATORS.contains(&operator)).map(|root| text_choice(root.to_owned()))
    });

    rows
}

fn form_of(panel_id: &str, row: &PanelRow) -> Option<&'static TemplateForm> {
    let PanelRow::Operator { operation, .. } = row else { return None };
    let template = operation.template()?;

    TEMPLATE_FORMS.iter().find(|form| form.panel_id == panel_id && form.template == template)
}

fn replaced_rows(panel_id: &str, family: &str, rows: &[PanelRow], content: &PropertiesContent) -> Vec<PanelRow> {
    let within = |children: &[PanelRow]| replaced_rows(panel_id, family, children, content);
    let mut replaced = Vec::with_capacity(rows.len());

    for row in rows {
        if let Some(form) = form_of(panel_id, row) {
            replaced.extend(form_rows(form, family, content));

            continue;
        }

        replaced.push(match row {
            PanelRow::Row { children, aligned } => PanelRow::Row { children: within(children), aligned: *aligned },
            PanelRow::Column { children, aligned, heading } => {
                PanelRow::Column { children: within(children), aligned: *aligned, heading: heading.clone() }
            }
            PanelRow::Boxed { children } => PanelRow::Boxed { children: within(children) },
            PanelRow::Shown { condition, children } => {
                PanelRow::Shown { condition: condition.clone(), children: within(children) }
            }
            PanelRow::ActiveWhen { condition, children } => {
                PanelRow::ActiveWhen { condition: condition.clone(), children: within(children) }
            }
            PanelRow::EnabledWhen { condition, children } => {
                PanelRow::EnabledWhen { condition: condition.clone(), children: within(children) }
            }
            other => other.clone(),
        });
    }

    replaced
}

pub fn with_template_forms(
    panel_id: &str,
    family: &str,
    rows: Vec<PanelRow>,
    content: &PropertiesContent,
) -> Vec<PanelRow> {
    if TEMPLATE_FORMS.iter().all(|form| form.panel_id != panel_id) {
        return rows;
    }

    replaced_rows(panel_id, family, &rows, content)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::content_panels::panels_with_content;

    fn drawn(tab: &str, table: &str, panel_id: &str, roots: &[(&str, &str)]) -> String {
        let content = PropertiesContent {
            tables: vec![(tab.to_owned(), table.to_owned())].into(),
            owner_roots: roots.iter().map(|(owner, root)| ((*owner).to_owned(), (*root).to_owned())).collect(),
            ..PropertiesContent::default()
        };
        let panels = panels_with_content(tab, &content);

        format!("{:?}", panels.iter().find(|panel| panel.id == panel_id).map(|panel| &panel.body))
    }

    #[test]
    fn every_form_has_rows() {
        for form in &TEMPLATE_FORMS {
            let rows = panel_of_tab(FORM_FAMILY, form.form).map(|panel| panel.body.len());

            assert!(rows.is_some_and(|count| count > 0), "{}", form.form);
        }
    }

    #[test]
    fn an_empty_image_shows_the_settings_of_its_image() {
        let roots = [("data:Image", "images[\"Wall.png\"]"), ("data:ImageUser", "objects[\"Empty\"].image_user")];
        let drawn = drawn("data", "data.empty", "DATA_PT_empty_image", &roots);

        assert!(drawn.contains("images[\\\"Wall.png\\\"].source"));
        assert!(drawn.contains("objects[\\\"Empty\\\"].image_user.frame_start"));
        assert!(!drawn.contains("seam_margin"));
    }

    #[test]
    fn an_empty_without_an_image_shows_no_form() {
        assert!(!drawn("data", "data.empty", "DATA_PT_empty_image", &[]).contains("Color Space"));
    }

    #[test]
    fn the_output_panel_draws_the_format_settings() {
        let roots = [("output:ImageFormatSettings", "scene.render.image_settings")];
        let drawn = drawn("output", "output", "RENDER_PT_output", &roots);

        assert!(drawn.contains("scene.render.image_settings.file_format"));
        assert!(drawn.contains("scene.render.image_settings.tiff_codec"));
    }
}
