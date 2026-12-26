use crate::Setting;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub field: String,
    pub rule: &'static str,
    pub setting: Setting,
}
