use melyth_foundation::cpu_device_skips::governed_rows::{DEVICE_PATH, cpu_device_arrival, skipped_feature_of_row};

use crate::panels::row_availability::{RowAvailability, row_availability_of};

pub fn cpu_device_row_availability(path: &str, device: &str) -> RowAvailability {
    let arrival = cpu_device_arrival(path, device);

    row_availability_of(arrival.is_none(), arrival, true, None)
}

pub fn cpu_device_row_arrival(path: &str, device: &str) -> Option<&'static str> {
    cpu_device_arrival(path, device)
}

pub fn is_a_cpu_device_row(path: &str) -> bool {
    skipped_feature_of_row(path).is_some()
}

pub fn render_device_path() -> &'static str {
    DEVICE_PATH
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::row_availability::unavailable_reason_of;

    #[test]
    fn a_row_the_cpu_device_skips_is_disabled_and_names_the_issue_it_arrives_in() {
        let availability = cpu_device_row_availability("scene.cycles.use_denoising", "CPU");

        assert_eq!(availability, RowAvailability::Arrives { slice: "#1592".to_owned() });
        assert_eq!(unavailable_reason_of(&availability, "Normal"), Some("Normal: arrives in #1592".to_owned()));
    }

    #[test]
    fn the_same_row_works_on_the_gpu_device() {
        assert_eq!(cpu_device_row_availability("scene.cycles.use_denoising", "GPU"), RowAvailability::Enabled);
        assert_eq!(cpu_device_row_arrival("scene.cycles.use_denoising", "GPU"), None);
    }

    #[test]
    fn a_row_the_cpu_device_renders_works_on_either_device() {
        for device in ["CPU", "GPU"] {
            assert_eq!(cpu_device_row_availability("scene.cycles.samples", device), RowAvailability::Enabled);
            assert_eq!(cpu_device_row_availability("scene.cycles.device", device), RowAvailability::Enabled);
        }

        assert!(!is_a_cpu_device_row("scene.cycles.samples"));
        assert!(is_a_cpu_device_row("scene.cycles.use_denoising"));
    }
}
