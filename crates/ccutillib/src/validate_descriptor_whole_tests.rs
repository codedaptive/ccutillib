use crate::validate_descriptor_test_fixtures::{
    assert_rejected, broken, hook, problem, service, valid, Change,
};
use crate::{validate_descriptor, Overrides, Setting};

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
    let rows: [(&str, &str, &str, Change); 12] = [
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
        ("skills 0", "empty-path", "accept-empty-path", |d| {
            d.skills[0].clear()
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
