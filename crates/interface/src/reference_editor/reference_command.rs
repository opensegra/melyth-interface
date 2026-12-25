use crate::reference_editor::reference_snapshot::{GuidesShown, OutlinePoint, PixelPoint};
use melyth_action_values::rigging::view_choices::CutoutMode;
use melyth_foundation::names::name_words::words_after;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OutlineTarget {
    pub part: u64,
    pub reference: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ReferenceCommand {
    ClearOutline { target: OutlineTarget },
    StartOutline { target: OutlineTarget, at: PixelPoint, gesture: u64 },
    InsertPoint { target: OutlineTarget, index: usize, at: PixelPoint, gesture: u64 },
    SetPoint { target: OutlineTarget, index: usize, point: OutlinePoint, gesture: u64 },
    RemovePoint { target: OutlineTarget, index: usize, gesture: u64 },
    CloseOutline { target: OutlineTarget, gesture: u64 },
    AutoOutline { target: OutlineTarget },
    AutoOutlineBox { target: OutlineTarget, corner: PixelPoint, opposite: PixelPoint },
    EditCutout { target: OutlineTarget, mode: CutoutMode, lasso: Vec<PixelPoint> },
    SnapToEdges { target: OutlineTarget },
    MagneticSegment { target: OutlineTarget, from: PixelPoint, to: PixelPoint },
    InsertSnappedPoint { target: OutlineTarget, index: usize, at: PixelPoint },
    RefineOutline { target: OutlineTarget },
    SetBackgroundHidden { reference: u64, hidden: bool },
    Align { reference: u64, guides: GuidesShown, gesture: u64 },
    AutoAlign { height_metres: Option<f32> },
    SetAlignedHeight { height_metres: f32 },
    SetJointMark { reference: u64, joint: String, at: Option<PixelPoint>, gesture: u64 },
    SetJointWidth { reference: u64, joint: String, first: PixelPoint, second: PixelPoint, gesture: u64 },
    MeasureWidths { reference: u64 },
    RemoveSkeleton,
    WrapBones,
    MoveCageHandle { reference: u64, bone: String, ring: usize, side: String, at: PixelPoint, gesture: u64 },
    AddCageRing { bone: String, along: f32 },
    RemoveCageRing { bone: String, ring: usize },
    RemoveBoneCage { bone: String },
    SetView { reference: u64, view: String },
    SetPlacement { reference: u64, height_metres: f64, u: f64, v: f64, flip: bool, gesture: Option<u64> },
    RemoveReference { reference: u64 },
}

const PREFIX: &str = "reference.";
const SEPARATOR: char = ',';

struct CommandWords {
    words: Vec<String>,
}

impl CommandWords {
    fn new() -> Self {
        Self { words: Vec::new() }
    }

    fn number(mut self, number: impl ToString) -> Self {
        self.words.push(number.to_string());
        self
    }

    fn point(self, point: PixelPoint) -> Self {
        self.number(point.x).number(point.y)
    }

    fn target(self, target: OutlineTarget) -> Self {
        self.number(target.part).number(target.reference)
    }

    fn joined(self, name: &str) -> String {
        format!("{PREFIX}{name}:{}", self.words.join(&SEPARATOR.to_string()))
    }
}

struct CommandReader<'id> {
    words: std::str::Split<'id, char>,
}

impl<'id> CommandReader<'id> {
    fn word(&mut self) -> Option<&'id str> {
        self.words.next()
    }

    fn whole(&mut self) -> Option<u64> {
        self.word()?.parse().ok()
    }

    fn index(&mut self) -> Option<usize> {
        self.word()?.parse().ok()
    }

    fn real(&mut self) -> Option<f32> {
        self.word()?.parse().ok()
    }

    fn wide_real(&mut self) -> Option<f64> {
        self.word()?.parse().ok()
    }

    fn flag(&mut self) -> Option<bool> {
        self.word()?.parse().ok()
    }

    fn text(&mut self) -> Option<String> {
        self.word().filter(|word| !word.is_empty()).map(str::to_owned)
    }

    fn point(&mut self) -> Option<PixelPoint> {
        Some(PixelPoint::new(self.real()?, self.real()?))
    }

    fn target(&mut self) -> Option<OutlineTarget> {
        Some(OutlineTarget { part: self.whole()?, reference: self.whole()? })
    }

    fn finished<Command>(mut self, command: Command) -> Option<Command> {
        self.words.next().is_none().then_some(command)
    }
}

