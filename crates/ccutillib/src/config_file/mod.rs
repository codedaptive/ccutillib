#[allow(clippy::module_inception)]
mod config_file;
mod error;
mod exists;
mod local_filesystem;
mod new;
mod path;
mod read;
mod relocate_from;
mod write;
pub use config_file::ConfigFile;
pub use error::Error;
#[cfg(test)]
mod error_tests;
#[cfg(test)]
mod new_tests;
#[cfg(test)]
mod path_tests;
#[cfg(test)]
mod read_tests;
#[cfg(test)]
mod relocate_from_tests;
#[cfg(test)]
mod write_tests;
