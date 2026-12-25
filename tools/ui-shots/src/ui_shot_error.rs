use std::path::PathBuf;

use melyth_interface::glyph_atlas::glyph_atlas_error::GlyphAtlasError;
use melyth_interface::render_interface_painter::interface_painter_error::InterfacePainterError;
use melyth_render_core::interface_icons::interface_icons_error::InterfaceIconsError;

#[derive(Debug, thiserror::Error)]
pub enum UiShotError {
    #[error("this machine has no Metal adapter, so no interface piece can be painted here")]
    NoMetalAdapter,
    #[error("the Metal adapter refused a device for the interface painter: {reason}")]
    DeviceRefused { reason: String },
    #[error("the painted target could not be read back from the GPU: {reason}")]
    UnreadableTarget { reason: String },
    #[error("the interface font could not be opened as a glyph atlas: {source}")]
    UnusableInterfaceFont { source: GlyphAtlasError },
    #[error("an icon could not be rasterised from the icon pack: {0}")]
    UnrasterisableIcon(#[from] InterfaceIconsError),
    #[error("the painter refused the icon atlas: {source}")]
    RefusedIconAtlas { source: InterfacePainterError },
    #[error("could not make the shot directory {path}: {source}")]
    UnmakeableDirectory { path: PathBuf, source: std::io::Error },
    #[error("could not encode the shot {path} as a PNG: {source}")]
    UnencodableShot { path: PathBuf, source: png::EncodingError },
    #[error("could not write the shot {path}: {source}")]
    UnwritableShot { path: PathBuf, source: std::io::Error },
    #[error(
        "the 3D viewport header bar is not the first full-width box of the chrome draw list, so the header strip has no height to crop to"
    )]
    MissingHeaderBar,
    #[error("no button in the 3D viewport header carries a tooltip, so no tooltip can be shown over one")]
    NoHeaderTooltip,
    #[error("the reference application is not installed at {path}, so no reference side can be produced")]
    MissingReferenceApp { path: PathBuf },
    #[error("could not write the reference probe {path}: {source}")]
    UnwritableProbe { path: PathBuf, source: std::io::Error },
    #[error("could not run the reference application {path}: {source}")]
    UnrunnableReference { path: PathBuf, source: std::io::Error },
    #[error("the reference application printed no reading at all ({status})")]
    SilentReference { status: String },
    #[error("could not write the pair record {path}: {source}")]
    UnwritableRecord { path: PathBuf, source: std::io::Error },
    #[error("{count} pair(s) differ from the reference or could not be proved; read the catalogue")]
    PairsNeedAttention { count: usize },
    #[error("no interface piece is named {name}. The pieces are: {known}")]
    UnknownPiece { name: String, known: String },
    #[error("ui-shots takes a piece name or --all, and optionally --out <directory>. The pieces are: {known}")]
    NoPieceAsked { known: String },
    #[error("--out takes a directory")]
    NoOutputDirectory,
    #[error("`open` refused to launch the background copy of the reference ({status})")]
    UnopenedReference { status: String },
    #[error("no capture plan is written for the piece {piece}, so its reference side stays numbers against numbers")]
    NoCapturePlan { piece: String },
    #[error(
        "the background copy of the reference never wrote its window handoff at {path}, so its window could not be found"
    )]
    SilentReferenceWindow { path: PathBuf },
    #[error("the background copy of the reference has no on-screen window to capture (staging said: {staged})")]
    NoReferenceWindow { staged: String },
    #[error("could not run screencapture: {source}")]
    UnrunnableCapture { source: std::io::Error },
    #[error("screencapture refused window {window} ({status})")]
    UncapturedWindow { window: String, status: String },
    #[error("could not read the captured picture {path}: {source}")]
    UnreadablePicture { path: PathBuf, source: std::io::Error },
    #[error("could not decode the captured picture {path}: {source}")]
    UndecodablePicture { path: PathBuf, source: png::DecodingError },
    #[error("the crop asked of the captured picture {path} has no pixels in it")]
    EmptyCrop { path: PathBuf },
}
