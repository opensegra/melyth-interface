use crate::screen::area_family::AreaFamily;
use crate::screen::notice_region::NoticeRegion;
use crate::screen::part_region::PartRegion;
use crate::screen::screen_area_tree::ScreenEditor;

impl PartRegion for NoticeRegion {
    part_region_identity!();
    part_region_laid_out!(NoticeRegion);

    fn family(&self) -> AreaFamily {
        AreaFamily::Notice
    }

    fn adopt_editor(&mut self, editor: &ScreenEditor) -> bool {
        editor.notice().is_some_and(|(title, lines)| self.adopt(title, lines))
    }
}
