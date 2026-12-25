#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum L16AnimationRow {
    FitBodyToPosedReference,
    RecordCreatureMotion,
    FlattenGarmentPattern,
    PreviewFromReadableView,
}

impl L16AnimationRow {
    pub const ALL: [Self; 4] =
        [Self::FitBodyToPosedReference, Self::RecordCreatureMotion, Self::FlattenGarmentPattern, Self::PreviewFromReadableView];

    pub fn identifier(self) -> &'static str {
        match self {
            Self::FitBodyToPosedReference => "fit_body_to_posed_reference",
            Self::RecordCreatureMotion => "record_creature_motion",
            Self::FlattenGarmentPattern => "flatten_garment_pattern",
            Self::PreviewFromReadableView => "preview_from_readable_view",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::FitBodyToPosedReference => "Fit Body to Photo Pose",
            Self::RecordCreatureMotion => "Record Creature Motion",
            Self::FlattenGarmentPattern => "Flatten Garment Pattern",
            Self::PreviewFromReadableView => "Preview from Readable View",
        }
    }
}
