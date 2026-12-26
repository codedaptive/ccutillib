use crate::validate_descriptor_test_fixtures::{
    assert_left_with, assert_only_setting_named, broken, port_problem, service,
};
use crate::Setting;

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
fn accept_empty_path_off_names_setting() {
    assert_only_setting_named(&broken(|d| d.skills[0].clear()), "accept-empty-path");
}

#[test]
fn accept_empty_path_on_skips_rule() {
    let descriptor = broken(|d| {
        d.skills[0].clear();
        d.port = Some(0);
    });
    assert_left_with(Setting::AcceptEmptyPath, &descriptor, port_problem());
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