fn outline_point_words(words: CommandWords, point: &OutlinePoint) -> CommandWords {
    words.point(point.anchor).point(point.handle_in).point(point.handle_out)
}

impl ReferenceCommand {
    pub fn operator_id(&self) -> String {
        let words = CommandWords::new();

        match self {
            Self::ClearOutline { target } => words.target(*target).joined("clear_outline"),
            Self::StartOutline { target, at, gesture } => {
                words.target(*target).point(*at).number(gesture).joined("start_outline")
            }
            Self::InsertPoint { target, index, at, gesture } => {
                words.target(*target).number(index).point(*at).number(gesture).joined("insert_point")
            }
            Self::SetPoint { target, index, point, gesture } => {
                outline_point_words(words.target(*target).number(index), point).number(gesture).joined("set_point")
            }
            Self::RemovePoint { target, index, gesture } => {
                words.target(*target).number(index).number(gesture).joined("remove_point")
            }
            Self::CloseOutline { target, gesture } => words.target(*target).number(gesture).joined("close_outline"),
            Self::AutoOutline { target } => words.target(*target).joined("auto_outline"),
            Self::AutoOutlineBox { target, corner, opposite } => {
                words.target(*target).point(*corner).point(*opposite).joined("auto_outline_box")
            }
            Self::EditCutout { target, mode, lasso } => lasso
                .iter()
                .fold(words.target(*target).number(mode.word()), |words, point| words.point(*point))
                .joined("edit_cutout"),
            Self::SnapToEdges { target } => words.target(*target).joined("snap_to_edges"),
            Self::MagneticSegment { target, from, to } => {
                words.target(*target).point(*from).point(*to).joined("magnetic_segment")
            }
            Self::InsertSnappedPoint { target, index, at } => {
                words.target(*target).number(index).point(*at).joined("insert_snapped_point")
            }
            Self::RefineOutline { target } => words.target(*target).joined("refine_outline"),
            Self::SetBackgroundHidden { reference, hidden } => {
                words.number(reference).number(hidden).joined("background_hidden")
            }
            Self::Align { reference, guides, gesture } => words
                .number(reference)
                .number(guides.top)
                .number(guides.bottom)
                .number(guides.center)
                .number(guides.height_metres)
                .number(gesture)
                .joined("align"),
            Self::AutoAlign { height_metres } => {
                words.number(height_metres.map_or(String::new(), |height| height.to_string())).joined("auto_align")
            }
            Self::SetAlignedHeight { height_metres } => words.number(height_metres).joined("aligned_height"),
            Self::SetJointMark { reference, joint, at, gesture } => {
                let words = words.number(reference).number(joint).number(gesture);

                match at {
                    Some(at) => words.point(*at).joined("joint_mark"),
                    None => words.joined("joint_unmark"),
                }
            }
            Self::SetJointWidth { reference, joint, first, second, gesture } => {
                words.number(reference).number(joint).point(*first).point(*second).number(gesture).joined("joint_width")
            }
            Self::MeasureWidths { reference } => words.number(reference).joined("measure_widths"),
            Self::RemoveSkeleton => format!("{PREFIX}remove_skeleton"),
            Self::WrapBones => format!("{PREFIX}wrap_bones"),
            Self::MoveCageHandle { reference, bone, ring, side, at, gesture } => words
                .number(reference)
                .number(bone)
                .number(ring)
                .number(side)
                .point(*at)
                .number(gesture)
                .joined("cage_handle"),
            Self::AddCageRing { bone, along } => words.number(bone).number(along).joined("add_cage_ring"),
            Self::RemoveCageRing { bone, ring } => words.number(bone).number(ring).joined("remove_cage_ring"),
            Self::RemoveBoneCage { bone } => words.number(bone).joined("remove_bone_cage"),
            Self::SetView { reference, view } => words.number(reference).number(view).joined("view"),
            Self::SetPlacement { reference, height_metres, u, v, flip, gesture } => words
                .number(reference)
                .number(height_metres)
                .number(u)
                .number(v)
                .number(flip)
                .number(gesture.map_or(String::new(), |gesture| gesture.to_string()))
                .joined("placement"),
            Self::RemoveReference { reference } => words.number(reference).joined("remove_reference"),
        }
    }

