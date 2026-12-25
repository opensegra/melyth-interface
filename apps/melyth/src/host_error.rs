use melyth_engine_session::engine_session_error::EngineSessionError;
use melyth_hosting::animation_player::player_frame_reader::PlayerFrameError;
use melyth_interface::glyph_atlas::glyph_atlas_error::GlyphAtlasError;
use melyth_interface::render_interface_painter::interface_painter_error::InterfacePainterError;
use melyth_render_core::interface_icons::interface_icons_error::InterfaceIconsError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum HostError {
    #[error("a window can only be opened on the main thread")]
    NotTheMainThread,
    #[error("the window gave no drawing surface")]
    NoSurface,
    #[error("the painter could not be built for the window")]
    NoPainter,
    #[error("this machine has no GPU the interface can draw on")]
    NoGpu,
    #[error("the interface font could not be read: {0}")]
    NoFont(#[from] GlyphAtlasError),
    #[error("an icon could not be rasterised from the icon pack: {0}")]
    NoIcon(#[from] InterfaceIconsError),
    #[error("the offscreen shot could not be taken: {0}")]
    NoShot(#[from] crate::component_shot::ComponentShotError),
    #[error("the engine refused the interface: {0}")]
    EngineRefused(#[from] EngineSessionError),
    #[error("the painter refused the icon atlas: {0}")]
    NoIconAtlas(#[from] InterfacePainterError),
    #[error("the animation player could not open: {0}")]
    NoPlayer(#[from] PlayerFrameError),
}
