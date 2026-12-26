use melyth_interface::data_browsers::file_browser_region::FileBrowserRegion;
use melyth_interface::data_browsers::spreadsheet_region::SpreadsheetRegion;
use melyth_interface::hit_path::region_event::RegionCommand;
use melyth_interface::screen::part_region::typed_part_mut;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::screen::snapshot_read::SnapshotRead;

use crate::ffi_editor_snapshots::melyth_asset_browser_snapshot::{
    adopt_asset_browser_read, apply_asset_browser_command, prepare_asset_browser,
};
use crate::ffi_editor_snapshots::melyth_data_browsers_snapshot::prepare_spreadsheet;
use crate::ffi_screen::file_select_actions::{cancelled_file_select, finished_file_select};
use crate::part_hosts::part_host::{AreaCommandRun, AreaRefresh, PartHost, PictureRun, RefreshEnd, left_to_app};
use melyth_engine_session::picture_source::PictureSource;
use melyth_interface::data_browsers::melyth_asset_browser_snapshot::AssetBrowserOutcome;
use melyth_interface::data_browsers::melyth_asset_browser_snapshot::asset_browser_preview_sources;
use melyth_interface::data_browsers::melyth_asset_browser_snapshot::built_asset_browser;
use melyth_interface::data_browsers::melyth_data_browsers_snapshot::apply_spreadsheet_command;
use melyth_interface::data_browsers::melyth_data_browsers_snapshot::spreadsheet_snapshot;
use melyth_interface::data_browsers::melyth_file_browser_snapshot::{
    FileBrowserOutcome, apply_file_browser_command, file_browser_snapshot, file_browser_thumbnail_sources,
    refresh_file_browser_listing,
};

pub struct SpreadsheetPartHost;

pub struct FileBrowserPartHost;

pub struct AssetBrowserPartHost;

impl PartHost for SpreadsheetPartHost {
    fn refresh_values(&self, area: &mut ScreenArea, refresh: &mut AreaRefresh<'_>) -> RefreshEnd {
        let Some(region) = area.typed_region_mut::<SpreadsheetRegion>() else { return RefreshEnd::ReadRevision };

        let host = refresh.hosts.spreadsheet(refresh.key);
        let rows = region.wanted_rows();

        if !refresh.stale && host.shown_rows.as_ref() == Some(&rows) {
            return RefreshEnd::ReadRevision;
        }

        prepare_spreadsheet(&mut refresh.melyth.engine, &mut host.settings, rows.clone());
        host.shown_rows = Some(rows.clone());

        let published = refresh.melyth.engine.published_snapshot();
        let settings = host.settings.clone();

        area.read_snapshot_on_part(SnapshotRead::new("spreadsheet", published, move |engine, region| {
            let Some(region) = typed_part_mut::<SpreadsheetRegion>(region) else { return };

            region.adopt(spreadsheet_snapshot(engine, &settings, rows.clone()));
        }));

        RefreshEnd::ReadRevision
    }

    fn applied_area_command(
        &self,
        area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        command: &RegionCommand,
    ) -> bool {
        let Some(region) = area.typed_region_mut::<SpreadsheetRegion>() else { return false };

        let shown = region.snapshot().clone();

        match apply_spreadsheet_command(&mut run.hosts.spreadsheet(run.key).settings, &shown, command) {
            true => area.read_revision = None,
            false => left_to_app(command, area.id, run.outcome),
        }

        true
    }
}

impl PartHost for FileBrowserPartHost {
    fn refresh_values(&self, area: &mut ScreenArea, refresh: &mut AreaRefresh<'_>) -> RefreshEnd {
        let state = refresh.hosts.file_browser(refresh.key);
        let listing_changed = refresh_file_browser_listing(state);

        if !refresh.stale && !listing_changed {
            return RefreshEnd::ReadRevision;
        }

        let Some(region) = area.typed_region_mut::<FileBrowserRegion>() else { return RefreshEnd::ReadRevision };

        region.adopt(file_browser_snapshot(state));

        RefreshEnd::ReadRevision
    }

    fn applied_area_command(
        &self,
        area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        command: &RegionCommand,
    ) -> bool {
        match apply_file_browser_command(run.hosts.file_browser(run.key), command) {
            FileBrowserOutcome::Unchanged => left_to_app(command, area.id, run.outcome),
            FileBrowserOutcome::Changed => area.read_revision = None,
            FileBrowserOutcome::FileSelected(paths) => finished_file_select(run, paths),
            FileBrowserOutcome::SelectCancelled => cancelled_file_select(run),
            FileBrowserOutcome::OpenProject(_) | FileBrowserOutcome::ImportFile(_) => {}
        }

        true
    }

    fn want_pictures(&self, _area: &ScreenArea, pictures: &mut PictureRun<'_>) {
        let Some(state) = pictures.hosts.file_browsers.get(pictures.key) else { return };

        pictures.wanted.extend(
            file_browser_thumbnail_sources(state)
                .into_iter()
                .map(|(picture, path)| (picture, PictureSource::Thumbnail(path))),
        );
    }
}

impl PartHost for AssetBrowserPartHost {
    fn refresh_values(&self, area: &mut ScreenArea, refresh: &mut AreaRefresh<'_>) -> RefreshEnd {
        let state = refresh.hosts.asset_browser(refresh.key);

        if let Some(facts) = area.typed_region_mut::<FileBrowserRegion>().and_then(FileBrowserRegion::take_asset_facts)
        {
            adopt_asset_browser_read(&mut refresh.melyth.engine, state, facts);
        }

        if !refresh.stale {
            return RefreshEnd::ReadRevision;
        }

        state.shows_catalogue_details = refresh.melyth.engine.session().viewport_preferences().show_developer_ui;
        prepare_asset_browser(&mut refresh.melyth.engine, state);

        let published = refresh.melyth.engine.published_snapshot();
        let shown = state.clone();

        area.read_snapshot_on_part(SnapshotRead::new("asset_browser", published, move |engine, region| {
            let Some(region) = typed_part_mut::<FileBrowserRegion>(region) else { return };

            let (snapshot, facts) = built_asset_browser(engine, &shown);

            region.adopt_assets(snapshot, facts);
        }));

        RefreshEnd::ReadRevision
    }

    fn applied_area_command(
        &self,
        area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        command: &RegionCommand,
    ) -> bool {
        let changed = apply_asset_browser_command(&mut run.melyth.engine, run.hosts.asset_browser(run.key), command);

        match changed {
            AssetBrowserOutcome::Changed => area.read_revision = None,
            _ => left_to_app(command, area.id, run.outcome),
        }

        true
    }

    fn want_pictures(&self, area: &ScreenArea, pictures: &mut PictureRun<'_>) {
        let from_region = area.typed_region::<FileBrowserRegion>().and_then(FileBrowserRegion::asset_facts);
        let sources = match from_region {
            Some(facts) => facts.preview_sources.clone(),
            None => {
                pictures.hosts.asset_browsers.get(pictures.key).map(asset_browser_preview_sources).unwrap_or_default()
            }
        };

        pictures
            .wanted
            .extend(sources.into_iter().map(|(picture, subject)| (picture, PictureSource::DataPreview(subject))));
    }
}
