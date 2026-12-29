use std::fmt;
use std::io;

#[derive(Debug)]
pub enum Error {
    InvalidStem,
    Decode(toml::de::Error),
    Encode(toml::ser::Error),
    Io(io::Error),
    Conflict,
    SourceRetained(io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidStem => f.write_str("invalid configuration file stem"),
            Self::Decode(error) => write!(f, "cannot decode configuration: {error}"),
            Self::Encode(error) => write!(f, "cannot encode configuration: {error}"),
            Self::Io(error) => write!(f, "configuration file operation failed: {error}"),
            Self::Conflict => f.write_str("configuration destination is already occupied"),
            Self::SourceRetained(error) => write!(
                f,
                "configuration copied, but the source could not be removed: {error}"
            ),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Decode(error) => Some(error),
            Self::Encode(error) => Some(error),
            Self::Io(error) | Self::SourceRetained(error) => Some(error),
            Self::InvalidStem | Self::Conflict => None,
        }
    }
}
