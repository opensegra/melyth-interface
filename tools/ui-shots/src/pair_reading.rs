const POINT_TOLERANCE: f32 = 0.5;

pub enum Reading {
    Points { key: &'static str, reference: f32, melyth: f32, source: String },
    Words { key: &'static str, reference: String, melyth: String, source: String },
}

pub enum PairVerdict {
    Matched,
    Differs { differences: Vec<String> },
    NoReferenceEquivalent { why: String },
    Unproved { why: String },
}

impl Reading {
    pub fn key(&self) -> &'static str {
        match self {
            Self::Points { key, .. } | Self::Words { key, .. } => key,
        }
    }

    pub fn matched(&self) -> bool {
        match self {
            Self::Points { reference, melyth, .. } => (reference - melyth).abs() <= POINT_TOLERANCE,
            Self::Words { reference, melyth, .. } => reference == melyth,
        }
    }

    pub fn reference_said(&self) -> String {
        match self {
            Self::Points { reference, .. } => format!("{reference:.2}"),
            Self::Words { reference, .. } => reference.clone(),
        }
    }

    pub fn melyth_said(&self) -> String {
        match self {
            Self::Points { melyth, .. } => format!("{melyth:.2}"),
            Self::Words { melyth, .. } => melyth.clone(),
        }
    }

    pub fn source(&self) -> &str {
        match self {
            Self::Points { source, .. } | Self::Words { source, .. } => source,
        }
    }

    pub fn difference(&self) -> String {
        format!("{}: the reference says {}, Melyth says {}", self.key(), self.reference_said(), self.melyth_said())
    }
}

impl PairVerdict {
    pub fn of_readings(readings: &[Reading]) -> Self {
        let differences: Vec<String> =
            readings.iter().filter(|reading| !reading.matched()).map(Reading::difference).collect();

        if differences.is_empty() {
            return Self::Matched;
        }

        Self::Differs { differences }
    }

    pub fn said(&self) -> String {
        match self {
            Self::Matched => "matched".to_owned(),
            Self::Differs { differences } => format!("DIFFERS on {}", differences.len()),
            Self::NoReferenceEquivalent { .. } => "NO REFERENCE EQUIVALENT".to_owned(),
            Self::Unproved { .. } => "NOT PROVED".to_owned(),
        }
    }

    pub fn needs_attention(&self) -> bool {
        matches!(self, Self::Differs { .. } | Self::Unproved { .. })
    }
}
