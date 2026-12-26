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
    AcceptEmptyPath = 11,
}
