use crate::app_windows::app_window_snapshot::AppWindowSnapshot;

pub const MINIMUM_SUFFIX: &str = ".minimum";
pub const MAXIMUM_SUFFIX: &str = ".maximum";

pub fn host_bounds(snapshot: &AppWindowSnapshot, path: &str) -> Option<(f64, f64)> {
    let minimum = snapshot.number(&format!("{path}{MINIMUM_SUFFIX}"))?;
    let maximum = snapshot.number(&format!("{path}{MAXIMUM_SUFFIX}"))?;

    Some((minimum, maximum))
}
