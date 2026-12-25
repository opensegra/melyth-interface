use super::*;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::heap_tally::{heap_in_use_bytes, heap_peak_bytes};
use melyth_interface::app_windows::system_report_words::{
    HeapReportParts, heap_statistics_report, unused_editor_settings_report,
};
use melyth_interface::text_editors::info_log::InfoReportKind;

impl InterfaceSession {
    pub(super) fn ran_system_menu(&mut self, operation: &PressedOperation) -> Option<bool> {
        let report = match operation.operator()? {
            OperatorId::WM_MEMORY_STATISTICS => self.memory_report(),
            OperatorId::SCREEN_SPACEDATA_CLEANUP => {
                unused_editor_settings_report(self.forgotten_unshown_settings() as u64)
            }
            _ => return None,
        };

        self.entry.hosts.info_log.record(InfoReportKind::Info, &report);
        self.refreshed_areas();

        Some(true)
    }

    fn memory_report(&mut self) -> String {
        let counts = self.melyth.engine.published_snapshot().mesh_counts();

        heap_statistics_report(HeapReportParts {
            footprint_megabytes: self.entry.facts.process_footprint_megabytes,
            in_use_bytes: heap_in_use_bytes() as u64,
            peak_bytes: heap_peak_bytes() as u64,
            vertices: counts.vertices as u64,
            triangles: counts.triangles as u64,
        })
    }

    fn forgotten_unshown_settings(&mut self) -> usize {
        let main_window = self.entry.hosts.forget_unshown_settings(&self.entry.screen.kept_settings());
        let child_windows: usize = self
            .child_windows
            .open
            .values_mut()
            .map(|window| window.entry.hosts.forget_unshown_settings(&window.entry.screen.kept_settings()))
            .sum();

        main_window + child_windows
    }
}
