use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_interface::popup::popup_event::PopupEvent;
use melyth_interface::popup::popup_geometry::{PopupPlacement, SpecRect};
use melyth_interface::popup::popup_reply::{PopupId, StackReply};
use melyth_interface::popup::popup_spec::{PopupContent, PopupSpec};
use melyth_interface::popup::popup_stack::PopupStack;

pub const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
pub const SCREEN_WIDTH_POINTS: f32 = 1440.0;
pub const SCREEN_HEIGHT_POINTS: f32 = 900.0;

pub type TestOutcome = Result<(), Box<dyn std::error::Error>>;

pub fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

pub fn screen() -> SpecRect {
    SpecRect { x: 0.0, y: 0.0, width: SCREEN_WIDTH_POINTS, height: SCREEN_HEIGHT_POINTS }
}

pub fn at(x: f32, y: f32) -> SpecRect {
    SpecRect { x, y, width: 0.0, height: 0.0 }
}

pub fn spec_of(content: PopupContent, anchor: SpecRect, placement: PopupPlacement) -> PopupSpec {
    PopupSpec {
        anchor,
        confine: screen(),
        placement,
        opened_seconds: 0.0,
        closes_on_leave: false,
        anchor_shows_text: true,
        content,
    }
}

pub fn open_in(
    stack: &mut PopupStack,
    atlas: &mut GlyphAtlas,
    spec: PopupSpec,
) -> Result<(PopupId, StackReply), Box<dyn std::error::Error>> {
    Ok(stack.open(spec, atlas)?)
}

pub fn moved(x: f32, y: f32) -> PopupEvent {
    PopupEvent::Region(RegionEvent::PointerMoved { point: RegionPoint { x, y }, modifiers: KeyModifiers::default() })
}

pub fn pressed(x: f32, y: f32) -> PopupEvent {
    pressed_with(x, y, LogicalPointerButton::Primary)
}

pub fn pressed_with(x: f32, y: f32, button: LogicalPointerButton) -> PopupEvent {
    PopupEvent::Region(RegionEvent::PointerPressed {
        point: RegionPoint { x, y },
        button,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    })
}

pub fn released(x: f32, y: f32) -> PopupEvent {
    released_with(x, y, LogicalPointerButton::Primary)
}

pub fn released_with(x: f32, y: f32, button: LogicalPointerButton) -> PopupEvent {
    PopupEvent::Region(RegionEvent::PointerReleased {
        point: RegionPoint { x, y },
        button,
        modifiers: KeyModifiers::default(),
    })
}

pub fn ticked() -> PopupEvent {
    PopupEvent::FrameTick
}

pub fn key(name: &str) -> PopupEvent {
    PopupEvent::Region(RegionEvent::KeyPressed { key: name.to_owned(), modifiers: KeyModifiers::default() })
}

pub fn key_with(name: &str, modifiers: KeyModifiers) -> PopupEvent {
    PopupEvent::Region(RegionEvent::KeyPressed { key: name.to_owned(), modifiers })
}

pub fn typed(text: &str) -> PopupEvent {
    PopupEvent::Region(RegionEvent::TextTyped { text: text.to_owned() })
}

pub fn scrolled(x: f32, y: f32, delta_y_points: f32) -> PopupEvent {
    PopupEvent::Region(RegionEvent::Scrolled { point: RegionPoint { x, y }, delta_x_points: 0.0, delta_y_points })
}

pub fn target_centre(
    stack: &mut PopupStack,
    atlas: &mut GlyphAtlas,
    control_id: &str,
) -> Result<RegionPoint, Box<dyn std::error::Error>> {
    let targets = stack.targets(atlas);
    let (_, target) = targets
        .iter()
        .find(|(_, target)| target.control_id == control_id)
        .ok_or_else(|| format!("no target {control_id}"))?;

    Ok(RegionPoint { x: target.rect.x + target.rect.width * 0.5, y: target.rect.y + target.rect.height * 0.5 })
}
