use ccutillib::{
    select_platform, validate_descriptor, Arch, Descriptor, Hook, Os, Overrides, PlatformSelection,
    Setting, Tier, Tool,
};

fn valid() -> Descriptor {
    Descriptor {
        name: "ccting".into(),
        binary: "/usr/local/bin/ccting".into(),
        source_root: "/opt/ccting".into(),
        relay: "ccting relay".into(),
        port: Some(7878),
        skills: vec!["skills/explore.md".into()],
        hooks: vec![Hook {
            event: "start".into(),
            command: "hooks/start".into(),
            matcher: None,
        }],
        service: None,
        tools: vec![
            Tool {
                name: "explore".into(),
                tier: Tier::Read,
            },
            Tool {
                name: "update".into(),
                tier: Tier::Change,
            },
        ],
    }
}

#[test]
fn one_overrides_value_allows_across_both_units() {
    let overrides = Overrides::default()
        .with(Setting::AllowUnsupportedPlatform)
        .with(Setting::AcceptPortZero);

    match select_platform(Os::MacOs, Arch::X86_64, overrides) {
        PlatformSelection::SupportedByOverride {
            os,
            arch,
            reason,
            rule,
            setting,
        } => {
            assert_eq!(os, Os::MacOs);
            assert_eq!(arch, Arch::X86_64);
            assert!(!reason.is_empty());
            assert_eq!(rule, "retired-platform");
            assert_eq!(setting.name(), "allow-unsupported-platform");
        }
        other => panic!("expected overridden platform, got {other:?}"),
    }

    let mut descriptor = valid();
    descriptor.port = Some(0);
    assert_eq!(validate_descriptor(&descriptor, overrides), Ok(&descriptor));

    descriptor.relay.clear();
    match validate_descriptor(&descriptor, overrides) {
        Err(problems) => assert_eq!(
            problems
                .iter()
                .map(|problem| (problem.field.as_str(), problem.rule, problem.setting.name()))
                .collect::<Vec<_>>(),
            vec![("relay", "empty-relay", "accept-empty-relay")]
        ),
        Ok(value) => panic!("expected an empty-relay problem, got {value:?}"),
    }
}

#[test]
fn empty_overrides_refuses_in_both_units_naming_settings() {
    let overrides = Overrides::default();

    match select_platform(Os::MacOs, Arch::X86_64, overrides) {
        PlatformSelection::Unsupported { rule, setting, .. } => {
            assert_eq!(rule, "retired-platform");
            assert_eq!(setting.name(), "allow-unsupported-platform");
        }
        other => panic!("expected unsupported platform, got {other:?}"),
    }

    let mut descriptor = valid();
    descriptor.port = Some(0);
    match validate_descriptor(&descriptor, overrides) {
        Err(problems) => assert_eq!(
            problems
                .iter()
                .map(|problem| (problem.field.as_str(), problem.rule, problem.setting.name()))
                .collect::<Vec<_>>(),
            vec![("port", "port-zero", "accept-port-zero")]
        ),
        Ok(value) => panic!("expected a port-zero problem, got {value:?}"),
    }
}
