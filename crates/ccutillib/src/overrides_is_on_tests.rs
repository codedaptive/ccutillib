use crate::{Overrides, Setting};

#[test]
fn is_on_reads_only_the_named_setting() {
    let rows = [
        (0, Setting::AcceptPortZero, false),
        (32, Setting::AcceptPortZero, true),
        (32, Setting::AcceptEmptyRelay, false),
        (2048, Setting::AcceptEmptyPath, true),
        (2047, Setting::AcceptEmptyPath, false),
        (2049, Setting::AllowUnsupportedPlatform, true),
    ];
    for (bits, setting, expected) in rows {
        assert_eq!(
            Overrides { bits }.is_on(setting),
            expected,
            "row bits {bits}, {setting:?}"
        );
    }
}
