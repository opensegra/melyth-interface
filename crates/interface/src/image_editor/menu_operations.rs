use crate::hit_path::pressed_operation::PressedOperation;
use crate::image_editor::image_editor_shown::ImageSourceShown;
use crate::image_editor::image_menu_effect::{
    LocalToggle, MenuContext, MenuEffect, MenuItemState, applied, tool_toggle,
};
use crate::image_editor::image_menu_item::{ImageMenuFamily, ImageMenuItem};
use crate::image_editor::image_tool_field::ImageToolField;
use crate::image_editor::image_view_actions::ImageViewAction;
use crate::image_editor::uv_editor_tools::BoxPurpose;
use crate::image_editor::uv_menu_effects::uv_effect;
use crate::layout::region_frame::RegionType;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_action_values::rigging::preferences::defaults::local_unpacking;
use melyth_actions::actions_paint::PaintAction;
use melyth_actions::data::FileAction;
use melyth_actions::interface::InterfaceAction;
use melyth_actions::operator_ids::Action;
use melyth_actions::production::production_action::ProductionAction;

fn host(operator: OperatorId, word: Option<ChoiceWord>) -> MenuEffect {
    MenuEffect::Host(PressedOperation::of_choice(
        operator,
        word.map_or_else(OperatorChoice::default, OperatorChoice::of_word),
    ))
}

fn file(action: FileAction) -> MenuEffect {
    applied(Action::File(action))
}

fn invert(image: u64, channels: [bool; 4]) -> MenuEffect {
    let [invert_r, invert_g, invert_b, invert_a] = channels;

    file(FileAction::InvertImage { image, invert_r, invert_g, invert_b, invert_a })
}

fn image_effect(menu_item: ImageMenuItem, image: u64) -> Option<MenuEffect> {
    let effect = match menu_item {
        ImageMenuItem::ImageReload => file(FileAction::ReloadImage { image }),
        ImageMenuItem::ImageSave => file(FileAction::SaveImage { image }),
        ImageMenuItem::ImageSaveSequence => file(FileAction::SaveImageSequence { image }),
        ImageMenuItem::ImagePack => file(FileAction::PackImage { image }),
        ImageMenuItem::ImageUnpack => file(FileAction::UnpackImage { image, method: local_unpacking() }),
        ImageMenuItem::PaletteExtractFromImage => {
            applied(Action::Paint(PaintAction::ExtractPaletteFromImage { image }))
        }
        ImageMenuItem::ImageInvertInvertBInvertGInvertR => invert(image, [true, true, true, false]),
        ImageMenuItem::ImageInvertInvertR => invert(image, [true, false, false, false]),
        ImageMenuItem::ImageInvertInvertG => invert(image, [false, true, false, false]),
        ImageMenuItem::ImageInvertInvertB => invert(image, [false, false, true, false]),
        ImageMenuItem::ImageInvertInvertA => invert(image, [false, false, false, true]),
        ImageMenuItem::ImageFlipUseFlipX => file(FileAction::FlipImage { image, use_flip_x: true, use_flip_y: false }),
        ImageMenuItem::ImageFlipUseFlipY => file(FileAction::FlipImage { image, use_flip_x: false, use_flip_y: true }),
        ImageMenuItem::ImageRotateOrthogonal => file(FileAction::RotateImageOrthogonal { image, degrees: 90 }),
        ImageMenuItem::ImageRotateOrthogonal270 => file(FileAction::RotateImageOrthogonal { image, degrees: 270 }),
        ImageMenuItem::ImageRotateOrthogonal180 => file(FileAction::RotateImageOrthogonal { image, degrees: 180 }),
        ImageMenuItem::ImageResize => MenuEffect::ResizeImage,
        _ => return None,
    };

    Some(effect)
}

fn zoom_ratio(numerator: f64, denominator: f64) -> MenuEffect {
    MenuEffect::View(ImageViewAction::ZoomRatio { numerator, denominator })
}

