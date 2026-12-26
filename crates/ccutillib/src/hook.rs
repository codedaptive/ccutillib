#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hook {
    pub event: String,
    pub command: String,
    pub matcher: Option<String>,
}
