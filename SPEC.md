---
version: v0.2
status: build and test interface in effect; installer scope accepted for specification (creator #204), not yet implemented
---

# ccutillib specification

This file holds the repository's build and test interface (§1–2) and the installer library's specification (§3).
The installer is specified, not implemented: no installer code and no release until review allows it.

## 1. Build and test interface

The root `Makefile` is the only way the team builds and tests. Jin stays off. Every cargo call runs `--offline`.

### 1.1 Tiers

A tier names which tests run.

| Tier | Cargo selection |
|---|---|
| `unit` | `--lib` |
| `integration` | `--test *` (every integration test target) |
| `all` | `--lib --test *` |

The tier comes from `GROUP`. When `GROUP` is unset, a `CLASS` of `unit`, `integration` or `all` is taken as the tier.
Any other `CLASS` is zone.mk's queue class and is ignored here. With neither, the tier is `unit`.

### 1.2 Targets

| Target | Runs |
|---|---|
| `make test [GROUP=<tier>]` | the tier's tests across the whole workspace |
| `make test-one DIR=crates/<crate> [GROUP=<tier>]` | the tier's tests in one crate, the package named by `DIR`'s second segment |
| `make test-one DIR=.` (or `DIR=crates`, `DIR=crates/`) `[GROUP=<tier>]` | the tier's tests across the whole workspace |
| `make check` (alias `make clippy`) | `cargo clippy --offline --workspace --all-targets -- -D warnings` |

`CARGO` overrides the cargo binary. `CARGO_TEST_ARGS` is appended to the cargo test call.

### 1.3 When a test target fails

- cargo test exits non-zero: the target exits with cargo's code.
- Zero tests passed: exit 1, `no test ran`. An empty suite is never a pass.
- An unknown tier: exit 2.
- `test-one` without `DIR`, or with a `DIR` other than `.`, `crates` or `crates/<crate>`: exit 2.

On success the target prints `<target>: <n> passed`, where `n` sums every `test result: ok` line.

## 2. Crates

`crates/bootstrap-smoke` is test-only, with `publish = false`. Its one function, `greet(name)`, returns
`hello, <name>`, so the test targets have a real test to count. It holds no installer logic, and it is removed when
the approved charter names the product crates.

## 3. Installer

### 3.1 Purpose

One Rust library that every Code Chi tool's `install` and `uninstall` calls, so every tool wires every client the same
way and a client fix made once reaches every tool. It has no crate name, release or remote yet.

### 3.2 Input

A tool describes itself in plain values: its name, its binary, its MCP server's HTTP address or stdio command, its
skills, its hooks, its background service, and its tools with each tool's permission tier. The library needs nothing
from any Code Chi tool or from MOOT at run time.

### 3.3 Clients

Version 1.0 supports Claude Code, Codex, Grok Build and Google Antigravity. Other clients follow as 1.x feature
releases. The skill, hook, MCP and config locations of each client are confirmed against the client when its support
is built. The library never writes `~/.cursor`.

### 3.4 What it does

1. **Discovery.** Finds which supported clients are present on the machine.
2. **Consent.** Asks the user for each client found, and changes nothing for a client without an explicit yes.
3. **Server entry.** Wires the tool's MCP server into each consenting client: an HTTP entry pointing at the server's
   address, and a stdio entry only for a client that cannot speak HTTP.
4. **Skills and hooks.** Installs the tool's skills where the client reads skills and its hooks where it takes hooks.
5. **Least permissions.** Writes the tool's permissions in tiers (read, additive write, change, destructive), from
   the tool's own list. It grants no more than the tool declares and adds to the client's permissions; it never
   removes or widens an entry it did not write.
6. **Service registration** (§3.5), when the tool has a background service.
7. **Uninstall.** Removes exactly what it wrote, and leaves every other entry byte-for-byte as it was.

### 3.5 Service registration, apart from server ownership

ccsrvlib owns the dedicated server: building, starting, running and stopping it. This library only registers and
unregisters the tool's service with the platform, from the command and address the tool gives it: a per-user launchd
agent on macOS, a per-user systemd unit on Linux, a per-user logon task on Windows. It never builds, downloads or runs
a binary or server. The values it takes from ccsrvlib are agreed with ccsrvlib before this section is built.

### 3.6 Config edits

- Each config file is edited with a parser for its format (JSON, TOML or YAML). One format is never written into
  another format's file.
- Where a client has its own command for the change (for example `grok mcp add`), the library uses that command.
- Running install twice changes nothing the second time.

### 3.7 Platforms

macOS on Apple Silicon (arm64) only; Linux x86_64; Windows x86_64; and every other target Code Chi already supports.
Intel macOS (x86_64-apple-darwin) is not supported: there the library reports the platform as unsupported and changes
nothing. Where a client does not exist on a platform, the library says so and moves on.

### 3.8 Tests

- Every test runs against a disposable client home and service fixtures under the team folder. No test reads or
  writes a real client configuration or registers a real service.
- Each supported client has its own tests: discovery; install; a second install changing nothing; a declined consent
  writing nothing; uninstall removing only its own entries and leaving the rest byte-for-byte unchanged.
- Each config format has its own parser test.
- Service registration is tested register and unregister against fixtures; it is proven on Linux and Windows as well
  as macOS (rule 18).

### 3.9 Open

- A tool with only a stdio MCP server (Xiu): whether the library writes a stdio entry for it, or every wired tool
  must run an HTTP server. Bob decides; nothing that depends on it is built until he does.
