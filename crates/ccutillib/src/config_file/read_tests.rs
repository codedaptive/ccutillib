use super::{read::decode, Error};
use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq)]
struct Settings {
    limit: u8,
}

#[test]
fn decodes_the_callers_type() {
    assert_eq!(
        decode::<Settings>(b"limit = 7").unwrap(),
        Settings { limit: 7 }
    );
}

#[test]
fn invalid_bytes_syntax_and_type_are_decode_errors() {
    for bytes in [b"limit = 7 # \xff".as_slice(), b"limit = [", b"limit = '7'"] {
        assert!(
            matches!(decode::<Settings>(bytes), Err(Error::Decode(_))),
            "{bytes:?}"
        );
    }
}
