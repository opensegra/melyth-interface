use crate::ffi_view::view::view_core::View;

impl View {
    pub fn tag_redraw(&mut self) {
        if self.tagged_redraw {
            return;
        }

        self.tagged_redraw = true;
        self.redraw_tags += 1;
    }

    pub fn redraw_tags(&self) -> u64 {
        self.redraw_tags
    }
}
