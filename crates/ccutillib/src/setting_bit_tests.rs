use crate::Setting;

#[test]
fn each_setting_has_its_own_bit() {
    let rows = [
        (Setting::AllowUnsupportedPlatform, 1),
        (Setting::AcceptInvalidName, 2),
        (Setting::AcceptInvalidBinary, 4),
        (Setting::AcceptInvalidSourceRoot, 8),
        (Setting::AcceptEmptyRelay, 16),
        (Setting::AcceptPortZero, 32),
        (Setting::AcceptControlCharacters, 64),
        (Setting::AcceptEscapingPath, 128),
        (Setting::AcceptEmptyHookEvent, 256),
        (Setting::AcceptEmptyServiceCommand, 512),
        (Setting::AcceptInvalidToolName, 1024),
        (Setting::AcceptEmptyPath, 2048),
    ];
    for (setting, expected) in rows {
        assert_eq!(setting.bit(), expected, "row {setting:?}");
    }
}
