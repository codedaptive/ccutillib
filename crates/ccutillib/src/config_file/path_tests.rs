use std::path::Path;

use super::ConfigFile;

#[test]
fn path_resolves_exact_target_tests() {
    let cases = [
        ("/work/repo", "findings", "/work/repo/.code-chi/findings.toml"),
        ("repo", "my.tool", "repo/.code-chi/my.tool.toml"),
        ("repo/../other", "a..b", "repo/../other/.code-chi/a..b.toml"),
        ("", "findings", ".code-chi/findings.toml"),
    ];

    for (dir, product, expected) in cases {
        let config = ConfigFile::new(Path::new(dir), product).unwrap();

        assert_eq!(config.path(), Path::new(expected));
    }
}
