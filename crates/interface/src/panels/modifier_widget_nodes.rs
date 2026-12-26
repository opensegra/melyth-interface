use melyth_interface_draw::layout_tree::PropertyControl;

use crate::fields::panel_field::PanelField;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::list_box_node::list_node;
use crate::panels::modifier_command::ModifierCommand;
use crate::panels::modifier_widget_keys::{
    CACHE_FILE_KEY, CACHE_FILE_OPEN, CACHE_FILE_RELOAD, CACHE_FILE_UNLINK, CACHE_LAYER_ADD, CACHE_LAYER_MOVE,
    CACHE_LAYER_REMOVE, CACHE_LAYERS_KEY, PROJECTORS_KEY, STACK_FIELD, modifier_ramp_key, stack_widget_key,
};
use crate::panels::panel_row::PanelRow;
use crate::panels::properties_content::{PropertiesContent, StackKind};
use crate::panels::property_definitions::property_definition;
use crate::panels::template_texts::{TemplateText, template_text, template_words};
use crate::panels::template_widgets::ramp_nodes;

const CACHE_ROOT_MARK: char = '@';
const PATH_SEPARATOR: char = '.';

pub struct ModifierWidgetSite<'site> {
    pub root: &'site str,
    pub stack: StackKind,
    pub index: usize,
    pub content: &'site PropertiesContent,
}

