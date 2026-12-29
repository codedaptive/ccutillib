use std::collections::HashSet;
use std::error::Error as _;
use std::io;

use super::Error;

fn denied() -> io::Error {
    io::Error::from(io::ErrorKind::PermissionDenied)
}

fn decode_error() -> toml::de::Error {
    toml::from_str::<toml::Table>("title = [").unwrap_err()
}

fn encode_error() -> toml::ser::Error {
    toml::to_string(&1_u32).unwrap_err()
}

#[test]
fn error_source_exposes_underlying_cause_tests() {
    assert!(Error::Decode(decode_error())
        .source()
        .is_some_and(|source| source.is::<toml::de::Error>()));
    assert!(Error::Encode(encode_error())
        .source()
        .is_some_and(|source| source.is::<toml::ser::Error>()));
    for error in [Error::Io(denied()), Error::SourceRetained(denied())] {
        let kind = error
            .source()
            .and_then(|source| source.downcast_ref::<io::Error>())
            .map(io::Error::kind);

        assert_eq!(kind, Some(io::ErrorKind::PermissionDenied), "{error:?}");
    }
    assert!(Error::InvalidStem.source().is_none());
    assert!(Error::Conflict.source().is_none());
}

#[test]
fn error_display_distinguishes_variants_tests() {
    let messages: HashSet<String> = [
        Error::InvalidStem,
        Error::Decode(decode_error()),
        Error::Encode(encode_error()),
        Error::Io(denied()),
        Error::Conflict,
        Error::SourceRetained(denied()),
    ]
    .iter()
    .map(ToString::to_string)
    .collect();

    assert_eq!(messages.len(), 6);
    assert!(!messages.contains(""));
}
