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

On a revision containing the `config-file` feature, enable it to use `ccutillib::config_file::ConfigFile` for a
product's typed TOML file at `<dir>/.code-chi/<product>.toml`. The revision pinned above predates this feature.
The caller supplies the directory, product name and Serde settings type; missing reads return `None` without
creating a file. Writes replace the file, and explicit relocation preserves its bytes without overwriting an
occupied destination. Defaults, validation and the choice to relocate remain the caller's responsibility. See
[§5 of the specification](SPEC.md#5-optional-repository-configuration-files) for the interface and errors.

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
