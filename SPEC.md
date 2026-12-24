---
version: v0.3
status: build and test interface in effect; installer scope accepted for specification (creator #204); first units proposed, pending review; not implemented
---

# ccutillib specification

This file holds the repository's build and test interface (§1–2), the installer library's specification (§3) and its
proposed first units (§4).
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

### 3.8 Test plan

**Isolation.** Every test runs against disposable fixtures under the team folder: a fake client home per test, with
`HOME` (and the platform's config and app-data roots) pointed into it, and service fixtures in place of launchd,
systemd and the Windows task scheduler. No test reads or writes a real client configuration, runs a real client
CLI, or registers a real service. A test that finds itself pointed at a real home fails before it writes.

**Kinds** (rule 11). Pure logic (descriptor validation, platform selection, permission tiering, entry building) is
proven by unit tests with no file system. Anything that reads or writes a fixture home or a service fixture is an
integration test.

**Per client** (Claude Code, Codex, Grok Build, Antigravity), each its own tests:
1. Discovery: present when its marker is in the fixture home; absent otherwise; absent on a platform where the
   client does not exist, with that reported.
2. Install: the server entry, skills, hooks and permissions land where the client reads them.
3. A second install changes no byte.
4. A declined consent writes nothing for that client, while a consenting client in the same run is installed.
5. Foreign entries survive: a config holding another tool's entries keeps them byte-for-byte through install and
   uninstall.
6. Uninstall removes exactly what install wrote, and a second uninstall changes nothing.
7. Where the client has its own CLI for the change, a stand-in CLI in the fixture records the calls made, and the
   config file is not edited directly.

**Per config format** (JSON, TOML, YAML): round-trip keeps unrelated content; a malformed file is reported and left
unchanged; one format is never written into another's file.

**Permissions:** the written entries match the tool's declared tiers and nothing wider; existing entries are never
removed or widened.

**Service registration:** register and unregister against each platform's service fixture; registering twice
changes nothing; unregister leaves other services alone. Proven on Linux and Windows as well as macOS (rule 18),
since it depends on the platform.

**Platforms:** Intel macOS is reported unsupported and nothing is written (§4.2).

### 3.9 Open

- A tool with only a stdio MCP server (Xiu): whether the library writes a stdio entry for it, or every wired tool
  must run an HTTP server. Bob decides; nothing that depends on it is built until he does.

## 4. Proposed first units (pending review)

Proposals only. Neither is approved for implementation, and no code exists. Each is pure: it takes plain values,
touches no file, process, network or clock, and is proven by unit tests alone, so it needs no fixtures. The fixtures
of §3.8 begin with the first unit that touches a client home.

### 4.1 Tool descriptor and its validation (§3.2)

**Contract.** A tool descriptor is a plain value holding:
- name: the identifier the tool's entries are written under;
- binary: the tool's executable;
- server: an HTTP address, a stdio command, or both;
- skills and hooks: lists of relative paths inside the tool's own files;
- service: optional, the command and arguments the platform starts;
- tools: each tool's name and its tier (read, additive write, change, destructive).

Validation takes a descriptor and returns either the descriptor, accepted, or every problem found, each naming its
field. It never stops at the first problem and never changes anything. A descriptor is rejected when:
- the name is empty or holds characters outside lower-case letters, digits and `-`;
- the binary is empty;
- it has no server at all;
- an HTTP address is not an `http` URL on a loopback host;
- a skill or hook path is absolute or climbs out with `..`;
- a service is present with an empty command;
- a tool name is empty or appears twice.

Whether a stdio-only descriptor may be wired is §3.9's open question; validation accepts it, and wiring decides.

**Tests.** One unit test per rejection rule, each with a descriptor broken in that one way; one accepting a full
valid descriptor; one showing a descriptor broken in several ways reports every problem.

### 4.2 Platform selection (§3.7)

**Contract.** Takes an operating system and an architecture as plain values (never probing the machine itself) and
returns either a supported platform or unsupported with the reason. Supported: macOS arm64, Linux x86_64, Windows
x86_64, and any other target Code Chi lists as supported, added to the list by name. Intel macOS (macOS x86_64) is
unsupported with the reason that Intel macOS is retired, and every other pair not on the list is unsupported with the
reason that it is not a supported target. A caller given unsupported writes nothing.

**Tests.** One unit test per supported pair returning it; Intel macOS returning unsupported with its reason; one
unlisted pair returning unsupported.
