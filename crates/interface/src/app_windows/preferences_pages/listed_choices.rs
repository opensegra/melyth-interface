pub const CHOICES_SUFFIX: &str = ".choices";

pub fn choices_list_name(path: &str) -> String {
    format!("{path}{CHOICES_SUFFIX}")
}