    pub fn parse(operator_id: &str) -> Option<Self> {
        let rest = words_after(operator_id, &["reference"], '.')?;

        match rest {
            "remove_skeleton" => return Some(Self::RemoveSkeleton),
            "wrap_bones" => return Some(Self::WrapBones),
            _ => {}
        }

        let (name, arguments) = rest.split_once(':')?;
        let mut reader = CommandReader { words: arguments.split(SEPARATOR) };

        let command = match name {
            "clear_outline" => Self::ClearOutline { target: reader.target()? },
            "start_outline" => {
                Self::StartOutline { target: reader.target()?, at: reader.point()?, gesture: reader.whole()? }
            }
            "insert_point" => Self::InsertPoint {
                target: reader.target()?,
                index: reader.index()?,
                at: reader.point()?,
                gesture: reader.whole()?,
            },
            "set_point" => {
                let target = reader.target()?;
                let index = reader.index()?;
                let (anchor, handle_in, handle_out) = (reader.point()?, reader.point()?, reader.point()?);
                let point = OutlinePoint { anchor, handle_in, handle_out, mirrored: false };

                Self::SetPoint { target, index, point, gesture: reader.whole()? }
            }
            "remove_point" => {
                Self::RemovePoint { target: reader.target()?, index: reader.index()?, gesture: reader.whole()? }
            }
            "close_outline" => Self::CloseOutline { target: reader.target()?, gesture: reader.whole()? },
            "auto_outline" => Self::AutoOutline { target: reader.target()? },
            "auto_outline_box" => {
                Self::AutoOutlineBox { target: reader.target()?, corner: reader.point()?, opposite: reader.point()? }
            }
            "edit_cutout" => {
                let target = reader.target()?;
                let mode = CutoutMode::of_word(reader.word()?)?;
                let mut lasso = Vec::new();

                while let Some(x) = reader.word() {
                    lasso.push(PixelPoint::new(x.parse().ok()?, reader.real()?));
                }

                return Some(Self::EditCutout { target, mode, lasso });
            }
            "snap_to_edges" => Self::SnapToEdges { target: reader.target()? },
            "magnetic_segment" => {
                Self::MagneticSegment { target: reader.target()?, from: reader.point()?, to: reader.point()? }
            }
            "insert_snapped_point" => {
                Self::InsertSnappedPoint { target: reader.target()?, index: reader.index()?, at: reader.point()? }
            }
            "refine_outline" => Self::RefineOutline { target: reader.target()? },
            "background_hidden" => Self::SetBackgroundHidden { reference: reader.whole()?, hidden: reader.flag()? },
            "align" => {
                let reference = reader.whole()?;
                let guides = GuidesShown {
                    top: reader.real()?,
                    bottom: reader.real()?,
                    center: reader.real()?,
                    height_metres: reader.real()?,
                };

                Self::Align { reference, guides, gesture: reader.whole()? }
            }
            "auto_align" => Self::AutoAlign { height_metres: reader.word()?.parse().ok() },
            "aligned_height" => Self::SetAlignedHeight { height_metres: reader.real()? },
            "joint_mark" => Self::SetJointMark {
                reference: reader.whole()?,
                joint: reader.text()?,
                gesture: reader.whole()?,
                at: Some(reader.point()?),
            },
            "joint_unmark" => Self::SetJointMark {
                reference: reader.whole()?,
                joint: reader.text()?,
                gesture: reader.whole()?,
                at: None,
            },
            "joint_width" => Self::SetJointWidth {
                reference: reader.whole()?,
                joint: reader.text()?,
                first: reader.point()?,
                second: reader.point()?,
                gesture: reader.whole()?,
            },
            "measure_widths" => Self::MeasureWidths { reference: reader.whole()? },
            "cage_handle" => Self::MoveCageHandle {
                reference: reader.whole()?,
                bone: reader.text()?,
                ring: reader.index()?,
                side: reader.text()?,
                at: reader.point()?,
                gesture: reader.whole()?,
            },
            "add_cage_ring" => Self::AddCageRing { bone: reader.text()?, along: reader.real()? },
            "remove_cage_ring" => Self::RemoveCageRing { bone: reader.text()?, ring: reader.index()? },
            "remove_bone_cage" => Self::RemoveBoneCage { bone: reader.text()? },
            "view" => Self::SetView { reference: reader.whole()?, view: reader.text()? },
            "placement" => Self::SetPlacement {
                reference: reader.whole()?,
                height_metres: reader.wide_real()?,
                u: reader.wide_real()?,
                v: reader.wide_real()?,
                flip: reader.flag()?,
                gesture: reader.word()?.parse().ok(),
            },
            "remove_reference" => Self::RemoveReference { reference: reader.whole()? },
            _ => return None,
        };

        reader.finished(command)
    }
}
