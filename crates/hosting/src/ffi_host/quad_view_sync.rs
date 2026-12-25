use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_actions::render_gpu_core::AxisView;
use melyth_actions::render_gpu_core::view_clipping::box_clip_planes;
use melyth_interface_orchestrator::ffi_view::view::quad_views::QUAD_SIDES;

pub fn quad_owner_of(melyth: &MelythEngine, view: u32) -> Option<u32> {
    let shown = melyth.views.get(&view)?;

    match shown.quad_links.owner {
        Some(owner) => Some(owner),
        None => shown.quad_links.sides.iter().any(Option::is_some).then_some(view),
    }
}

pub fn side_views_of(melyth: &MelythEngine, owner: u32) -> Vec<(usize, u32)> {
    melyth.views.get(&owner).map_or_else(Vec::new, |shown| {
        shown.quad_links.sides.iter().enumerate().filter_map(|(index, side)| side.map(|view| (index, view))).collect()
    })
}

pub fn mirror_quad_settings(melyth: &mut MelythEngine, owner: u32) {
    let Some(user) = melyth.views.get(&owner) else { return };

    let (overlays, types, shading) = (user.scene_options.overlays, user.object_types(), user.chosen_shading.clone());

    for (_, side) in side_views_of(melyth, owner) {
        if let Some(shown) = melyth.views.get_mut(&side) {
            shown.set_overlays(overlays);
            shown.set_object_types(types);

            if shown.chosen_shading != shading {
                shown.set_shading(shading.clone());
            }
        }
    }
}

pub fn lock_to_side(melyth: &mut MelythEngine, owner: u32, side: u32, axis: AxisView, locks_rotation: bool) {
    let Some(user_camera) = melyth.views.get(&owner).map(|user| user.camera) else { return };
    let Some(shown) = melyth.views.get_mut(&side) else { return };

    let (object, cursor, _) = shown.lock_settings();

    shown.camera = shown.camera.box_synced_with(&user_camera, true);
    shown.set_lock(object, cursor, false);
    shown.look_from(axis, false, true, false);
    shown.camera.orthographic = true;
    shown.set_lock(object, cursor, locks_rotation);
}

pub fn apply_box_clip(melyth: &mut MelythEngine, owner: u32) {
    let Some(settings) = melyth.views.get(&owner).map(|user| user.quad_view) else { return };

    let sides = side_views_of(melyth, owner);
    let view_at = |index: usize| sides.iter().find(|(at, _)| *at == index).map(|(_, view)| *view);
    let (Some(front), Some(top)) = (view_at(0), view_at(1)) else { return };

    let side_of = |view: u32| melyth.views.get(&view).map(|shown| (shown.camera, shown.size_pixels()));
    let clips = settings.locks_rotation && settings.syncs_view && settings.clips_contents;
    let planes = match (clips, side_of(top), side_of(front)) {
        (true, Some((top_camera, top_size)), Some((front_camera, front_size))) => {
            Some(box_clip_planes(&top_camera, top_size, &front_camera, front_size))
        }
        _ => None,
    };

    for (_, side) in sides {
        if let Some(shown) = melyth.views.get_mut(&side) {
            shown.set_clip_planes(planes);
        }
    }
}

pub fn sync_quad_from(melyth: &mut MelythEngine, source: u32, whole: bool) -> bool {
    let Some(owner) = quad_owner_of(melyth, source) else { return false };
    let Some(settings) = melyth.views.get(&owner).map(|user| user.quad_view) else { return false };
    let Some(source_camera) = melyth.views.get(&source).map(|shown| shown.camera) else { return false };

    if settings.locks_rotation && settings.syncs_view {
        for (_, side) in side_views_of(melyth, owner) {
            if side != source
                && let Some(shown) = melyth.views.get_mut(&side)
            {
                shown.camera = shown.camera.box_synced_with(&source_camera, whole);
            }
        }
    }

    apply_box_clip(melyth, owner);

    true
}

pub fn settle_quad_change(melyth: &mut MelythEngine, owner: u32, flags_before: [bool; 3]) {
    mirror_quad_settings(melyth, owner);

    if melyth.views.get(&owner).is_some_and(|user| user.quad_view.region_flags() != flags_before) {
        apply_quad_lock(melyth, owner);
    }
}

pub fn apply_quad_lock(melyth: &mut MelythEngine, owner: u32) {
    let Some(locks) = melyth.views.get(&owner).map(|user| user.quad_view.locks_rotation) else { return };

    for (index, side) in side_views_of(melyth, owner) {
        match (locks, QUAD_SIDES.get(index)) {
            (true, Some(axis)) => lock_to_side(melyth, side, side, *axis, true),
            _ => {
                if let Some(shown) = melyth.views.get_mut(&side) {
                    let (object, cursor, rotation) = shown.lock_settings();

                    if rotation {
                        shown.set_lock(object, cursor, false);
                    }
                }
            }
        }
    }

    if let Some((_, front)) = side_views_of(melyth, owner).first() {
        sync_quad_from(melyth, *front, false);
    }
}
