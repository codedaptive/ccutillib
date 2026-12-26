use crate::is_absolute_path::is_absolute_path;

#[test]
fn leading_separator_or_drive_with_separator_is_absolute() {
    let rows = [
        ("/x", true),
        ("\\x", true),
        ("C:\\x", true),
        ("C:/x", true),
        ("\\\\server\\share", true),
        ("C:x", false),
        ("C:", false),
        ("x", false),
        ("", false),
        ("a/b", false),
    ];
    for (path, expected) in rows {
        assert_eq!(is_absolute_path(path), expected, "path {path:?}");
    }
}
