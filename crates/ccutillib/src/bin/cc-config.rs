use ccutillib::config_file::{ConfigFile, Error};
use std::ffi::OsString;
use std::io::{self, ErrorKind, Read, Write};
use std::path::Path;
use std::process::ExitCode;

type Failure = (u8, &'static str);

const OTHER: Failure = (1, "cc-config: operation failed");
const USAGE: Failure = (2, "cc-config: invalid arguments");
const MISSING: Failure = (3, "cc-config: configuration not found");
const CONFLICT: Failure = (4, "cc-config: destination already occupied");
const RETAINED: Failure = (5, "cc-config: copied, but source retained");
const PAYLOAD: Failure = (6, "cc-config: invalid configuration payload");

fn main() -> ExitCode {
    match run(std::env::args_os().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err((status, diagnostic)) => {
            let _ = writeln!(io::stderr(), "{diagnostic}");
            ExitCode::from(status)
        }
    }
}

fn run(args: Vec<OsString>) -> Result<(), Failure> {
    let args = args
        .into_iter()
        .map(OsString::into_string)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| USAGE)?;
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words[..] {
        ["path", dir, product] => print_path(&open(dir, product)?),
        ["read", dir, product] => read(&open(dir, product)?),
        ["write", dir, product] => write(&open(dir, product)?),
        ["relocate", dir, product, old] => open(dir, product)?
            .relocate_from(Path::new(old))
            .map_err(relocation_failure),
        _ => Err(USAGE),
    }
}

fn open(dir: &str, product: &str) -> Result<ConfigFile, Failure> {
    ConfigFile::new(Path::new(dir), product).map_err(failure)
}

fn print_path(config: &ConfigFile) -> Result<(), Failure> {
    let path = config.path().to_str().ok_or(OTHER)?;
    emit(format!("{path}\n").as_bytes())
}

fn read(config: &ConfigFile) -> Result<(), Failure> {
    let table = config
        .read::<toml::Table>()
        .map_err(failure)?
        .ok_or(MISSING)?;
    let document = toml::to_string(&table).map_err(|_| PAYLOAD)?;
    emit(document.as_bytes())
}

fn write(config: &ConfigFile) -> Result<(), Failure> {
    let mut payload = Vec::new();
    io::stdin()
        .lock()
        .read_to_end(&mut payload)
        .map_err(|_| OTHER)?;
    let table: toml::Table = toml::from_slice(&payload).map_err(|_| PAYLOAD)?;
    config.write(&table).map_err(failure)
}

fn emit(payload: &[u8]) -> Result<(), Failure> {
    let mut stdout = io::stdout().lock();
    stdout
        .write_all(payload)
        .and_then(|()| stdout.flush())
        .map_err(|_| OTHER)
}

fn failure(error: Error) -> Failure {
    match error {
        Error::InvalidStem => USAGE,
        Error::Decode(_) | Error::Encode(_) => PAYLOAD,
        Error::Conflict => CONFLICT,
        Error::SourceRetained(_) => RETAINED,
        Error::Io(_) => OTHER,
    }
}

fn relocation_failure(error: Error) -> Failure {
    match error {
        Error::Io(error) if error.kind() == ErrorKind::NotFound => MISSING,
        error => failure(error),
    }
}
