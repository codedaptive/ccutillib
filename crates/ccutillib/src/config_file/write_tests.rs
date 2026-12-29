use super::{write::encode, Error};
use std::collections::BTreeMap;

#[test]
fn unsupported_table_key_is_an_encode_error() {
    assert!(matches!(
        encode(&BTreeMap::from([((1, 2), "value")])),
        Err(Error::Encode(_))
    ));
}
