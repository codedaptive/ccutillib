<img src="docs/assets/ccutillib-hero.png" alt="Code Chi ccutillib. Check the installation plan." width="100%">

<div align="center">

# Code Chi installation utilities (ccutillib)

**Check an installation plan before touching the machine.**

[![crates.io](https://img.shields.io/crates/v/ccutillib)](https://crates.io/crates/ccutillib)
[![Rust edition](https://img.shields.io/badge/Rust-2021-934b32)](crates/ccutillib/Cargo.toml)
[![License](https://img.shields.io/badge/license-MIT-success)](LICENSE.md)
[Specification](SPEC.md) · [Rust API](https://docs.rs/ccutillib) · [Source](crates/ccutillib/src/lib.rs) · [Tests](crates/ccutillib/tests)

</div>

An installer running on Linux may need to validate a Windows configuration. A path like `C:plugin` is easy to mistake for an absolute path, and the host's filesystem rules won't tell you what it means on the target.

`ccutillib` gives Rust installers two portable checks. **Validate a descriptor** to get every problem in a predictable order. **Select a platform** to see whether the target is supported, rejected, or accepted by an explicit override. Both checks work entirely in memory.

## Try it in a Rust project

Add [ccutillib from crates.io](https://crates.io/crates/ccutillib):

```sh
cargo add ccutillib
```

This example catches two independent problems in one pass. You can show both to the operator before asking them to retry.

```rust
use ccutillib::{validate_descriptor, Descriptor, Overrides};

fn main() {
    let tool = Descriptor {
        name: "example-tool".into(),
        binary: "/opt/example/bin/tool".into(),
        source_root: "/opt/example".into(),
        relay: "stdio".into(),
        port: Some(0),
        skills: vec!["../outside".into()],
        hooks: vec![],
        service: None,
        tools: vec![],
    };

    let problems = validate_descriptor(&tool, Overrides::default()).unwrap_err();
    let rules: Vec<_> = problems.iter().map(|p| p.rule).collect();
    assert_eq!(rules, ["port-zero", "escaping-path"]);
}
```

Each [`Problem`](crates/ccutillib/src/problem.rs) identifies the field, the rule and its override setting. List indexes start at zero. The validator returns one problem per field and rule, sorted by rule, field and list index. A valid descriptor comes back by reference.

## Select a target

```rust
use ccutillib::{select_platform, Arch, Os, Overrides, PlatformSelection};

fn main() {
    let target = select_platform(Os::MacOs, Arch::Arm64, Overrides::default());
    assert!(matches!(target, PlatformSelection::Supported { .. }));
}
```

| Target | Default decision |
| --- | --- |
| macOS on Apple silicon | Supported |
| Linux or Windows on x86-64 | Supported |
| macOS on Intel | Retired |
| Other combinations | Unsupported |

With `Overrides::default().with(Setting::AllowUnsupportedPlatform)`, an exception returns `SupportedByOverride` with the original rule and reason. That distinction lets a caller report the exception. It does not establish binary compatibility.

## Optional repository configuration

The `config-file` feature is off by default. It stores one product's typed TOML settings at `<dir>/.code-chi/<product>.toml`. Enable it with:

```sh
cargo add ccutillib --features config-file
```

The example below derives serialization for its own settings type, so it also needs:

```sh
cargo add serde --features derive
```

You supply the directory, the product name (a file stem without `.toml`) and the settings type:

```rust
use ccutillib::config_file::{ConfigFile, Error};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize)]
struct Settings {
    verbose: bool,
}

fn save(dir: &Path, settings: &Settings) -> Result<(), Error> {
    ConfigFile::new(dir, "example-tool")?.write(settings)
}

fn load(dir: &Path) -> Result<Option<Settings>, Error> {
    ConfigFile::new(dir, "example-tool")?.read()
}
```

For example, `<dir>/.code-chi/example-tool.toml` can contain:

```toml
verbose = true
```

`load` returns `Ok(None)` for a missing file and creates nothing. Invalid TOML, a type mismatch and filesystem failures are errors, not absence. `save` replaces the whole file.

If you already have a settings file at a known path, you can separately relocate it **before any write** to the new location, provided that destination is unoccupied:

```rust
fn adopt(dir: &Path, old: &Path) -> Result<(), Error> {
    ConfigFile::new(dir, "example-tool")?.relocate_from(old)
}
```

Relocation moves the file's bytes unchanged and never overwrites: an occupied destination returns `Error::Conflict`. `Error::SourceRetained` means the copy succeeded but the old file could not be removed.

Nothing migrates automatically. The configuration interface does no scanning for settings files and applies no overrides. Whether to relocate, along with defaults and validation, is up to you. See [§5 of the specification](SPEC.md#5-optional-repository-configuration-files) for the full interface and errors. The feature uses the published [ccutillib-interfaces](https://crates.io/crates/ccutillib-interfaces) crate.

### Non-Rust callers: `cc-config`

Non-Rust callers can invoke the optional `cc-config` subprocess from the source repository; its executable is not included in the published `ccutillib` crate. It uses the same Rust file operations. Pass each argument separately:

```text
cc-config path DIR PRODUCT
cc-config read DIR PRODUCT
cc-config write DIR PRODUCT
cc-config relocate DIR PRODUCT OLD
```

Only `write` reads stdin: provide one UTF-8 TOML document through EOF. `read` emits UTF-8 TOML, preserving values rather than formatting or comments; `path` emits the path and a newline. Successful writes and relocations are silent. Relocation is explicit, preserves the source bytes and never overwrites an occupied destination.

Branch on the exit status, not stdout length or diagnostic text: a missing file on `read` returns `3`, an empty TOML file is a valid empty table and returns `0`, and malformed TOML returns `6`. Other statuses distinguish invalid arguments (`2`), conflict (`4`), a copied destination with source retained (`5`), and other I/O or internal failure (`1`). Discard partial output after a failure. See [§5.4](SPEC.md#54-cc-config-subprocess) for the complete protocol.

## Where the checks end

- [Descriptor validation](crates/ccutillib/src/validate_descriptor.rs) covers names, absolute binary and source paths, the relay, port, control characters, skill and hook paths, hook events, service commands and tool names.
- Path checks operate on text. The caller must handle filesystem permissions, symlinks and whether the files exist.
- The caller owns installation, client configuration and service registration. The [specification](SPEC.md) also describes planned functionality.

## The Code Chi family

| Library | Use it for |
| --- | --- |
| [ccsrvlib](https://github.com/codedaptive/ccsrvlib) | Runtime server and database infrastructure |
| [ccvcslib](https://github.com/codedaptive/ccvcslib) | Typed access to version control |
| [ccwkolib](https://github.com/codedaptive/ccwkolib) | Work-order state, scope and verified outcomes |

## License

Copyright © 2026 Codedaptive. Distributed under the [MIT License](LICENSE.md).
