use crate::validate_descriptor_test_fixtures::{assert_rejected, broken, problem, service, Change};
use crate::Setting;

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