impl ModifierWidgetSite<'_> {
    fn key(&self, name: &str) -> String {
        stack_widget_key(self.stack, self.index, name)
    }

    pub fn curve_node(&self, name: &str) -> Option<PanelRow> {
        let curve = self.content.curve_of(&self.key(name))?;

        Some(PanelRow::CurveMapping {
            control_id: curve.control_id.clone(),
            curves: curve.curves.clone(),
            active_curve: curve.active_curve,
            view: curve.view,
            enabled: true,
        })
    }

    pub fn ramp_node(&self, name: &str) -> Option<PanelRow> {
        let ramp = self.content.ramp_of(&modifier_ramp_key(self.root, name))?;
        let children = ramp_nodes(&ramp.control_id, ramp.stops.clone(), ramp.active);

        Some(PanelRow::Column { children, aligned: false, heading: None })
    }

    pub fn computed_node(&self, name: &str, icon: &str) -> Option<PanelRow> {
        let text = self.content.computed_text_of(&self.key(name))?;

        Some(PanelRow::Label { text: text.to_owned(), icon: (!icon.is_empty()).then(|| icon.to_owned()) })
    }

    pub fn projector_nodes(&self) -> Option<PanelRow> {
        let projectors = self.content.list(&self.key(PROJECTORS_KEY))?;
        let definition = property_definition(template_text(TemplateText::ProjectorDefinition));
        let control = definition.map_or(PropertyControl::Text, |found| found.control.clone());
        let children = (0..projectors.rows.len())
            .map(|place| PanelRow::Property {
                field: PanelField::of(format!("{}{PATH_SEPARATOR}{}", self.root, projector_field(place))),
                label: String::new(),
                control: control.clone(),
                icon: None,
                enabled: true,
            })
            .collect();

        Some(PanelRow::Column { children, aligned: true, heading: None })
    }

    fn cache_root(&self) -> Option<&str> {
        self.content.panel_root_of(&self.key(CACHE_FILE_KEY))
    }

    fn command(&self, action: &str, icon: TemplateText, extras: &[(&str, &str)]) -> PanelRow {
        let stack = [(STACK_FIELD, self.stack.id())];
        let command = ModifierCommand {
            action: action.to_owned(),
            index: self.index,
            fields: stack.iter().chain(extras).map(|(key, shown)| ((*key).to_owned(), (*shown).to_owned())).collect(),
            part_only: false,
        };

        PanelRow::Operator {
            operation: PressedOperation::Modifier(command),
            label: String::new(),
            icon: Some(template_text(icon).to_owned()),
            enabled: true,
        }
    }

    fn file_open(&self, kind: &str, label: &str) -> PanelRow {
        let icon = template_text(match kind == CACHE_LAYER_ADD {
            true => TemplateText::DataBlockNewIcon,
            false => TemplateText::CacheFileBrowserIcon,
        });

        PanelRow::Operator {
            operation: PressedOperation::FileOpen { kind: kind.to_owned(), stack: self.stack, index: self.index },
            label: label.to_owned(),
            icon: Some(icon.to_owned()),
            enabled: true,
        }
    }

    fn is_constraint(&self) -> bool {
        matches!(self.stack, StackKind::ObjectConstraint | StackKind::BoneConstraint)
    }

    pub fn cache_file_nodes(&self) -> PanelRow {
        let pointer_owner = template_text(match self.is_constraint() {
            true => TemplateText::CacheConstraintOwner,
            false => TemplateText::CacheModifierOwner,
        });
        let Some(cache_root) = self.cache_root() else {
            return PanelRow::Row {
                children: vec![
                    cache_property(self.root, pointer_owner, CACHE_FILE_KEY, None),
                    self.file_open(CACHE_FILE_OPEN, template_text(TemplateText::CacheOpenLabel)),
                ],
                aligned: true,
            };
        };

        let id_owner = template_text(TemplateText::CacheIdOwner);
        let name_field = template_text(TemplateText::DataBlockNameWord);
        let file_owner = template_text(TemplateText::CacheFileOwner);
        let fake_user_field = template_text(TemplateText::DataBlockFakeUserField);
        let chooser = PanelRow::Row {
            children: vec![
                cache_property(cache_root, id_owner, name_field, Some(template_text(TemplateText::CacheFileLabel))),
                PanelRow::Property {
                    field: PanelField::of(format!("{cache_root}{PATH_SEPARATOR}{fake_user_field}")),
                    label: String::new(),
                    control: PropertyControl::Toggle,
                    icon: Some(template_text(TemplateText::DataBlockFakeUserIcon).to_owned()),
                    enabled: true,
                },
                self.file_open(CACHE_FILE_OPEN, ""),
                self.command(CACHE_FILE_UNLINK, TemplateText::DataBlockUnlinkIcon, &[]),
            ],
            aligned: true,
        };
        let file = PanelRow::Row {
            children: vec![
                cache_property(cache_root, file_owner, template_text(TemplateText::CacheFilepathField), None),
                self.command(CACHE_FILE_RELOAD, TemplateText::CacheRefreshIcon, &[]),
            ],
            aligned: true,
        };

        let mut children = vec![chooser, file];

        if self.is_constraint() {
            let label = template_text(TemplateText::CacheScaleLabel);

            children.push(cache_property(
                cache_root,
                file_owner,
                template_text(TemplateText::CacheScaleField),
                Some(label),
            ));
        }

        PanelRow::Column { children, aligned: false, heading: None }
    }

    pub fn cache_time_nodes(&self) -> Option<PanelRow> {
        let cache_root = self.cache_root()?;
        let rooted = |condition: TemplateText| {
            template_text(condition).replace(CACHE_ROOT_MARK, &format!("{cache_root}{PATH_SEPARATOR}"))
        };
        let owner = template_text(TemplateText::CacheFileOwner);
        let field = |identifier: TemplateText, label: Option<&str>| {
            cache_property(cache_root, owner, template_text(identifier), label)
        };
        let override_row = PanelRow::Row {
            children: vec![
                PanelRow::Label { text: template_text(TemplateText::CacheOverrideFrameLabel).to_owned(), icon: None },
                field(TemplateText::CacheOverrideFrameField, Some("")),
                PanelRow::ActiveWhen {
                    condition: rooted(TemplateText::CacheOverrideCondition).into(),
                    children: vec![field(TemplateText::CacheFrameField, Some(""))],
                },
            ],
            aligned: true,
        };

        Some(PanelRow::Column {
            children: vec![
                field(TemplateText::CacheSequenceField, None),
                override_row,
                PanelRow::ActiveWhen {
                    condition: rooted(TemplateText::CacheSequenceCondition).into(),
                    children: vec![field(TemplateText::CacheFrameOffsetField, None)],
                },
            ],
            aligned: false,
            heading: None,
        })
    }

    pub fn cache_velocity_nodes(&self) -> Option<PanelRow> {
        let cache_root = self.cache_root()?;

        let owner = template_text(TemplateText::CacheFileOwner);
        let children = template_words(TemplateText::CacheVelocityFields)
            .map(|identifier| cache_property(cache_root, owner, identifier, None))
            .collect();

        Some(PanelRow::Column { children, aligned: false, heading: None })
    }

    pub fn cache_layer_nodes(&self) -> Option<PanelRow> {
        self.cache_root()?;

        let list_id = self.key(CACHE_LAYERS_KEY);
        let list = self.content.list(&list_id);
        let remove = self.command(CACHE_LAYER_REMOVE, TemplateText::CacheLayerRemoveIcon, &[]);
        let mut buttons = vec![self.file_open(CACHE_LAYER_ADD, ""), remove];

        if list.is_some_and(|found| found.rows.len() > 1) {
            buttons.push(PanelRow::Separator);

            let direction = template_text(TemplateText::CacheDirectionField);
            let up = [(direction, template_text(TemplateText::CacheDirectionUp))];
            let down = [(direction, template_text(TemplateText::CacheDirectionDown))];

            buttons.push(self.command(CACHE_LAYER_MOVE, TemplateText::CacheLayerUpIcon, &up));
            buttons.push(self.command(CACHE_LAYER_MOVE, TemplateText::CacheLayerDownIcon, &down));
        }

        Some(PanelRow::Split {
            factor: 0.85,
            children: vec![
                list_node(&list_id, template_text(TemplateText::CacheLayersTitle), list, 0),
                PanelRow::Column { children: buttons, aligned: true, heading: None },
            ],
        })
    }
}

fn projector_field(place: usize) -> String {
    template_text(TemplateText::ProjectorField).replace("{place}", &place.to_string())
}

fn cache_property(root: &str, owner: &str, identifier: &str, label: Option<&str>) -> PanelRow {
    let definition = property_definition(&format!("{owner}.{identifier}"));

    PanelRow::Property {
        field: PanelField::of(format!("{root}.{identifier}")),
        label: label.map_or_else(
            || definition.map_or_else(|| identifier.to_owned(), |found| found.name.clone()),
            str::to_owned,
        ),
        control: definition.map_or(PropertyControl::Text, |found| found.control.clone()),
        icon: None,
        enabled: true,
    }
}
