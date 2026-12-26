#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Service {
    pub command: String,
    pub arguments: Vec<String>,
    pub environment: Vec<(String, String)>,
}
