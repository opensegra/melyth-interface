pub const SIDEBAR_PREFIX: &str = "sidebar.";

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ReferenceSidebarControl {
    ShowGrid,
    SnapToGrid,
    AutoOutline,
    Lasso,
    Box,
    HideBackground,
    SnapToEdges,
    MagneticLasso,
    RefineOutline,
    ClearOutline,
    AutoAlign,
    ShowMe,
    MeasureWidths,
    MeasureFromCutOut,
    RemoveSkeleton,
    WrapBones,
    Joint { name: String },
    Bone { name: String },
    AddRing { bone: String },
    RemoveRing { bone: String, ring: usize },
    RemoveNet { bone: String },
    Flip { reference: u64 },
    RemoveReference { reference: u64 },
}

impl ReferenceSidebarControl {
    pub fn parsed(control: &str) -> Option<ReferenceSidebarControl> {
        let (verb, argument) = control.split_once('.').unwrap_or((control, ""));
        let named = |argument: &str| (!argument.is_empty()).then(|| argument.to_owned());
        let parsed = match verb {
            "show_grid" => ReferenceSidebarControl::ShowGrid,
            "snap_to_grid" => ReferenceSidebarControl::SnapToGrid,
            "auto_outline" => ReferenceSidebarControl::AutoOutline,
            "lasso" => ReferenceSidebarControl::Lasso,
            "box" => ReferenceSidebarControl::Box,
            "hide_background" => ReferenceSidebarControl::HideBackground,
            "snap_to_edges" => ReferenceSidebarControl::SnapToEdges,
            "magnetic_lasso" => ReferenceSidebarControl::MagneticLasso,
            "refine_outline" => ReferenceSidebarControl::RefineOutline,
            "clear_outline" => ReferenceSidebarControl::ClearOutline,
            "auto_align" => ReferenceSidebarControl::AutoAlign,
            "show_me" => ReferenceSidebarControl::ShowMe,
            "measure_widths" => ReferenceSidebarControl::MeasureWidths,
            "measure_from_cut_out" => ReferenceSidebarControl::MeasureFromCutOut,
            "remove_skeleton" => ReferenceSidebarControl::RemoveSkeleton,
            "wrap_bones" => ReferenceSidebarControl::WrapBones,
            "joint" => ReferenceSidebarControl::Joint { name: named(argument)? },
            "bone" => ReferenceSidebarControl::Bone { name: named(argument)? },
            "add_ring" => ReferenceSidebarControl::AddRing { bone: named(argument)? },
            "remove_ring" => {
                let (bone, ring) = argument.rsplit_once('.')?;

                ReferenceSidebarControl::RemoveRing { bone: named(bone)?, ring: ring.parse().ok()? }
            }
            "remove_net" => ReferenceSidebarControl::RemoveNet { bone: named(argument)? },
            "flip" => ReferenceSidebarControl::Flip { reference: argument.parse().ok()? },
            "remove_reference" => ReferenceSidebarControl::RemoveReference { reference: argument.parse().ok()? },
            _ => return None,
        };

        Some(parsed)
    }

    pub fn control(&self) -> String {
        match self {
            ReferenceSidebarControl::ShowGrid => "show_grid".to_owned(),
            ReferenceSidebarControl::SnapToGrid => "snap_to_grid".to_owned(),
            ReferenceSidebarControl::AutoOutline => "auto_outline".to_owned(),
            ReferenceSidebarControl::Lasso => "lasso".to_owned(),
            ReferenceSidebarControl::Box => "box".to_owned(),
            ReferenceSidebarControl::HideBackground => "hide_background".to_owned(),
            ReferenceSidebarControl::SnapToEdges => "snap_to_edges".to_owned(),
            ReferenceSidebarControl::MagneticLasso => "magnetic_lasso".to_owned(),
            ReferenceSidebarControl::RefineOutline => "refine_outline".to_owned(),
            ReferenceSidebarControl::ClearOutline => "clear_outline".to_owned(),
            ReferenceSidebarControl::AutoAlign => "auto_align".to_owned(),
            ReferenceSidebarControl::ShowMe => "show_me".to_owned(),
            ReferenceSidebarControl::MeasureWidths => "measure_widths".to_owned(),
            ReferenceSidebarControl::MeasureFromCutOut => "measure_from_cut_out".to_owned(),
            ReferenceSidebarControl::RemoveSkeleton => "remove_skeleton".to_owned(),
            ReferenceSidebarControl::WrapBones => "wrap_bones".to_owned(),
            ReferenceSidebarControl::Joint { name } => format!("joint.{name}"),
            ReferenceSidebarControl::Bone { name } => format!("bone.{name}"),
            ReferenceSidebarControl::AddRing { bone } => format!("add_ring.{bone}"),
            ReferenceSidebarControl::RemoveRing { bone, ring } => format!("remove_ring.{bone}.{ring}"),
            ReferenceSidebarControl::RemoveNet { bone } => format!("remove_net.{bone}"),
            ReferenceSidebarControl::Flip { reference } => format!("flip.{reference}"),
            ReferenceSidebarControl::RemoveReference { reference } => format!("remove_reference.{reference}"),
        }
    }

    pub fn control_id(&self) -> String {
        format!("{SIDEBAR_PREFIX}{}", self.control())
    }
}
