macro_rules! part_region_identity {
    () => {
        fn box_clone(&self) -> Box<dyn $crate::screen::part_region::PartRegion> {
            Box::new(self.clone())
        }

        fn as_any(&self) -> &dyn std::any::Any {
            self
        }

        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
    };
}

macro_rules! part_region_laid_out {
    ($region:ty) => {
        fn respond(
            &mut self,
            event: &$crate::hit_path::region_event::RegionEvent,
        ) -> $crate::hit_path::region_event::RegionReply {
            <$region>::respond(self, event)
        }

        fn needs_paint(&self) -> bool {
            <$region>::needs_paint(self)
        }

        fn forget_painting(&mut self) {
            <$region>::forget_painting(self)
        }

        fn note_painted(&mut self) {
            <$region>::note_painted(self)
        }

        fn reads_of(
            &self,
            region: $crate::layout::region_frame::RegionType,
        ) -> Vec<melyth_action_values::data_keys::DataKey> {
            <$region>::reads_of(self, region)
        }

        fn append_translated_items(
            &mut self,
            target: &mut Vec<::melyth_interface_draw::draw_list::DrawItem>,
            view: &$crate::layout::region_view::RegionView,
            content: ::melyth_interface_draw::point_rect::PointRect,
            atlas: &mut $crate::glyph_atlas::text_measure::TextMeasure,
        ) -> Vec<$crate::hit_path::hit_list::HitTarget> {
            let laid = <$region>::laid_out(self, view, atlas);

            $crate::screen::part_region::append_laid_out(target, laid, content)
        }
    };
}

pub mod animation_part;
pub mod data_browser_parts;
pub mod image_part;
pub mod media_part;
pub mod node_editor_part;
pub mod notice_part;
pub mod outliner_part;
pub mod preferences_part;
pub mod properties_part;
pub mod reference_part;
pub mod text_parts;
pub mod timeline_part;
pub mod viewport_part;
pub mod window_bar_parts;