fn view_effect(menu_item: ImageMenuItem, context: &MenuContext<'_>) -> Option<MenuEffect> {
    let effect = match menu_item {
        ImageMenuItem::ImageViewZoomRatio18 => zoom_ratio(1.0, 8.0),
        ImageMenuItem::ImageViewZoomRatio14 => zoom_ratio(1.0, 4.0),
        ImageMenuItem::ImageViewZoomRatio12 => zoom_ratio(1.0, 2.0),
        ImageMenuItem::ImageViewZoomRatio11 => zoom_ratio(1.0, 1.0),
        ImageMenuItem::ImageViewZoomRatio21 => zoom_ratio(2.0, 1.0),
        ImageMenuItem::ImageViewZoomRatio41 => zoom_ratio(4.0, 1.0),
        ImageMenuItem::ImageViewZoomRatio81 => zoom_ratio(8.0, 1.0),
        ImageMenuItem::ImageViewAll => MenuEffect::View(ImageViewAction::FrameAll),
        ImageMenuItem::ImageViewSelected => MenuEffect::View(ImageViewAction::FrameSelected),
        ImageMenuItem::ImageViewAllFitView => MenuEffect::View(ImageViewAction::ZoomToFit),
        ImageMenuItem::ImageViewCenterCursor => MenuEffect::View(ImageViewAction::CentreCursor),
        ImageMenuItem::ImageViewCursorCenter => MenuEffect::View(ImageViewAction::CursorCentre),
        ImageMenuItem::ImageViewZoomIn => MenuEffect::View(ImageViewAction::ZoomIn),
        ImageMenuItem::ImageViewZoomOut => MenuEffect::View(ImageViewAction::ZoomOut),
        ImageMenuItem::PropertyShowRegionUi => MenuEffect::Toggle(LocalToggle::Sidebar),
        ImageMenuItem::PropertyShowRegionToolbar => MenuEffect::Toggle(LocalToggle::Toolbar),
        ImageMenuItem::PropertyShowRegionToolHeader => MenuEffect::Toggle(LocalToggle::ToolSettings),
        ImageMenuItem::PropertyShowMetadata => MenuEffect::Toggle(LocalToggle::Metadata),
        ImageMenuItem::PropertyShowUvLocalView => {
            tool_toggle(ImageToolField::UvShowSameImage, !context.snapshot.uv_tools.show_same_image)
        }
        ImageMenuItem::PropertyUseRealtimeUpdate => applied(Action::Production(ProductionAction::RealtimeUpdateSet {
            area: context.area_key.to_owned(),
            use_realtime_update: context.snapshot.holds_other_areas_during_drag,
        })),
        ImageMenuItem::ImageViewZoomBorder => MenuEffect::Box(BoxPurpose::Zoom),
        ImageMenuItem::ImageRenderBorder => MenuEffect::Box(BoxPurpose::RenderRegion),
        ImageMenuItem::ImageClearRenderBorder => applied(Action::Interface(InterfaceAction::ClearRenderRegion)),
        ImageMenuItem::ImageCycleRenderSlot => {
            applied(Action::Interface(InterfaceAction::CycleRenderSlot { reverse: false }))
        }
        ImageMenuItem::ImageCycleRenderSlotReverse => {
            applied(Action::Interface(InterfaceAction::CycleRenderSlot { reverse: true }))
        }
        ImageMenuItem::ImageNew => MenuEffect::NewImage,
        ImageMenuItem::ImageReadViewlayers => MenuEffect::OpenCachedRender,
        ImageMenuItem::ImageSaveAllModified => file(FileAction::SaveAllModifiedImages),
        _ => return None,
    };

    Some(effect)
}

fn host_effect(menu_item: ImageMenuItem) -> MenuEffect {
    match menu_item {
        ImageMenuItem::PropertyShowRegionHud => {
            MenuEffect::Host(PressedOperation::ToggleAreaRegion { region: RegionType::Hud })
        }
        ImageMenuItem::ImageOpen => host(OperatorId::IMAGE_OPEN, None),
        ImageMenuItem::ImageReplace => host(OperatorId::IMAGE_REPLACE, None),
        ImageMenuItem::ImageExternalEdit => host(OperatorId::IMAGE_EXTERNAL_EDIT, None),
        ImageMenuItem::ImageClipboardCopy => host(OperatorId::IMAGE_CLIPBOARD_COPY, None),
        ImageMenuItem::ImageClipboardPaste => host(OperatorId::IMAGE_CLIPBOARD_PASTE, None),
        ImageMenuItem::ImageSaveAs => host(OperatorId::IMAGE_SAVE_AS, None),
        ImageMenuItem::ImageSaveAsCopy => host(OperatorId::IMAGE_SAVE_AS, Some(ChoiceWord::Copy)),
        ImageMenuItem::UvExportLayout => host(OperatorId::UV_EXPORT_LAYOUT, None),
        ImageMenuItem::ScreenAreaSplit => host(OperatorId::SCREEN_AREA_SPLIT, None),
        ImageMenuItem::ScreenAreaSplitVertical => host(OperatorId::SCREEN_AREA_SPLIT, Some(ChoiceWord::Vertical)),
        ImageMenuItem::ScreenScreenFullArea => host(OperatorId::SCREEN_SCREEN_FULL_AREA, None),
        ImageMenuItem::ScreenScreenFullAreaUseHidePanels => {
            host(OperatorId::SCREEN_SCREEN_FULL_AREA, Some(ChoiceWord::UseHidePanels))
        }
        ImageMenuItem::ScreenAreaDupli => host(OperatorId::SCREEN_AREA_DUPLI, None),
        ImageMenuItem::ScreenAreaClose => host(OperatorId::SCREEN_AREA_CLOSE, None),
        _ => MenuEffect::Unavailable,
    }
}

