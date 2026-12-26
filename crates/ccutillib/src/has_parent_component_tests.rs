use crate::has_parent_component::has_parent_component;

#[test]
fn only_a_whole_double_dot_component_is_a_parent() {
    let rows = [
        ("..", true),
        ("a/../b", true),
        ("a\\..\\b", true),
        ("../x", true),
        ("x/..", true),
        ("a..b", false),
        ("", false),
        ("...", false),
        ("a/b", false),
        (".", false),
    ];
    for (path, expected) in rows {
        assert_eq!(has_parent_component(path), expected, "path {path:?}");
    }
}
