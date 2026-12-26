#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    AllowUnsupportedPlatform = 0,
    AcceptInvalidName = 1,
    AcceptInvalidBinary = 2,
    AcceptInvalidSourceRoot = 3,
    AcceptEmptyRelay = 4,
    AcceptPortZero = 5,
    AcceptControlCharacters = 6,
    AcceptEscapingPath = 7,
    AcceptEmptyHookEvent = 8,
    AcceptEmptyServiceCommand = 9,
    AcceptInvalidToolName = 10,
}

impl Setting {
    pub fn name(self) -> &'static str {
        match self {
            Setting::AllowUnsupportedPlatform => "allow-unsupported-platform",
            Setting::AcceptInvalidName => "accept-invalid-name",
            Setting::AcceptInvalidBinary => "accept-invalid-binary",
            Setting::AcceptInvalidSourceRoot => "accept-invalid-source-root",
            Setting::AcceptEmptyRelay => "accept-empty-relay",
            Setting::AcceptPortZero => "accept-port-zero",
            Setting::AcceptControlCharacters => "accept-control-characters",
            Setting::AcceptEscapingPath => "accept-escaping-path",
            Setting::AcceptEmptyHookEvent => "accept-empty-hook-event",
            Setting::AcceptEmptyServiceCommand => "accept-empty-service-command",
            Setting::AcceptInvalidToolName => "accept-invalid-tool-name",
        }
    }

    pub(crate) fn bit(self) -> i64 {
        1 << self as i64
    }
}