pub fn menu_effect(menu_item: ImageMenuItem, context: &MenuContext<'_>) -> MenuEffect {
    if let Some(effect) = view_effect(menu_item, context) {
        return effect;
    }
    if let Some(image) = context.settings.image
        && let Some(effect) = image_effect(menu_item, image)
    {
        return effect;
    }
    if context.snapshot.shows_uv_editing()
        && let Some(effect) = uv_effect(menu_item, context)
    {
        return effect;
    }

    host_effect(menu_item)
}

pub fn menu_item_listed(menu_item: ImageMenuItem, context: &MenuContext<'_>) -> bool {
    let snapshot = context.snapshot;
    let details = snapshot.details.as_ref();

    match menu_item {
        ImageMenuItem::ImageRenderBorder
        | ImageMenuItem::ImageClearRenderBorder
        | ImageMenuItem::ImageCycleRenderSlot
        | ImageMenuItem::ImageCycleRenderSlotReverse => snapshot.shows_render(),
        ImageMenuItem::ImageReplace | ImageMenuItem::ImageReload => !snapshot.shows_render(),
        ImageMenuItem::ImageUnpack => details.is_some_and(|found| found.is_packed && !found.filepath.is_empty()),
        ImageMenuItem::ImagePack => details.is_some_and(|found| !found.is_packed),
        ImageMenuItem::ImageSaveSequence => details.is_some_and(|found| found.source == ImageSourceShown::Sequence),
        _ => true,
    }
}

pub fn menu_item_state(menu_item: ImageMenuItem, context: &MenuContext<'_>) -> MenuItemState {
    let settings = context.settings;
    let snapshot = context.snapshot;
    let has_image = snapshot.picture.is_some();
    let toggled = |on: bool| MenuItemState { on: Some(on), enabled: true };
    let enabled = |enabled: bool| MenuItemState { on: None, enabled };
    let details = snapshot.details.as_ref();

    match menu_item {
        ImageMenuItem::PropertyShowRegionUi => toggled(settings.shows_sidebar),
        ImageMenuItem::PropertyShowRegionToolbar => toggled(settings.shows_toolbar),
        ImageMenuItem::PropertyShowRegionToolHeader => toggled(settings.shows_tool_settings),
        ImageMenuItem::PropertyShowMetadata => toggled(settings.shows_metadata),
        ImageMenuItem::PropertyShowUvLocalView => toggled(snapshot.uv_tools.show_same_image),
        ImageMenuItem::PropertyUseRealtimeUpdate => toggled(!snapshot.holds_other_areas_during_drag),
        ImageMenuItem::PropertyLockBounds => toggled(settings.locks_bounds),
        ImageMenuItem::PropertyUseLiveUnwrap => toggled(settings.live_unwrap),
        ImageMenuItem::PropertyUseUvCustomRegion => toggled(snapshot.uv_tools.use_custom_region),
        ImageMenuItem::ImageSaveSequence => {
            enabled(details.is_some_and(|found| found.source == ImageSourceShown::Sequence))
        }
        ImageMenuItem::ImageRenderBorder
        | ImageMenuItem::ImageClearRenderBorder
        | ImageMenuItem::ImageCycleRenderSlot
        | ImageMenuItem::ImageCycleRenderSlotReverse => enabled(true),
        ImageMenuItem::ImageSave => enabled(
            details.is_some_and(|found| !found.filepath.is_empty() && found.source != ImageSourceShown::Generated),
        ),
        ImageMenuItem::ImagePack => enabled(details.is_some_and(|found| !found.is_packed)),
        ImageMenuItem::ImageUnpack => enabled(details.is_some_and(|found| found.is_packed)),
        ImageMenuItem::ImageNew
        | ImageMenuItem::ImageOpen
        | ImageMenuItem::ImageReadViewlayers
        | ImageMenuItem::ImageSaveAllModified
        | ImageMenuItem::ImageClipboardPaste => enabled(true),
        ImageMenuItem::ImageViewSelected => enabled(snapshot.shows_uv_editing()),
        _ => match menu_item.family() {
            ImageMenuFamily::Image | ImageMenuFamily::Palette => enabled(has_image),
            ImageMenuFamily::Uv | ImageMenuFamily::Transform => enabled(snapshot.shows_uv_editing()),
            ImageMenuFamily::Property | ImageMenuFamily::Screen => enabled(true),
        },
    }
}
