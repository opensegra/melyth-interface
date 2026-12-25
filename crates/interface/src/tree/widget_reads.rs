use melyth_action_values::data_keys::DataKey;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WidgetReads {
    pub control_id: String,
    pub reads: Vec<DataKey>,
}
