use crate::is_drive_relative_path::is_drive_relative_path;

#[test]
fn drive_letter_and_colon_without_separator_is_drive_relative() {
    let rows = [
        ("C:x", true),
        ("C:", true),
        ("z:a/b", true),
        ("C:\\x", false),
        ("C:/x", false),
        ("x", false),
        ("", false),
        ("/x", false),
        ("1:x", false),
        ("CC:x", false),
        (":x", false),
    ];
    for (path, expected) in rows {
        assert_eq!(is_drive_relative_path(path), expected, "path {path:?}");
    }
}
