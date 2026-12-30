<img src="docs/assets/ccutillib-hero.png" alt="Code Chi ccutillib. Check the installation plan." width="100%">

<div align="center">

# Code Chi installation utilities (ccutillib)

**Check an installation plan before touching the machine.**

[![Rust edition](https://img.shields.io/badge/Rust-2021-934b32)](crates/ccutillib/Cargo.toml)
[![License](https://img.shields.io/badge/license-MIT-success)](LICENSE.md)
[Specification](SPEC.md) · [Rust API](crates/ccutillib/src/lib.rs) · [Tests](crates/ccutillib/tests)

</div>

An installer running on Linux may need to validate a Windows configuration. A path like `C:plugin` is easy to mistake for an absolute path, and the host's filesystem rules won't tell you what it means on the target.

`ccutillib` gives Rust installers two portable checks. **Validate a descriptor** to get every problem in a predictable order. **Select a platform** to see whether the target is supported, rejected, or accepted by an explicit override. Both checks work entirely in memory.

## Try it in a Rust project

Add the library to your `Cargo.toml`. This revision pins the API used below. The crate is available from Git and isn't published on crates.io.

```toml
[dependencies]
ccutillib = { git = "https://github.com/codedaptive/ccutillib", rev = "946a2711212ebcba5c7d80c4f93d3ee4ac4c4727" }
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

The `config-file` feature is off by default. It stores one product's typed TOML settings at
`<dir>/.code-chi/<product>.toml`. The revision in the quickstart above predates it.

Under your existing `[dependencies]` table, replace your `ccutillib` entry with **one** of these two. Don't add a
second `ccutillib` key.

From Git:

```toml
ccutillib = { git = "https://github.com/codedaptive/ccutillib.git", rev = "27cd1a8a10fc2b04bf6e3a919710786956d88652", features = ["config-file"] }
```

Or from a local checkout. Check it out at that same revision and keep its `crates` directory intact, because
`ccutillib` depends on a sibling crate. The `path` is relative to your `Cargo.toml`. For example:

```toml
ccutillib = { path = "../ccutillib/crates/ccutillib", features = ["config-file"] }
```

Either choice also needs `serde` with `derive` enabled, under the same table. If you already have a `serde` entry,
add `derive` to its features instead of adding a second key. Otherwise add:

```toml
serde = { version = "1", features = ["derive"] }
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

`load` returns `Ok(None)` for a missing file and creates nothing. Invalid TOML, a type mismatch and filesystem
failures are errors, not absence. `save` replaces the whole file.

If you already have a settings file at a known path, you can separately relocate it **before any write** to the
new location, provided that destination is unoccupied:

```rust
fn adopt(dir: &Path, old: &Path) -> Result<(), Error> {
    ConfigFile::new(dir, "example-tool")?.relocate_from(old)
}
```

Relocation moves the file's bytes unchanged and never overwrites: an occupied destination returns
`Error::Conflict`. `Error::SourceRetained` means the copy succeeded but the old file could not be removed.

Nothing migrates automatically. The configuration interface does no scanning for settings files and applies no
overrides. Whether to relocate, along with defaults and validation, is up to you. See
[§5 of the specification](SPEC.md#5-optional-repository-configuration-files) for the full interface and errors.

### Non-Rust callers: `cc-config`

Non-Rust callers can invoke the optional `cc-config` subprocess, which uses the same Rust file operations. The
Rust dependency pin above predates this binary. For a checkout containing it, use the landed revision
`de39617041ba3a7b44ba19e852e2d97c0fbd672d`. From the checkout root, choose an absolute disposable directory for
`CARGO_TARGET_DIR` and run:

```sh
CARGO_TARGET_DIR=/absolute/path/to/disposable-target make test-one DIR=crates/ccutillib GROUP=integration "kind_args=--test config_adapter" CARGO_TEST_ARGS="--features config-file"
```

The executable is under that target directory at `debug/cc-config`. Pass each argument separately:

```text
cc-config path DIR PRODUCT
cc-config read DIR PRODUCT
cc-config write DIR PRODUCT
cc-config relocate DIR PRODUCT OLD
```

Only `write` reads stdin: provide one UTF-8 TOML document through EOF. `read` emits UTF-8 TOML, preserving values
rather than formatting or comments; `path` emits the path and a newline. Successful writes and relocations are
silent. Relocation is explicit, preserves the source bytes and never overwrites an occupied destination.

Branch on the exit status, not stdout length or diagnostic text: a missing file on `read` returns `3`, an empty
TOML file is a valid empty table and returns `0`, and malformed TOML returns `6`. Other statuses distinguish
invalid arguments (`2`), conflict (`4`), a copied destination with source retained (`5`), and other I/O or
internal failure (`1`). Discard partial output after a failure. See [§5.4](SPEC.md#54-cc-config-subprocess) for
the complete protocol.

## Where the checks end

- [Descriptor validation](crates/ccutillib/src/validate_descriptor.rs) covers names, absolute binary and source paths, the relay, port, control characters, skill and hook paths, hook events, service commands and tool names.
- Path checks operate on text. The caller must handle filesystem permissions, symlinks and whether the files exist.
- The caller owns installation, client configuration and service registration. The [specification](SPEC.md) also describes planned functionality.

## Build and contribute

Use stable Rust with Cargo, Clippy and Make. From a fresh clone, run these commands in the repository root.

```sh
cargo fetch --locked
make test GROUP=all
make check
make clean
```

The Make checks run offline. To focus on a single tier, use `make test GROUP=unit` or `make test GROUP=integration`. The optional `make tingclean` removes the checkout's Ting indexes separately from Cargo build products.

When proposing a rule, include a valid descriptor, a failing example and the expected override behavior. For a platform change, include the target OS and architecture so others can reproduce it on a different host.

## The Code Chi family

| Library | Use it for |
| --- | --- |
| [ccsrvlib](https://github.com/codedaptive/ccsrvlib) | Runtime server and database infrastructure |
| [ccvcslib](https://github.com/codedaptive/ccvcslib) | Typed access to version control |
| [ccwkolib](https://github.com/codedaptive/ccwkolib) | Work-order state, scope and verified outcomes |

## License

Copyright © 2026 Codedaptive. Distributed under the [MIT License](LICENSE.md).
