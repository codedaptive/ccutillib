use std::path::Path;

use super::{ConfigFile, Error};

impl ConfigFile {
    pub fn new(dir: &Path, product: &str) -> Result<Self, Error> {
        if !is_portable_stem(product) {
            return Err(Error::InvalidStem);
        }
        Ok(Self {
            path: dir.join(".code-chi").join(format!("{product}.toml")),
        })
    }
}

fn is_portable_stem(stem: &str) -> bool {
    !stem.is_empty()
        && !stem.ends_with(|c: char| c == '.' || c.is_whitespace())
        && !stem.contains(|c: char| c < ' ' || "<>:\"/\\|?*".contains(c))
        && !stem.to_ascii_lowercase().ends_with(".toml")
        && !is_device_name(stem)
}

fn is_device_name(stem: &str) -> bool {
    let base = stem
        .split('.')
        .next()
        .unwrap_or(stem)
        .trim_end_matches(' ')
        .to_ascii_uppercase();
    match base.as_str() {
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$" => true,
        _ => base
            .strip_prefix("COM")
            .or_else(|| base.strip_prefix("LPT"))
            .is_some_and(|port| {
                matches!(
                    port,
                    "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            }),
    }
}
