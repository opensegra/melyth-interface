use crate::hit_path::region_event::{RegionCommand, RegionEvent, RegionReply};
use crate::interface_widgets::hit_lookup::find_enabled_target_at;
use crate::interface_widgets::text_editing::{TextKeyOutcome, apply_text_key, begin_text_editing, insert_typed_text};
use melyth_interface_draw::point_rect::RegionPoint;

use crate::image_editor::engine_request::ImageEditorCommand;
use crate::image_editor::image_editor_controls::SLOT_RENAME;
use crate::image_editor::image_editor_region::ImageEditorRegion;
use melyth_actions::interface::InterfaceAction;
use melyth_foundation::names::name_words::words_after;
use melyth_actions::operator_ids::Action;

const DOUBLE_CLICK: u8 = 2;

impl ImageEditorRegion {
    pub fn start_slot_rename(&mut self, point: RegionPoint, clicks: u8) -> Option<RegionReply> {
        if clicks < DOUBLE_CLICK {
            return None;
        }

        let target = find_enabled_target_at(&self.laid_out.hits, point)?;
        let index =
            words_after(&target.control_id, &["image_editor", "render_slots", "row"], '.')?.parse::<usize>().ok()?;
        let name = self.snapshot.render_slots.slots.get(index)?.name.clone();

        self.slot_rename = Some((index, begin_text_editing(name)));
        self.forget_layout();

        Some(RegionReply {
            redraw: true,
            commands: vec![RegionCommand::StartTextEditing { control_id: SLOT_RENAME.to_owned() }],
            ..RegionReply::default()
        })
    }

    pub fn finish_slot_rename(&mut self, commits: bool) -> Vec<RegionCommand> {
        let Some((index, editing)) = self.slot_rename.take() else { return Vec::new() };

        self.forget_layout();

        let name = editing.text.trim();
        let unchanged = self.snapshot.render_slots.slots.get(index).is_none_or(|slot| slot.name == name);
        let mut commands = vec![RegionCommand::EndTextEditing];

        if commits && !unchanged && !name.is_empty() {
            let renamed = InterfaceAction::SetRenderSlot { index, name: Some(name.to_owned()) };

            commands.push(RegionCommand::RunOperator {
                operation: ImageEditorCommand::Apply(Box::new(Action::Interface(renamed))).into(),
            });
        }

        commands
    }

    pub fn respond_while_renaming(&mut self, event: &RegionEvent) -> Option<RegionReply> {
        let (_, editing) = self.slot_rename.as_mut()?;
        let commands = match event {
            RegionEvent::KeyPressed { key, modifiers } => match apply_text_key(editing, key, *modifiers) {
                TextKeyOutcome::Committed => self.finish_slot_rename(true),
                TextKeyOutcome::Cancelled => self.finish_slot_rename(false),
                TextKeyOutcome::Edited | TextKeyOutcome::Ignored => Vec::new(),
            },
            RegionEvent::TextTyped { text } => {
                insert_typed_text(editing, text);
                Vec::new()
            }
            RegionEvent::PointerPressed { .. } => {
                let commands = self.finish_slot_rename(true);
                let mut reply = self.respond_to_event(event);

                reply.commands.splice(0..0, commands);

                return Some(reply);
            }
            _ => return None,
        };

        self.forget_layout();

        Some(RegionReply { redraw: true, commands, ..RegionReply::default() })
    }
}
