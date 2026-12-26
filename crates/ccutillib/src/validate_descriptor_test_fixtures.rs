use crate::{
    validate_descriptor, Descriptor, Hook, Overrides, Problem, Service, Setting, Tier, Tool,
};

pub(crate) type Change = fn(&mut Descriptor);

pub(crate) fn hook(event: &str, command: &str, matcher: &str) -> Hook {
    Hook {
        event: event.into(),
        command: command.into(),
        matcher: Some(matcher.into()),
    }
}

pub(crate) fn service(command: &str, argument: &str, name: &str, value: &str) -> Service {
    Service {
        command: command.into(),
        arguments: vec![argument.into()],
        environment: vec![(name.into(), value.into())],
    }
}

pub(crate) fn tool(name: &str, tier: Tier) -> Tool {
    Tool {
        name: name.into(),
        tier,
    }
}

pub(crate) fn valid() -> Descriptor {
    Descriptor {
        name: "ccting".into(),
        binary: "/usr/local/bin/ccting".into(),
        source_root: "/opt/ccting".into(),
        relay: "ccting relay".into(),
        port: Some(7878),
        skills: vec!["skills/explore.md".into()],
        hooks: vec![hook("SessionStart", "hooks/start.sh", "Bash")],
        service: Some(service(
            "/usr/local/bin/ccting",
            "serve",
            "CCTING_MODE",
            "server",
        )),
        tools: vec![
            tool("explore", Tier::Read),
            tool("save", Tier::AdditiveWrite),
        ],
    }
}

pub(crate) fn broken(change: impl FnOnce(&mut Descriptor)) -> Descriptor {
    let mut descriptor = valid();
    change(&mut descriptor);
    descriptor
}

pub(crate) fn problem(field: &str, rule: &'static str, setting: Setting) -> Problem {
    Problem {
        field: field.into(),
        rule,
        setting,
    }
}

pub(crate) fn port_problem() -> Problem {
    problem("port", "port-zero", Setting::AcceptPortZero)
}

pub(crate) fn assert_rejected(row: &str, descriptor: &Descriptor, expected: Vec<Problem>) {
    assert_eq!(
        validate_descriptor(descriptor, Overrides::default()),
        Err(expected),
        "{row}"
    );
}

pub(crate) fn assert_only_setting_named(descriptor: &Descriptor, expected: &str) {
    let problems = validate_descriptor(descriptor, Overrides::default()).unwrap_err();
    let names: Vec<&str> = problems.iter().map(|p| p.setting.name()).collect();
    assert_eq!(names, [expected]);
}

pub(crate) fn assert_left_with(setting: Setting, descriptor: &Descriptor, expected: Problem) {
    assert_eq!(
        validate_descriptor(descriptor, Overrides::default().with(setting)),
        Err(vec![expected])
    );
}
