use crate::{Hook, Service, Tool};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Descriptor {
    pub name: String,
    pub binary: String,
    pub source_root: String,
    pub relay: String,
    pub port: Option<u16>,
    pub skills: Vec<String>,
    pub hooks: Vec<Hook>,
    pub service: Option<Service>,
    pub tools: Vec<Tool>,
}
