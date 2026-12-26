use crate::{Arch, Os, Overrides, PlatformSelection, Setting};

pub fn select_platform(os: Os, arch: Arch, overrides: Overrides) -> PlatformSelection {
    let (rule, reason) = match (os, arch) {
        (Os::MacOs, Arch::Arm64) | (Os::Linux, Arch::X86_64) | (Os::Windows, Arch::X86_64) => {
            return PlatformSelection::Supported { os, arch };
        }
        (Os::MacOs, Arch::X86_64) => ("retired-platform", "Intel macOS is retired"),
        _ => ("unsupported-platform", "not a supported target"),
    };
    let setting = Setting::AllowUnsupportedPlatform;
    if overrides.is_on(setting) {
        PlatformSelection::SupportedByOverride {
            os,
            arch,
            reason,
            rule,
            setting,
        }
    } else {
        PlatformSelection::Unsupported {
            reason,
            rule,
            setting,
        }
    }
}
