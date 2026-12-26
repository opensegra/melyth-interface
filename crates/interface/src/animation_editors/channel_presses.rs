use crate::hit_path::region_event::{LogicalPointerButton, RegionReply};
use melyth_interface_draw::point_rect::RegionPoint;

use crate::animation_editors::animation_command::AnimationEditorCommand;
use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::animation_editors_region::AnimationEditorsRegion;
use crate::animation_editors::animation_snapshot::ChannelLine;
use crate::animation_editors::canvas_gesture::{BoxArea, CanvasGesture};
use crate::animation_editors::canvas_gestures::commands_of;
use crate::animation_editors::editor_geometry::EditorGeometry;

#[derive(Clone, Copy, Default)]
struct ChannelClickMode {
    extend: bool,
    extend_range: bool,
    children_only: bool,
}

fn channel_click(line: &ChannelLine, mode: ChannelClickMode) -> AnimationEditorCommand {
    AnimationEditorCommand::ClickChannel {
        channel: line.key.clone(),
        extend: mode.extend,
        extend_range: mode.extend_range,
        children_only: mode.children_only,
    }
}

impl AnimationEditorsRegion {
    fn channel_line_at(&self, point: RegionPoint, geometry: &EditorGeometry) -> Option<&ChannelLine> {
        let row = geometry.row_at(point.y, self.channel_scroll_points)?;

        self.snapshot.channels.get(row)
    }

    pub fn press_channel(&mut self, point: RegionPoint, geometry: &EditorGeometry, clicks: u8) -> RegionReply {
        let shift = self.modifiers.shift;
        let held_control = self.modifiers.control || self.modifiers.command;
        let in_nla = self.editor == AnimationEditorKind::NonlinearAnimation;
        let line = self.channel_line_at(point, geometry).cloned();

        if clicks >= 2
            && !held_control
            && let Some(line) = &line
        {
            if !shift && line.editable_name.is_some() {
                return self.start_rename(point, geometry);
            }

            let command = AnimationEditorCommand::SelectChannelKeys { channel: line.key.clone(), extend: shift };

            return commands_of(vec![command]);
        }

        let mode = ChannelClickMode {
            extend: if in_nla { shift || held_control } else { held_control && !shift },
            extend_range: !in_nla && shift && !held_control,
            children_only: shift && held_control,
        };
        let click = line.map(|line| channel_click(&line, mode));

        if shift && held_control {
            return commands_of(click.into_iter().collect());
        }

        let on_press = (!shift && !held_control) || (in_nla && shift);
        let (immediate, on_release) = if on_press { (click, None) } else { (None, click) };

        self.gesture = Some(CanvasGesture::Box {
            area: BoxArea::Channels,
            start: point,
            current: point,
            extend: shift || held_control,
            deselect: held_control,
            click: on_release,
        });

        commands_of(immediate.into_iter().collect())
    }

    pub fn channel_box_command(
        &self,
        geometry: &EditorGeometry,
        corners: [RegionPoint; 2],
        extend: bool,
        deselect: bool,
    ) -> AnimationEditorCommand {
        let top = corners[0].y.min(corners[1].y);
        let bottom = corners[0].y.max(corners[1].y);
        let is_crossed = |row: usize| {
            let row_top = geometry.row_top(row, self.channel_scroll_points);

            row_top <= bottom && row_top + geometry.row_step_points >= top
        };
        let rows = self.snapshot.channels.iter().enumerate();
        let channels = rows.filter(|(row, _)| is_crossed(*row)).map(|(_, line)| line.key.clone()).collect();

        AnimationEditorCommand::BoxSelectChannels { channels, extend, deselect }
    }

    pub fn press_armed_box(
        &mut self,
        point: RegionPoint,
        button: LogicalPointerButton,
        geometry: &EditorGeometry,
    ) -> RegionReply {
        self.box_armed = false;

        let area = if geometry.channel_list.contains(point) {
            BoxArea::Channels
        } else if geometry.marker_band.is_some_and(|band| band.contains(point)) {
            BoxArea::Markers
        } else if geometry.in_canvas_body(point) && self.polls_key_selection() {
            BoxArea::Canvas
        } else {
            return RegionReply::default();
        };

        if button != LogicalPointerButton::Primary {
            return RegionReply::default();
        }

        let deselect = self.modifiers.shift;

        self.gesture = Some(CanvasGesture::Box {
            area,
            start: point,
            current: point,
            extend: deselect || area == BoxArea::Channels,
            deselect,
            click: None,
        });

        RegionReply { redraw: true, ..RegionReply::default() }
    }
}
