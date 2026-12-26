use super::*;
use melyth_action_values::asset_catalog::weak_reference::AssetWeakReference;
use melyth_actions::operator_ids::Action;
use melyth_interface::hit_path::region_event::LogicalPointerButton;
use melyth_interface::operations::pose_asset_press::{
    PoseAssetEdit, PoseAssetPress, blended_pose_action, is_pose_asset,
};
use melyth_interface::popup::popup_geometry::PopupPlacement;
use melyth_interface::popup::popup_spec::{PopupContent, PopupSpec};
use melyth_interface::popup::pose_asset_menu::{list_pose_rows, pose_shelf_menu};
use melyth_interface::popup::shelf_listing::pose_listing;
use melyth_interface::screen::melyth_popup_hosted::spec_rect;
use melyth_interface::window_bars::status_bar_snapshot::StatusHint;
use melyth_interface_orchestrator::pose_blend_drag::PoseBlendDrag;

const CANCEL_KEY: &str = "escape";
const CONFIRM_KEYS: [&str; 3] = ["return", "enter", "space"];
const ORIGINAL_KEY: &str = "tab";
const OVERSHOOT_KEY: &str = "e";
const REFUSED_BLEND: &str = "This pose asset cannot be blended into the selected armatures";

impl InterfaceSession {
    pub(super) fn ran_pose_asset_press(&mut self, press: &PoseAssetPress) -> bool {
        match press.edit {
            PoseAssetEdit::Blend { flipped, held } => self.started_pose_blend(press.asset.clone(), flipped, held),
            PoseAssetEdit::OpenMenu => self.opened_pose_asset_menu(&press.asset),
            PoseAssetEdit::OpenFile => {
                let file = self.listed_pose_file(&press.asset).unwrap_or_default();

                self.opened_asset_file(&press.asset, &file)
            }
            PoseAssetEdit::Apply { .. }
            | PoseAssetEdit::SelectBones { .. }
            | PoseAssetEdit::Modify(_)
            | PoseAssetEdit::Delete => press.action().is_some_and(|action| self.applied_pose_action(action)),
        }
    }

    fn listed_pose_file(&mut self, asset: &AssetWeakReference) -> Option<String> {
        let snapshot = self.melyth.engine.published_snapshot();
        let listing = snapshot.asset_listing(&pose_listing())?;

        listing.assets.iter().find(|listed| listed.weak_reference == *asset).map(|listed| listed.file_path.clone())
    }

    fn opened_pose_asset_menu(&mut self, asset: &AssetWeakReference) -> bool {
        let bounds = self.entry.screen.bounds();
        let anchor = self.last_pointer_point.map_or(bounds, |point| PointRect::new(point.x, point.y, 0.0, 0.0));
        let spec = PopupSpec {
            anchor: spec_rect(anchor),
            confine: spec_rect(bounds),
            placement: PopupPlacement::BelowAnchor,
            opened_seconds: 0.0,
            closes_on_leave: false,
            anchor_shows_text: false,
            content: PopupContent::MenuList(pose_shelf_menu(asset)),
        };

        self.popups.open(spec, &mut self.atlas).is_ok()
    }

    pub(super) fn listed_pose_rows(&self, spec: &mut PopupSpec) {
        let PopupContent::MenuList(menu) = &mut spec.content else { return };
        let Some(asset) = self.browsed_asset() else { return };

        if is_pose_asset(&asset.weak_reference) {
            list_pose_rows(menu, &asset.weak_reference);
        }
    }

    fn applied_pose_action(&mut self, action: Action) -> bool {
        if let Err(refusal) = self.melyth.engine.apply_action(action) {
            return self.reported_sentence("ERROR", refusal.to_string());
        }

        self.melyth.note_unpublished_change();
        self.refreshed_areas();

        true
    }

