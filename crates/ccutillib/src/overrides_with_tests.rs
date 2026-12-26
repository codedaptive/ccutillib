use crate::{Overrides, Setting};

#[test]
fn with_turns_on_the_named_setting_and_keeps_the_rest() {
    let rows = [
        (
            "first setting",
            Overrides::default().with(Setting::AllowUnsupportedPlatform),
            1,
        ),
        (
            "last setting",
            Overrides::default().with(Setting::AcceptEmptyPath),
            2048,
        ),
        (
            "two settings",
            Overrides::default()
                .with(Setting::AcceptPortZero)
                .with(Setting::AcceptEscapingPath),
            160,
        ),
        (
            "same setting twice",
            Overrides::default()
                .with(Setting::AcceptPortZero)
                .with(Setting::AcceptPortZero),
            32,
        ),
    ];
    for (row, overrides, expected) in rows {
        assert_eq!(overrides.bits, expected, "row {row}");
    }
}
