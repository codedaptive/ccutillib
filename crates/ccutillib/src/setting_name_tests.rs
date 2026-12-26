use crate::Setting;

#[test]
fn each_setting_has_its_contract_name() {
    let rows = [
        (
            Setting::AllowUnsupportedPlatform,
            "allow-unsupported-platform",
        ),
        (Setting::AcceptInvalidName, "accept-invalid-name"),
        (Setting::AcceptInvalidBinary, "accept-invalid-binary"),
        (
            Setting::AcceptInvalidSourceRoot,
            "accept-invalid-source-root",
        ),
        (Setting::AcceptEmptyRelay, "accept-empty-relay"),
        (Setting::AcceptPortZero, "accept-port-zero"),
        (
            Setting::AcceptControlCharacters,
            "accept-control-characters",
        ),
        (Setting::AcceptEscapingPath, "accept-escaping-path"),
        (Setting::AcceptEmptyHookEvent, "accept-empty-hook-event"),
        (
            Setting::AcceptEmptyServiceCommand,
            "accept-empty-service-command",
        ),
        (Setting::AcceptInvalidToolName, "accept-invalid-tool-name"),
        (Setting::AcceptEmptyPath, "accept-empty-path"),
    ];
    for (setting, expected) in rows {
        assert_eq!(setting.name(), expected, "row {setting:?}");
    }
}
