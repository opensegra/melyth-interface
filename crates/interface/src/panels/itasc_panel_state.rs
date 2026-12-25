use melyth_action_values::rigging::data_blocks::armature_pose::IkSolver;
use melyth_action_values::rigging::data_blocks::armature_pose::ItascMode;
use melyth_action_values::rigging::data_blocks::armature_pose::ItascSolver;
use melyth_action_values::rigging::data_blocks::armature_pose::Pose;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct ItascPanelState {
    pub simulates: bool,
    pub fixed_steps: bool,
    pub damped: bool,
}

impl ItascPanelState {
    pub fn of(pose: &Pose) -> Option<ItascPanelState> {
        if pose.ik_solver != IkSolver::Itasc {
            return None;
        }

        Some(ItascPanelState {
            simulates: pose.itasc.mode == ItascMode::Simulation,
            fixed_steps: !pose.itasc.use_auto_step,
            damped: pose.itasc.solver == ItascSolver::Dls,
        })
    }

    pub fn state(self, posing: bool) -> &'static str {
        match (posing, self.simulates, self.fixed_steps, self.damped) {
            (true, true, true, true) => {
                "object=armature,mode=pose,iksolver=itasc,itasc=simulation,steps=fixed,solver=dls"
            }
            (true, true, true, false) => "object=armature,mode=pose,iksolver=itasc,itasc=simulation,steps=fixed",
            (true, true, false, true) => "object=armature,mode=pose,iksolver=itasc,itasc=simulation,solver=dls",
            (true, true, false, false) => "object=armature,mode=pose,iksolver=itasc,itasc=simulation",
            (true, false, _, true) => "object=armature,mode=pose,iksolver=itasc,solver=dls",
            (true, false, _, false) => "object=armature,mode=pose,iksolver=itasc",
            (false, true, true, true) => "object=armature,iksolver=itasc,itasc=simulation,steps=fixed,solver=dls",
            (false, true, true, false) => "object=armature,iksolver=itasc,itasc=simulation,steps=fixed",
            (false, true, false, true) => "object=armature,iksolver=itasc,itasc=simulation,solver=dls",
            (false, true, false, false) => "object=armature,iksolver=itasc,itasc=simulation",
            (false, false, _, true) => "object=armature,iksolver=itasc,solver=dls",
            (false, false, _, false) => "object=armature,iksolver=itasc",
        }
    }
}