    fn started_pose_blend(&mut self, asset: AssetWeakReference, flipped: bool, held: bool) -> bool {
        let gesture = self.next_gizmo_gesture;
        let pointer = self.last_pointer_point.map(|point| point.x);

        self.next_gizmo_gesture += 1;
        self.previewed_pose_blend(PoseBlendDrag::started(asset, flipped, held, gesture, pointer));

        true
    }

    pub(super) fn responded_pose_blend(&mut self, event: &RegionEvent) -> bool {
        let Some(mut drag) = self.dialogs.pose_blend.take() else { return false };

        match event {
            RegionEvent::PointerMoved { point, modifiers } => {
                drag.note_control(modifiers.control);
                drag.move_to(point.x, modifiers.shift);
                self.previewed_pose_blend(drag);
            }
            RegionEvent::PointerReleased { button: LogicalPointerButton::Primary, .. } if drag.is_held() => {
                self.confirmed_pose_blend(drag);

                return false;
            }
            RegionEvent::PointerPressed { button: LogicalPointerButton::Primary, .. } => {
                self.confirmed_pose_blend(drag);
            }
            RegionEvent::PointerPressed { button: LogicalPointerButton::Secondary, .. } => {
                self.cancelled_pose_blend(&drag);
            }
            RegionEvent::KeyPressed { key, modifiers } => {
                drag.note_control(modifiers.control);
                self.pressed_pose_blend_key(drag, key);
            }
            RegionEvent::Resized { .. } | RegionEvent::PointerLeft => {
                self.dialogs.pose_blend = Some(drag);

                return false;
            }
            _ => self.dialogs.pose_blend = Some(drag),
        }

        true
    }

    fn pressed_pose_blend_key(&mut self, mut drag: PoseBlendDrag, key: &str) {
        if key == CANCEL_KEY {
            return self.cancelled_pose_blend(&drag);
        }
        if CONFIRM_KEYS.contains(&key) {
            return self.confirmed_pose_blend(drag);
        }

        match key {
            ORIGINAL_KEY => drag.toggle_original(),
            OVERSHOOT_KEY => drag.toggle_overshoot(),
            _ => {}
        }

        self.previewed_pose_blend(drag);
    }

    fn previewed_pose_blend(&mut self, drag: PoseBlendDrag) {
        if drag.shows_original() {
            self.melyth.engine.session().cancel_gesture(drag.gesture());
        } else if !self.melyth.engine.preview_pose_blend(drag.asset(), drag.factor(), drag.is_flipped(), drag.gesture())
        {
            self.cancelled_pose_blend(&drag);
            self.reported_sentence("ERROR", REFUSED_BLEND.to_owned());

            return;
        }

        self.dialogs.pose_blend = Some(drag);
        self.melyth.note_unpublished_change();
        self.refreshed_areas();
    }

    fn confirmed_pose_blend(&mut self, drag: PoseBlendDrag) {
        self.melyth.engine.session().cancel_gesture(drag.gesture());
        self.applied_pose_action(blended_pose_action(
            drag.asset().clone(),
            drag.factor(),
            drag.is_flipped(),
            drag.is_held(),
        ));
    }

    fn cancelled_pose_blend(&mut self, drag: &PoseBlendDrag) {
        self.melyth.engine.session().cancel_gesture(drag.gesture());
        self.melyth.note_unpublished_change();
        self.refreshed_areas();
    }

    pub(super) fn pose_blend_hints(&self) -> Option<Vec<StatusHint>> {
        let drag = self.dialogs.pose_blend.as_ref()?;
        let shown = if drag.shows_original() { "Show Blended Pose" } else { "Show Original Pose" };

        Some(vec![
            StatusHint::from_pair("Tab", shown),
            StatusHint::from_pair("move", &drag.status_text()),
            StatusHint::from_pair("E", "Overshoot"),
            StatusHint::from_pair("shift", "Precision"),
            StatusHint::from_pair("ctrl", "Flip Pose"),
            StatusHint::from_pair("click:left", "Confirm"),
            StatusHint::from_pair("click:right", "Cancel"),
        ])
    }
}
