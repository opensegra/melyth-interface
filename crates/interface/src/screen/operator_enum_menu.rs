use melyth_action_values::operator_connection::OperatorId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorEnumMenu {
    pub operator: OperatorId,
    pub title: &'static str,
    pub field: &'static str,
    pub dynamic: bool,
    pub items: &'static [(&'static str, &'static str)],
}
