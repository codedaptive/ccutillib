use crate::{
    validate_descriptor, Descriptor, Hook, Overrides, Problem, Service, Setting, Tier, Tool,
};

type Change = fn(&mut Descriptor);

fn hook(event: &str, command: &str, matcher: &str) -> Hook {
    Hook {
        event: event.into(),
        command: command.into(),
        matcher: Some(matcher.into()),
    }
}

fn service(command: &str, argument: &str, name: &str, value: &str) -> Service {
    Service {
        command: command.into(),
        arguments: vec![argument.into()],
        environment: vec![(name.into(), value.into())],
    }
}

fn tool(name: &str, tier: Tier) -> Tool {
    Tool {
        name: name.into(),
        tier,
    }
}

fn valid() -> Descriptor {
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

fn broken(change: impl FnOnce(&mut Descriptor)) -> Descriptor {
    let mut descriptor = valid();
    change(&mut descriptor);
    descriptor
}

fn problem(field: &str, rule: &'static str, setting: Setting) -> Problem {
    Problem {
        field: field.into(),
        rule,
        setting,
    }
}

fn port_problem() -> Problem {
    problem("port", "port-zero", Setting::AcceptPortZero)
}

fn assert_rejected(row: &str, descriptor: &Descriptor, expected: Vec<Problem>) {
    assert_eq!(
        validate_descriptor(descriptor, Overrides::default()),
        Err(expected),
        "{row}"
    );
}

fn assert_only_setting_named(descriptor: &Descriptor, expected: &str) {
    let problems = validate_descriptor(descriptor, Overrides::default()).unwrap_err();
    let names: Vec<&str> = problems.iter().map(|p| p.setting.name()).collect();
    assert_eq!(names, [expected]);
}

fn assert_left_with(setting: Setting, descriptor: &Descriptor, expected: Problem) {
    assert_eq!(
        validate_descriptor(descriptor, Overrides::default().with(setting)),
        Err(vec![expected])
    );
}

#[test]
fn name_upper_case_and_empty_rejected() {
    for name in ["Ccting", ""] {
        assert_rejected(
            &format!("name {name:?}"),
            &broken(|d| d.name = name.into()),
            vec![problem("name", "invalid-name", Setting::AcceptInvalidName)],
        );
    }
}

#[test]
fn binary_empty_and_relative_rejected() {
    for binary in ["", "bin/ccting"] {
        assert_rejected(
            &format!("binary {binary:?}"),
            &broken(|d| d.binary = binary.into()),
            vec![problem(
                "binary",
                "invalid-binary",
                Setting::AcceptInvalidBinary,
            )],
        );
    }
}

#[test]
fn source_root_empty_and_relative_rejected() {
    for source_root in ["", "opt/ccting"] {
        assert_rejected(
            &format!("source root {source_root:?}"),
            &broken(|d| d.source_root = source_root.into()),
            vec![problem(
                "source root",
                "invalid-source-root",
                Setting::AcceptInvalidSourceRoot,
            )],
        );
    }
}

#[test]
fn empty_relay_rejected() {
    assert_rejected(
        "empty relay",
        &broken(|d| d.relay.clear()),
        vec![problem("relay", "empty-relay", Setting::AcceptEmptyRelay)],
    );
}

#[test]
fn port_zero_rejected() {
    assert_rejected(
        "port 0",
        &broken(|d| d.port = Some(0)),
        vec![port_problem()],
    );
}

#[test]
fn value_with_newline_rejected() {
    let rows: [(&str, Change); 13] = [
        ("binary", |d| d.binary = "/a\nb".into()),
        ("source root", |d| d.source_root = "/a\nb".into()),
        ("relay", |d| d.relay = "a\nb".into()),
        ("skills 1", |d| d.skills.push("a\nb".into())),
        ("hooks 0 event", |d| d.hooks[0].event = "a\nb".into()),
        ("hooks 0 command", |d| d.hooks[0].command = "a\nb".into()),
        ("hooks 0 matcher", |d| {
            d.hooks[0].matcher = Some("a\nb".into())
        }),
        ("service command", |d| {
            d.service = Some(service("a\nb", "serve", "MODE", "server"))
        }),
        ("service arguments 0", |d| {
            d.service = Some(service("run", "a\nb", "MODE", "server"))
        }),
        ("service environment 0 name", |d| {
            d.service = Some(service("run", "serve", "a\nb", "server"))
        }),
        ("service environment 0 value", |d| {
            d.service = Some(service("run", "serve", "MODE", "a\nb"))
        }),
        ("tools 0 name", |d| d.tools[0].name = "a\nb".into()),
        ("tools 1 name", |d| d.tools[1].name = "a\nb".into()),
    ];
    for (field, change) in rows {
        assert_rejected(
            field,
            &broken(change),
            vec![problem(
                field,
                "control-characters",
                Setting::AcceptControlCharacters,
            )],
        );
    }
}

#[test]
fn absolute_skill_and_climbing_hook_path_rejected() {
    let rows: [(&str, Change); 2] = [
        ("skills 0", |d| d.skills[0] = "/skills/explore.md".into()),
        ("hooks 0 command", |d| {
            d.hooks[0].command = "hooks/../../start.sh".into()
        }),
    ];
    for (field, change) in rows {
        assert_rejected(
            field,
            &broken(change),
            vec![problem(field, "escaping-path", Setting::AcceptEscapingPath)],
        );
    }
}

#[test]
fn empty_hook_event_rejected() {
    assert_rejected(
        "empty hook event",
        &broken(|d| d.hooks[0].event.clear()),
        vec![problem(
            "hooks 0 event",
            "empty-hook-event",
            Setting::AcceptEmptyHookEvent,
        )],
    );
}

#[test]
fn empty_service_command_rejected() {
    assert_rejected(
        "empty service command",
        &broken(|d| d.service = Some(service("", "serve", "MODE", "server"))),
        vec![problem(
            "service command",
            "empty-service-command",
            Setting::AcceptEmptyServiceCommand,
        )],
    );
}

#[test]
fn empty_and_repeated_tool_name_rejected() {
    let rows: [(&str, &str, Change); 2] = [
        ("empty", "tools 0 name", |d| d.tools[0].name.clear()),
        ("repeated", "tools 1 name", |d| {
            d.tools[1].name = "explore".into()
        }),
    ];
    for (row, field, change) in rows {
        assert_rejected(
            row,
            &broken(change),
            vec![problem(
                field,
                "invalid-tool-name",
                Setting::AcceptInvalidToolName,
            )],
        );
    }
}

#[test]
fn valid_descriptor_and_no_port_accepted() {
    for (row, descriptor) in [("full", valid()), ("no port", broken(|d| d.port = None))] {
        assert_eq!(
            validate_descriptor(&descriptor, Overrides::default()),
            Ok(&descriptor),
            "{row}"
        );
    }
}

#[test]
fn several_breaks_report_every_problem() {
    let descriptor = broken(|d| {
        d.name = "cc\nting".into();
        d.binary.clear();
        d.port = Some(0);
        d.skills.push("../a\tb".into());
        d.hooks[0].command = "/start.sh".into();
        d.tools[1].name.clear();
    });
    assert_rejected(
        "several breaks",
        &descriptor,
        vec![
            problem("name", "invalid-name", Setting::AcceptInvalidName),
            problem("binary", "invalid-binary", Setting::AcceptInvalidBinary),
            problem("port", "port-zero", Setting::AcceptPortZero),
            problem(
                "name",
                "control-characters",
                Setting::AcceptControlCharacters,
            ),
            problem(
                "skills 1",
                "control-characters",
                Setting::AcceptControlCharacters,
            ),
            problem("skills 1", "escaping-path", Setting::AcceptEscapingPath),
            problem(
                "hooks 0 command",
                "escaping-path",
                Setting::AcceptEscapingPath,
            ),
            problem(
                "tools 1 name",
                "invalid-tool-name",
                Setting::AcceptInvalidToolName,
            ),
        ],
    );
}

#[test]
fn every_problem_carries_field_rule_setting() {
    let rows: [(&str, &str, &str, Change); 11] = [
        ("name", "invalid-name", "accept-invalid-name", |d| {
            d.name.clear()
        }),
        ("binary", "invalid-binary", "accept-invalid-binary", |d| {
            d.binary.clear()
        }),
        (
            "source root",
            "invalid-source-root",
            "accept-invalid-source-root",
            |d| d.source_root.clear(),
        ),
        ("relay", "empty-relay", "accept-empty-relay", |d| {
            d.relay.clear()
        }),
        ("port", "port-zero", "accept-port-zero", |d| {
            d.port = Some(0)
        }),
        (
            "relay",
            "control-characters",
            "accept-control-characters",
            |d| d.relay = "a\nb".into(),
        ),
        ("skills 0", "escaping-path", "accept-escaping-path", |d| {
            d.skills[0] = "../explore.md".into()
        }),
        (
            "hooks 0 event",
            "empty-hook-event",
            "accept-empty-hook-event",
            |d| d.hooks[0].event.clear(),
        ),
        (
            "hooks 1 event",
            "empty-hook-event",
            "accept-empty-hook-event",
            |d| d.hooks.push(hook("", "hooks/stop.sh", "Bash")),
        ),
        (
            "service command",
            "empty-service-command",
            "accept-empty-service-command",
            |d| d.service = Some(service("", "serve", "MODE", "server")),
        ),
        (
            "tools 1 name",
            "invalid-tool-name",
            "accept-invalid-tool-name",
            |d| d.tools[1].name.clear(),
        ),
    ];
    for (field, rule, setting, change) in rows {
        let problems = validate_descriptor(&broken(change), Overrides::default()).unwrap_err();
        let found: Vec<(&str, &str, &str)> = problems
            .iter()
            .map(|p| (p.field.as_str(), p.rule, p.setting.name()))
            .collect();
        assert_eq!(found, [(field, rule, setting)], "{field}: {rule}");
    }
}

#[test]
fn absolute_forms_rejected_as_skill_accepted_as_binary() {
    for path in ["/x", "\\x", "C:\\x", "C:/x", "\\\\server\\share"] {
        assert_rejected(
            path,
            &broken(|d| d.skills[0] = path.into()),
            vec![problem(
                "skills 0",
                "escaping-path",
                Setting::AcceptEscapingPath,
            )],
        );
        let descriptor = broken(|d| d.binary = path.into());
        assert_eq!(
            validate_descriptor(&descriptor, Overrides::default()),
            Ok(&descriptor),
            "binary {path}"
        );
    }
}

#[test]
fn backslash_parent_rejected_dotted_name_accepted() {
    assert_rejected(
        "backslash parent",
        &broken(|d| d.hooks[0].command = "a\\..\\b".into()),
        vec![problem(
            "hooks 0 command",
            "escaping-path",
            Setting::AcceptEscapingPath,
        )],
    );
    let descriptor = broken(|d| d.skills[0] = "a..b".into());
    assert_eq!(
        validate_descriptor(&descriptor, Overrides::default()),
        Ok(&descriptor),
        "dotted name"
    );
}

#[test]
fn accept_invalid_name_off_names_setting() {
    assert_only_setting_named(&broken(|d| d.name = "Ccting".into()), "accept-invalid-name");
}

#[test]
fn accept_invalid_name_on_skips_rule() {
    let descriptor = broken(|d| {
        d.name = "Ccting".into();
        d.port = Some(0);
    });
    assert_left_with(Setting::AcceptInvalidName, &descriptor, port_problem());
}

#[test]
fn accept_invalid_binary_off_names_setting() {
    assert_only_setting_named(&broken(|d| d.binary.clear()), "accept-invalid-binary");
}

#[test]
fn accept_invalid_binary_on_skips_rule() {
    let descriptor = broken(|d| {
        d.binary.clear();
        d.port = Some(0);
    });
    assert_left_with(Setting::AcceptInvalidBinary, &descriptor, port_problem());
}

#[test]
fn accept_invalid_source_root_off_names_setting() {
    assert_only_setting_named(
        &broken(|d| d.source_root.clear()),
        "accept-invalid-source-root",
    );
}

#[test]
fn accept_invalid_source_root_on_skips_rule() {
    let descriptor = broken(|d| {
        d.source_root.clear();
        d.port = Some(0);
    });
    assert_left_with(
        Setting::AcceptInvalidSourceRoot,
        &descriptor,
        port_problem(),
    );
}

#[test]
fn accept_empty_relay_off_names_setting() {
    assert_only_setting_named(&broken(|d| d.relay.clear()), "accept-empty-relay");
}

#[test]
fn accept_empty_relay_on_skips_rule() {
    let descriptor = broken(|d| {
        d.relay.clear();
        d.port = Some(0);
    });
    assert_left_with(Setting::AcceptEmptyRelay, &descriptor, port_problem());
}

#[test]
fn accept_port_zero_off_names_setting() {
    assert_only_setting_named(&broken(|d| d.port = Some(0)), "accept-port-zero");
}

#[test]
fn accept_port_zero_on_skips_rule() {
    let descriptor = broken(|d| {
        d.port = Some(0);
        d.relay.clear();
    });
    assert_left_with(
        Setting::AcceptPortZero,
        &descriptor,
        problem("relay", "empty-relay", Setting::AcceptEmptyRelay),
    );
}

#[test]
fn accept_control_characters_off_names_setting() {
    assert_only_setting_named(
        &broken(|d| d.relay = "a\tb".into()),
        "accept-control-characters",
    );
}

#[test]
fn accept_control_characters_on_skips_rule() {
    let descriptor = broken(|d| {
        d.relay = "a\tb".into();
        d.port = Some(0);
    });
    assert_left_with(
        Setting::AcceptControlCharacters,
        &descriptor,
        port_problem(),
    );
}

#[test]
fn accept_escaping_path_off_names_setting() {
    assert_only_setting_named(
        &broken(|d| d.skills[0] = "../explore.md".into()),
        "accept-escaping-path",
    );
}

#[test]
fn accept_escaping_path_on_skips_rule() {
    let descriptor = broken(|d| {
        d.skills[0] = "../explore.md".into();
        d.port = Some(0);
    });
    assert_left_with(Setting::AcceptEscapingPath, &descriptor, port_problem());
}

#[test]
fn accept_empty_hook_event_off_names_setting() {
    assert_only_setting_named(
        &broken(|d| d.hooks[0].event.clear()),
        "accept-empty-hook-event",
    );
}

#[test]
fn accept_empty_hook_event_on_skips_rule() {
    let descriptor = broken(|d| {
        d.hooks[0].event.clear();
        d.port = Some(0);
    });
    assert_left_with(Setting::AcceptEmptyHookEvent, &descriptor, port_problem());
}

#[test]
fn accept_empty_service_command_off_names_setting() {
    assert_only_setting_named(
        &broken(|d| d.service = Some(service("", "serve", "MODE", "server"))),
        "accept-empty-service-command",
    );
}

#[test]
fn accept_empty_service_command_on_skips_rule() {
    let descriptor = broken(|d| {
        d.service = Some(service("", "serve", "MODE", "server"));
        d.port = Some(0);
    });
    assert_left_with(
        Setting::AcceptEmptyServiceCommand,
        &descriptor,
        port_problem(),
    );
}

#[test]
fn accept_invalid_tool_name_off_names_setting() {
    assert_only_setting_named(
        &broken(|d| d.tools[1].name = "explore".into()),
        "accept-invalid-tool-name",
    );
}

#[test]
fn accept_invalid_tool_name_on_skips_rule() {
    let descriptor = broken(|d| {
        d.tools[1].name = "explore".into();
        d.port = Some(0);
    });
    assert_left_with(Setting::AcceptInvalidToolName, &descriptor, port_problem());
}
