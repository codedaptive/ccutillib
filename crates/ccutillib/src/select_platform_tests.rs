use crate::{select_platform, Arch, Os, Overrides, PlatformSelection, Setting};

fn assert_unsupported(os: Os, arch: Arch, expected_rule: &str) {
    match select_platform(os, arch, Overrides::default()) {
        PlatformSelection::Unsupported {
            reason,
            rule,
            setting,
        } => {
            assert_eq!(rule, expected_rule);
            assert_eq!(setting, Setting::AllowUnsupportedPlatform);
            assert_eq!(setting.name(), "allow-unsupported-platform");
            assert!(!reason.is_empty());
        }
        other => panic!("{os:?} {arch:?} returned {other:?}"),
    }
}

#[test]
fn macos_arm64_is_supported() {
    assert_eq!(
        select_platform(Os::MacOs, Arch::Arm64, Overrides::default()),
        PlatformSelection::Supported {
            os: Os::MacOs,
            arch: Arch::Arm64,
        }
    );
}

#[test]
fn linux_x86_64_is_supported() {
    assert_eq!(
        select_platform(Os::Linux, Arch::X86_64, Overrides::default()),
        PlatformSelection::Supported {
            os: Os::Linux,
            arch: Arch::X86_64,
        }
    );
}

#[test]
fn windows_x86_64_is_supported() {
    assert_eq!(
        select_platform(Os::Windows, Arch::X86_64, Overrides::default()),
        PlatformSelection::Supported {
            os: Os::Windows,
            arch: Arch::X86_64,
        }
    );
}

#[test]
fn intel_macos_is_retired() {
    assert_unsupported(Os::MacOs, Arch::X86_64, "retired-platform");
}

#[test]
fn linux_arm64_is_unsupported() {
    assert_unsupported(Os::Linux, Arch::Arm64, "unsupported-platform");
}

#[test]
fn windows_arm64_is_unsupported() {
    assert_unsupported(Os::Windows, Arch::Arm64, "unsupported-platform");
}

#[test]
fn allow_unsupported_platform_off_names_the_setting() {
    for (os, arch) in [(Os::MacOs, Arch::X86_64), (Os::Linux, Arch::Arm64)] {
        match select_platform(os, arch, Overrides::default()) {
            PlatformSelection::Unsupported { setting, .. } => {
                assert_eq!(
                    setting.name(),
                    "allow-unsupported-platform",
                    "{os:?} {arch:?}"
                );
            }
            other => panic!("{os:?} {arch:?} returned {other:?}"),
        }
    }
}

#[test]
fn allow_unsupported_platform_on_supports_by_override() {
    let overrides = Overrides::default().with(Setting::AllowUnsupportedPlatform);
    for (os, arch, expected_rule) in [
        (Os::MacOs, Arch::X86_64, "retired-platform"),
        (Os::Linux, Arch::Arm64, "unsupported-platform"),
    ] {
        match select_platform(os, arch, overrides) {
            PlatformSelection::SupportedByOverride {
                os: selected_os,
                arch: selected_arch,
                reason,
                rule,
                setting,
            } => {
                assert_eq!((selected_os, selected_arch), (os, arch));
                assert_eq!(rule, expected_rule);
                assert_eq!(setting.name(), "allow-unsupported-platform");
                assert!(!reason.is_empty(), "{os:?} {arch:?}");
            }
            other => panic!("{os:?} {arch:?} returned {other:?}"),
        }
    }
    assert_eq!(
        select_platform(Os::MacOs, Arch::Arm64, overrides),
        PlatformSelection::Supported {
            os: Os::MacOs,
            arch: Arch::Arm64,
        }
    );
}
