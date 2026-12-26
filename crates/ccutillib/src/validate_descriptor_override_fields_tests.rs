use crate::validate_descriptor_test_fixtures::{
    assert_left_with, assert_only_setting_named, broken, port_problem, problem,
};
use crate::Setting;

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
