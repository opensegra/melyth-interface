#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RowAvailability {
    Enabled,
    Arrives { slice: String },
    Blocked { reason: String },
}

pub fn row_availability_of(
    is_registered: bool,
    arrives: Option<&str>,
    can_run: bool,
    blocked_reason: Option<&str>,
) -> RowAvailability {
    if !is_registered {
        return RowAvailability::Arrives { slice: arrives.unwrap_or_default().to_owned() };
    }

    if can_run {
        return RowAvailability::Enabled;
    }

    RowAvailability::Blocked { reason: blocked_reason.unwrap_or_default().to_owned() }
}

pub fn arriving_tooltip(label: &str, arrival: &str) -> String {
    if label.is_empty() { format!("Arrives in {arrival}") } else { format!("{label}: arrives in {arrival}") }
}

pub fn unavailable_reason_of(availability: &RowAvailability, label: &str) -> Option<String> {
    match availability {
        RowAvailability::Enabled => None,
        RowAvailability::Arrives { slice } if slice.is_empty() => None,
        RowAvailability::Arrives { slice } => Some(arriving_tooltip(label, slice)),
        RowAvailability::Blocked { reason } if reason.is_empty() => None,
        RowAvailability::Blocked { reason } => Some(reason.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTHING_SELECTED: &str = "Nothing is selected. Select an object first.";

    #[test]
    fn a_registered_operation_that_can_run_is_enabled_and_names_no_reason() {
        let availability = row_availability_of(true, Some("#1799"), true, None);

        assert_eq!(availability, RowAvailability::Enabled);
        assert_eq!(unavailable_reason_of(&availability, "Subdivide"), None);
    }

    #[test]
    fn an_unbuilt_operation_is_disabled_and_names_the_slice_it_arrives_in() {
        let availability = row_availability_of(false, Some("#1799"), true, None);

        assert_eq!(availability, RowAvailability::Arrives { slice: "#1799".to_owned() });
        assert_eq!(unavailable_reason_of(&availability, "Bevel"), Some("Bevel: arrives in #1799".to_owned()));
        assert_eq!(unavailable_reason_of(&availability, ""), Some("Arrives in #1799".to_owned()));
    }

    #[test]
    fn the_slice_an_operation_arrives_in_wins_over_the_reason_it_could_not_run() {
        let availability = row_availability_of(false, Some("#1799"), false, Some(NOTHING_SELECTED));

        assert_eq!(availability, RowAvailability::Arrives { slice: "#1799".to_owned() });
    }

    #[test]
    fn a_registered_operation_that_cannot_run_names_the_reason_it_was_given() {
        let availability = row_availability_of(true, None, false, Some(NOTHING_SELECTED));

        assert_eq!(availability, RowAvailability::Blocked { reason: NOTHING_SELECTED.to_owned() });
        assert_eq!(unavailable_reason_of(&availability, "Delete"), Some(NOTHING_SELECTED.to_owned()));
    }

    #[test]
    fn an_operation_blocked_with_no_sentence_is_disabled_and_names_no_reason() {
        let availability = row_availability_of(true, None, false, None);

        assert_eq!(availability, RowAvailability::Blocked { reason: String::new() });
        assert_eq!(unavailable_reason_of(&availability, "Delete"), None);
    }

    #[test]
    fn an_unbuilt_operation_with_no_recorded_arrival_names_no_reason() {
        let availability = row_availability_of(false, None, true, None);

        assert_eq!(availability, RowAvailability::Arrives { slice: String::new() });
        assert_eq!(unavailable_reason_of(&availability, "Bevel"), None);
    }
}
