use melyth_action_values::document::reference::ViewKind;
use melyth_action_values::document::version_change_detail::VersionChangeDetail;
use melyth_action_values::rigging::gait_kind::GaitKind;
use melyth_action_values::rigging::geometric_constraint_kind::GeometricConstraintKind;
use melyth_action_values::rigging::idle_personality::IdlePersonality;
use melyth_action_values::rigging::two_shot_preset::TwoShotPresetKind;
use melyth_actions::mesh::mesh_surface_actions::mesh_surface_action::MeshStyle;
use melyth_screen_values::l16_ui_tools::CutAwayAxis;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhysicsDialStep {
    Heavier,
    Lighter,
    Bouncier,
    Duller,
    Wetter,
}

impl PhysicsDialStep {
    pub const ALL: [PhysicsDialStep; 5] = [
        PhysicsDialStep::Heavier,
        PhysicsDialStep::Lighter,
        PhysicsDialStep::Bouncier,
        PhysicsDialStep::Duller,
        PhysicsDialStep::Wetter,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PhysicsDialStep::Heavier => "Heavier",
            PhysicsDialStep::Lighter => "Lighter",
            PhysicsDialStep::Bouncier => "Bouncier",
            PhysicsDialStep::Duller => "Duller",
            PhysicsDialStep::Wetter => "Wetter",
        }
    }

    pub fn heavier_bouncier_wetter(self) -> (f32, f32, f32) {
        match self {
            PhysicsDialStep::Heavier => (0.5, 0.0, 0.0),
            PhysicsDialStep::Lighter => (-0.5, 0.0, 0.0),
            PhysicsDialStep::Bouncier => (0.0, 0.5, 0.0),
            PhysicsDialStep::Duller => (0.0, -0.5, 0.0),
            PhysicsDialStep::Wetter => (0.0, 0.0, 0.5),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MotionDetailSource {
    Action(String),
    Clip(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlottedPrimitive {
    Plane,
    Cube,
    Cylinder,
}

impl SlottedPrimitive {
    pub const ALL: [SlottedPrimitive; 3] =
        [SlottedPrimitive::Plane, SlottedPrimitive::Cube, SlottedPrimitive::Cylinder];

    pub fn label(self) -> &'static str {
        match self {
            SlottedPrimitive::Plane => "Plane",
            SlottedPrimitive::Cube => "Cube",
            SlottedPrimitive::Cylinder => "Cylinder",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TcbPreset {
    CatmullRom,
    Tight,
    Loose,
}

impl TcbPreset {
    pub const ALL: [TcbPreset; 3] = [TcbPreset::CatmullRom, TcbPreset::Tight, TcbPreset::Loose];

    pub fn label(self) -> &'static str {
        match self {
            TcbPreset::CatmullRom => "Catmull-Rom",
            TcbPreset::Tight => "Tight",
            TcbPreset::Loose => "Loose",
        }
    }

    pub fn tension_continuity_bias(self) -> [f32; 3] {
        match self {
            TcbPreset::CatmullRom => [0.0, 0.0, 0.0],
            TcbPreset::Tight => [0.5, 0.0, 0.0],
            TcbPreset::Loose => [-0.5, 0.0, 0.0],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WobblePreset {
    LowestMode,
    SecondMode,
    ThirdMode,
    AllThree,
}

impl WobblePreset {
    pub const ALL: [WobblePreset; 4] =
        [WobblePreset::LowestMode, WobblePreset::SecondMode, WobblePreset::ThirdMode, WobblePreset::AllThree];

    pub fn label(self) -> &'static str {
        match self {
            WobblePreset::LowestMode => "Lowest Mode",
            WobblePreset::SecondMode => "Second Mode",
            WobblePreset::ThirdMode => "Third Mode",
            WobblePreset::AllThree => "All Three Modes",
        }
    }

    pub fn mode_weights(self) -> Vec<f32> {
        match self {
            WobblePreset::LowestMode => vec![1.0, 0.0, 0.0],
            WobblePreset::SecondMode => vec![0.0, 1.0, 0.0],
            WobblePreset::ThirdMode => vec![0.0, 0.0, 1.0],
            WobblePreset::AllThree => vec![1.0, 0.6, 0.35],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WobblePace {
    Even,
    Slow,
    Fast,
    Small,
    Large,
    InPlace,
}

impl WobblePace {
    pub const VARIED: [WobblePace; 5] =
        [WobblePace::Slow, WobblePace::Fast, WobblePace::Small, WobblePace::Large, WobblePace::InPlace];

    pub fn label(self) -> &'static str {
        match self {
            WobblePace::Even => "Even",
            WobblePace::Slow => "Slow",
            WobblePace::Fast => "Fast",
            WobblePace::Small => "Small",
            WobblePace::Large => "Large",
            WobblePace::InPlace => "In Place",
        }
    }

    pub fn speed_factor(self) -> f32 {
        match self {
            WobblePace::Slow => 0.5,
            WobblePace::Fast => 2.0,
            _ => 1.0,
        }
    }

    pub fn amplitude_factor(self) -> f32 {
        match self {
            WobblePace::Small => 0.5,
            WobblePace::Large => 2.0,
            _ => 1.0,
        }
    }

    pub fn stays_in_place(self) -> bool {
        self == WobblePace::InPlace
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuideChoice {
    Toggle,
    AngleStep { degrees: u16 },
    RingStep { centimetres: u16 },
}

impl GuideChoice {
    pub const ANGLE_STEPS_DEGREES: [u16; 4] = [15, 30, 45, 90];
    pub const RING_STEPS_CENTIMETRES: [u16; 4] = [10, 25, 50, 100];

    pub fn on_angle_and_distance(self, guides_on: bool) -> (bool, Option<f32>, Option<f32>) {
        match self {
            GuideChoice::Toggle => (!guides_on, None, None),
            GuideChoice::AngleStep { degrees } => (true, Some(f32::from(degrees)), None),
            GuideChoice::RingStep { centimetres } => (true, None, Some(f32::from(centimetres) / 100.0)),
        }
    }
}

pub const GALLERY_VARIANTS: u8 = 6;

pub fn gait_label(gait: GaitKind) -> &'static str {
    match gait {
        GaitKind::Walk => "Walk",
        GaitKind::Trot => "Trot",
        GaitKind::Gallop => "Gallop",
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum L16FormCommand {
    ApplyMotionDetail { source: MotionDetailSource },
    OnionSkins { neighbours: usize, frame_step: u32 },
    ActionSynopsis { pose_count: usize },
    MotionSummaryImage { pose_count: usize, view: ViewKind },
    TcbKeys { preset: TcbPreset },
    ShortestPathRotationKeys,
    SphericalRotation { bone: String, spherical: bool },
    SyncDanceToMusic,
    PlayCreatureMotion { motion_action: String },
    SetBackdrop { enabled: bool },
    FramePair { preset: TwoShotPresetKind, keep_framed: bool },
    PinActiveInFrame,
    ClearFramePins,
    CaptureBoard,
    ReviewProposal { generation: u64, accept: bool },
    ReviewClientChanges { step_count: u16, keep: bool },
    BuildFromPhotos,
    MatchToOutlines,
    MirrorPart,
    JoinMeshes,
    AlignToActiveX,
    ImportReferences,
    AlignReferences,
    StartTrace,
    TraceReference { part: u64, reference: u64 },
    ExportModel,
    DismissGuide { dismissed: bool },
    SideSlots,
    Stylise { style: MeshStyle },
    Caricature,
    FaceCursor,
    AddWithSideSlots { primitive: SlottedPrimitive },
    MaterialPreset { preset: String },
    PhysicsMaterial { material: String },
    PhysicsDial { step: PhysicsDialStep },
    PartsListPreset,
    DrapePattern,
    ExportPatternSvg,
    PreviewMotionDoodle,
    ApplyMotionDoodle,
    ClearToolStroke,
    TogglePatternSide,
    RemoveLastPatternPiece,
    BuildPlush,
    PoseAlongLine,
    PlacePuppetSpot,
    RecordPuppetPerformance,
    GenerateBreathing { calm: bool, talking: bool },
    GenerateNaturalIdle { personality: IdlePersonality },
    ApplyMood { neutral_cycle: String, mood_cycle: String },
    TranslateStyle { plain_example: String, styled_example: String },
    PoseFromText { prompt: String },
    AlignmentGuides { choice: GuideChoice },
    FillWithTetrahedra,
    ClearVolumeMesh,
    ShapeKeyBlend { rigid: bool },
    ModalWobble { preset: WobblePreset, pace: WobblePace },
    LeggedGait { gait: GaitKind, along_path: bool },
    SetInterference { enabled: bool },
    PhysicsWeight { percent: u8 },
    ScatterSelected { count: u16 },
    VariantGallery { count: u8 },
    InertialHandOver { from_action: String },
    ShowBuildStep { first_step: usize, parts: Vec<u64> },
    LastingConstraint { kind: GeometricConstraintKind },
    AcceptSculptSuggestions { indices: Vec<u8> },
    RepeatSculptStrokesMirrored { strokes: u8 },
    ShowVersionChanges { detail: VersionChangeDetail },
    ShowChangedPart { part: u64 },
    HideVersionChanges,
    ShowCutAway { axis: CutAwayAxis, depth_eighths: u8 },
    HideCutAway,
}

impl L16FormCommand {
    pub fn identifier(&self) -> String {
        match self {
            Self::ApplyMotionDetail { source: MotionDetailSource::Action(name) } => {
                format!("motion_detail.action:{name}")
            }
            Self::ApplyMotionDetail { source: MotionDetailSource::Clip(name) } => format!("motion_detail.clip:{name}"),
            Self::OnionSkins { neighbours, frame_step: 1 } => format!("onion_skins:{neighbours}"),
            Self::OnionSkins { neighbours, frame_step } => format!("onion_skins:{neighbours}:every:{frame_step}"),
            Self::ActionSynopsis { pose_count } => format!("action_synopsis:{pose_count}"),
            Self::MotionSummaryImage { pose_count, view } => format!("motion_summary:{pose_count}:{}", view.label()),
            Self::TcbKeys { preset } => format!("keys.tcb:{}", preset.label()),
            Self::ShortestPathRotationKeys => "keys.shortest_rotation".to_owned(),
            Self::SphericalRotation { bone, spherical } => format!("keys.spherical:{bone}:{spherical}"),
            Self::SyncDanceToMusic => "dance_sync".to_owned(),
            Self::PlayCreatureMotion { motion_action } => format!("creature_play:{motion_action}"),
            Self::SetBackdrop { enabled } => format!("backdrop:{enabled}"),
            Self::FramePair { preset, keep_framed: false } => format!("camera.pair:{}", preset.identifier()),
            Self::FramePair { preset, keep_framed: true } => format!("camera.pair_kept:{}", preset.identifier()),
            Self::PinActiveInFrame => "camera.pin_active".to_owned(),
            Self::ClearFramePins => "camera.clear_pins".to_owned(),
            Self::CaptureBoard => "reference.compare".to_owned(),
            Self::ReviewProposal { generation, accept } => format!("proposal:{generation}:{accept}"),
            Self::ReviewClientChanges { step_count, keep } => format!("client_changes:{step_count}:{keep}"),
            Self::BuildFromPhotos => "guide.build_from_photos".to_owned(),
            Self::MatchToOutlines => "sculpt.match_outlines".to_owned(),
            Self::MirrorPart => "selection.mirror".to_owned(),
            Self::JoinMeshes => "selection.join".to_owned(),
            Self::AlignToActiveX => "selection.align_x".to_owned(),
            Self::ImportReferences => "guide.import".to_owned(),
            Self::AlignReferences => "guide.align".to_owned(),
            Self::StartTrace => "guide.part".to_owned(),
            Self::TraceReference { part, reference } => format!("guide.trace:{part}:{reference}"),
            Self::ExportModel => "guide.export".to_owned(),
            Self::DismissGuide { dismissed } => format!("guide.dismiss:{dismissed}"),
            Self::SideSlots => "materials.side_slots".to_owned(),
            Self::Stylise { style } => format!("shape.stylise:{style:?}"),
            Self::Caricature => "shape.caricature".to_owned(),
            Self::FaceCursor => "object.face_cursor".to_owned(),
            Self::AddWithSideSlots { primitive } => format!("materials.add_slotted:{}", primitive.label()),
            Self::MaterialPreset { preset } => format!("materials.preset:{preset}"),
            Self::PhysicsMaterial { material } => format!("physics.material:{material}"),
            Self::PhysicsDial { step } => format!("physics.dial:{}", step.label()),
            Self::PartsListPreset => "materials.parts_list_preset".to_owned(),
            Self::DrapePattern => "pattern.drape".to_owned(),
            Self::ExportPatternSvg => "pattern.export_svg".to_owned(),
            Self::PreviewMotionDoodle => "doodle.preview".to_owned(),
            Self::ApplyMotionDoodle => "doodle.apply".to_owned(),
            Self::ClearToolStroke => "stroke.clear".to_owned(),
            Self::TogglePatternSide => "pattern.side".to_owned(),
            Self::RemoveLastPatternPiece => "pattern.remove_last".to_owned(),
            Self::BuildPlush => "plush.build".to_owned(),
            Self::PoseAlongLine => "line_of_action.pose".to_owned(),
            Self::PlacePuppetSpot => "puppet.place_spot".to_owned(),
            Self::RecordPuppetPerformance => "puppet.record".to_owned(),
            Self::GenerateBreathing { calm, talking } => format!("breathing:{calm}:{talking}"),
            Self::GenerateNaturalIdle { personality } => format!("idle:{personality:?}"),
            Self::ApplyMood { neutral_cycle, mood_cycle } => format!("mood:{neutral_cycle}>{mood_cycle}"),
            Self::TranslateStyle { plain_example, styled_example } => format!("style:{plain_example}>{styled_example}"),
            Self::PoseFromText { prompt } => format!("text_pose:{prompt}"),
            Self::ModalWobble { preset, pace } => format!("wobble:{}:{}", preset.label(), pace.label()),
            Self::LeggedGait { gait, along_path } => format!("gait:{}:{along_path}", gait_label(*gait)),
            Self::SetInterference { enabled } => format!("physics.interference:{enabled}"),
            Self::PhysicsWeight { percent } => format!("physics.weight:{percent}"),
            Self::ScatterSelected { count } => format!("scatter.selected:{count}"),
            Self::FillWithTetrahedra => "mesh.tetrahedralize".to_owned(),
            Self::ClearVolumeMesh => "mesh.clear_volume".to_owned(),
            Self::ShapeKeyBlend { rigid } => format!("shape_key.blend_rigid:{rigid}"),
            Self::VariantGallery { .. } => "recipe.variant_gallery".to_owned(),
            Self::InertialHandOver { from_action } => format!("hand_over:{from_action}"),
            Self::ShowBuildStep { first_step, .. } => format!("history.step:{first_step}"),
            Self::LastingConstraint { kind } => format!("constraint:{}", kind.label()),
            Self::AcceptSculptSuggestions { indices } => format!("sculpt.accept:{indices:?}"),
            Self::RepeatSculptStrokesMirrored { strokes } => format!("sculpt.repeat_mirrored:{strokes}"),
            Self::ShowVersionChanges { detail } => format!("changes.show:{}", detail.identifier()),
            Self::ShowChangedPart { part } => format!("changes.part:{part}"),
            Self::HideVersionChanges => "changes.hide".to_owned(),
            Self::ShowCutAway { axis, depth_eighths } => format!("volume.cut_away:{}:{depth_eighths}", axis.label()),
            Self::HideCutAway => "volume.cut_away.hide".to_owned(),
            Self::AlignmentGuides { choice: GuideChoice::Toggle } => "snap.guides".to_owned(),
            Self::AlignmentGuides { choice: GuideChoice::AngleStep { degrees } } => {
                format!("snap.guides.angle:{degrees}")
            }
            Self::AlignmentGuides { choice: GuideChoice::RingStep { centimetres } } => {
                format!("snap.guides.ring:{centimetres}")
            }
        }
    }
}
