use crate::validate_descriptor_test_fixtures::{assert_rejected, broken, problem, Change};
use crate::{validate_descriptor, Overrides, Setting};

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
fn drive_relative_skill_and_hook_path_rejected() {
    let rows: [(&str, Change); 2] = [
        ("skills 0", |d| d.skills[0] = "C:x".into()),
        ("hooks 0 command", |d| d.hooks[0].command = "C:".into()),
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
fn empty_skill_and_hook_command_path_rejected() {
    let rows: [(&str, Change); 2] = [
        ("skills 0", |d| d.skills[0].clear()),
        ("hooks 0 command", |d| d.hooks[0].command.clear()),
    ];
    for (field, change) in rows {
        assert_rejected(
            field,
            &broken(change),
            vec![problem(field, "empty-path", Setting::AcceptEmptyPath)],
        );
    }
}
