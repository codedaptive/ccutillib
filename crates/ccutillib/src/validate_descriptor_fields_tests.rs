use crate::validate_descriptor_test_fixtures::{
    assert_rejected, broken, port_problem, problem, service, Change,
};
use crate::Setting;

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
