use std::path::Path;

use super::{ConfigFile, Error};

#[test]
fn new_rejects_unsafe_stems_tests() {
    let stems = [
        "",
        ".",
        "..",
        "a/b",
        "a\\b",
        "/findings",
        "../findings",
        "C:findings",
        "C:",
        "findings:stream",
        "a\0b",
        "a\u{1f}b",
        "a<b",
        "a>b",
        "a\"b",
        "a|b",
        "a?b",
        "a*b",
        "findings.",
        "findings ",
        "findings\t",
        "findings\u{3000}",
        "findings.toml",
        "findings.TOML",
        ".Toml",
        "con",
        "PRN",
        "Aux",
        "nul",
        "conin$",
        "CONOUT$",
        "com0",
        "COM1",
        "lpt9",
        "com¹",
        "LPT³",
        "CON.backup",
        "nul .backup",
    ];

    let accepted: Vec<&str> = stems
        .into_iter()
        .filter(|stem| {
            !matches!(
                ConfigFile::new(Path::new("repo"), stem),
                Err(Error::InvalidStem)
            )
        })
        .collect();

    assert_eq!(accepted, Vec::<&str>::new());
}

#[test]
fn new_accepts_portable_stems_tests() {
    let stems = [
        "findings",
        "a..b",
        "my.tool",
        ".hidden",
        "tool-1_x",
        "two words",
        "zoë",
        "設定",
        "toml",
        "findings.toml.bak",
        "console",
        "com",
        "com10",
        "lpt",
        "my.con",
    ];

    let rejected: Vec<&str> = stems
        .into_iter()
        .filter(|stem| ConfigFile::new(Path::new("repo"), stem).is_err())
        .collect();

    assert_eq!(rejected, Vec::<&str>::new());
}
