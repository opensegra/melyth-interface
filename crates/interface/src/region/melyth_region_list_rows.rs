use melyth_actions::operator_ids::Action;

pub enum ListRowRequest {
    Action(Box<Action>),
    Property { path: String, index: i64 },
    Text { path: String, text: String },
}
