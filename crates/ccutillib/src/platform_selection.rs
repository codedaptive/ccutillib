use crate::{Arch, Os, Setting};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformSelection {
    Supported {
        os: Os,
        arch: Arch,
    },
    SupportedByOverride {
        os: Os,
        arch: Arch,
        reason: &'static str,
        rule: &'static str,
        setting: Setting,
    },
    Unsupported {
        reason: &'static str,
        rule: &'static str,
        setting: Setting,
    },
}
