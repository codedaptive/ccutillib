---
version: v0.8
status: build and test interface in effect; installer scope accepted for specification (creator #204); ccsrvlib contract, file ownership safeguards and first units proposed, pending Bob; not implemented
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

A tool describes itself in plain values (§4.1): its name, its binary, its stdio relay command, its HTTP port when it
has one, its skills, its hooks, its login service when it has one, and its tools with each tool's permission tier.
The values about the server come from ccsrvlib's identity, passed through by the tool. The library needs nothing
from any Code Chi tool or from MOOT at run time.

### 3.3 Clients

Version 1.0 supports Claude Code, Codex, Grok Build and Google Antigravity. Other clients follow as 1.x feature
releases. The skill, hook, MCP and config locations of each client are confirmed against the client when its support
is built. The library never writes `~/.cursor`.

### 3.4 What it does

1. **Discovery.** Finds which supported clients are present on the machine.
2. **Consent.** Asks the user for each client found, and changes nothing for a client without an explicit yes.
3. **Server entry.** Wires the tool's MCP server into each consenting client: an HTTP entry at
   `http://127.0.0.1:<port>/mcp`, and a stdio entry with the relay command only for a client that cannot speak HTTP.
4. **Skills and hooks.** Installs the tool's skills where the client reads skills and its hooks where it takes hooks.
5. **Least permissions.** Writes the tool's permissions in tiers (read, additive write, change, destructive), from
   the tool's own list. It grants no more than the tool declares and adds to the client's permissions; it never
   removes or widens an entry it did not write.
6. **Service registration** (§3.5), when the tool has a background service.
7. **Uninstall.** Removes exactly what it wrote, and leaves every other entry byte-for-byte as it was (§3.10).

### 3.5 Service registration and the ccsrvlib contract (proposal, pending Bob)

**Ownership.** ccsrvlib owns the server: starting, supervising, locking, serving, stopping, and its state directory.
This library registers and unregisters the tool's login service and writes client entries. It never links a server
crate, never builds, downloads or runs a binary or server, never checks versions, and never reads, writes or deletes
the tool's state directory.

**Values from ccsrvlib's identity.** The tool name (`[a-z0-9-]`; it keys every entry, skill, hook, permission and
the service), the binary's absolute path, the stdio relay command, the HTTP port, the service command, and the
service environment as a list of name and value pairs, written as given. The library knows no variable names.

**Port.** The port is recorded once by ccsrvlib and the server binds it on every restart. If another program holds
it, the server turns HTTP off and keeps serving on its socket. Repair is re-running install: the tool asks ccsrvlib to
pick a new port, and this library rewrites the HTTP entries; all else stays as it was.

**Labels.** launchd `com.codedaptive.<name>` (in `~/Library/LaunchAgents`); systemd user unit `<name>.service`
(in `$XDG_CONFIG_HOME/systemd/user` when that is set and absolute, else `~/.config/systemd/user`). These match the
names Ting already uses (`com.codedaptive.ccting` at `crates/cli-host/src/install/service/service_label.rs:4` and
`ccting.service` at `systemd_unit_name.rs:5` in creator's Ting snapshot `ting-7917904d25`), so an existing Ting
install needs no migration.

**Register.** The tool first stops any running server through ccsrvlib. If it cannot, nothing is written: a service
started beside a server holding the lock would restart in a loop. Then the service file is recorded (§3.10), written
and started.

**Uninstall order.** (a) Remove the client entries, so no relay starts the server again. (b) Unregister the
service. (c) The tool stops its running server through ccsrvlib. (d) Only on the user's purge does the tool delete
its state directory; this library never does.

**Pending scope.** Ting removes recorded login services on uninstall, and that behaviour is kept. Registering a
login service in production, and any Windows service (a per-user logon task), are pending Bob (§3.9).

### 3.6 Config edits

- Each config file is edited with a parser for its format (JSON, TOML or YAML). One format is never written into
  another format's file.
- Where a client has its own command for the change (for example `grok mcp add`), the library uses that command.
- Running install twice changes nothing the second time.

### 3.7 Platforms

Supported now: macOS on Apple Silicon (arm64) only, Linux x86_64 and Windows x86_64. Linux arm64 and Windows arm64
are supported once Code Chi ships for them, as is any other target Code Chi comes to support (§4.2).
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

**File ownership (§3.10):** a pre-existing file install did not write is skipped and reported; a file changed since
install is left by uninstall and reported; a failed record leaves nothing written; a control character in a path is
refused before anything runs.

**Service contract (§3.5):** a running server that cannot be stopped leaves no service file; uninstall runs in the
order of §3.5 against fixtures; nothing under the fixture state directory is read, written or deleted; a held-port
repair rewrites only the HTTP entries.

**Platforms:** Intel macOS is reported unsupported and nothing is written (§4.2).

### 3.9 Open

- A tool with only a stdio MCP server (Xiu): whether the library writes a stdio entry for it, or every wired tool
  must run an HTTP server. Bob decides; nothing that depends on it is built until he does.
- Login service scope: whether production install registers login services, and whether Windows gets one. Bob
  decides.
- Where the install record (§3.10) lives: outside the tool's state directory, one per tool.
- ccsrvlib's agreement that the port reaches this library as a plain value from the tool.

### 3.10 File ownership safeguards (proposal)

- **Install record.** Before writing a file or entry, install records it, with a digest of what it writes, in the
  tool's install record. A written file is always recorded; a record that fails leaves nothing written.
- **Never overwrite.** A file already at a path that the record does not hold, or that changed since install wrote
  it, is left as it is, and install says it skipped it.
- **Remove only what is unchanged.** Uninstall removes a recorded file or entry only when it still matches its
  digest; anything changed is left, and uninstall says so. A recorded service whose file is already gone is still
  unregistered.
- **One line per path.** A path or value holding a control character is refused before anything runs or is written.

### 3.11 Overrides for blocking rules (proposal; Bob via creator #390)

Every rule in this library that blocks an action has its own override. Each override is off by default, so the
default behaviour is the one described above. There is no setting that turns off more than one rule. An override
reaches the library as a plain value in the tool's install or uninstall call. The tool decides how its user sets
it, for example a flag named after the setting. The library never reads an override from the environment or from
a file. Every refusal or skip prints the reason and the setting that would allow the action:
`<what> <path or item>: <reason> (override: <setting>)`.

| Rule (section) | Default | Setting | Scope | Effect when on |
|---|---|---|---|---|
| Unsupported platform (§3.7, §4.2) | refuse, write nothing | `allow-unsupported-platform` | one run | installs as if the platform were supported; reported as unsupported in the output |
| Foreign file, or a file changed since install wrote it (§3.10) | skip and report | `overwrite-unowned-files` | one run, every client the run touches | overwrites the file, whether foreign or changed, and records it with its new digest |
| Changed file at uninstall (§3.10) | leave and report | `remove-changed-files` | one run | removes recorded files and entries even if they changed |
| Control character in a value that is not from the descriptor, such as a client config path (§3.10) | refuse before anything runs | `allow-control-characters` | one run | writes the value as given, through the format's parser |
| Install record fails (§3.10) | write nothing | `write-without-record` | one run | writes anyway and reports each file as unrecorded; uninstall cannot remove those files |
| Malformed config file (§3.8) | report and leave the file | `replace-malformed-files` | one run, the clients named in the call | replaces the file with one holding only this tool's entries; the old file is kept beside it as `<file>.malformed` |
| Entry this tool did not write (§3.4) | never widened or removed | `change-unowned-entries` | one run, the entries named in the call | widens or removes the named entries |
| Server not stopped (§3.5) | write nothing | `write-service-while-running` | one run | writes and registers the service with the server still running |
| Permissions wider than declared (§3.4) | never wider than the tool declares | `allow-wider-permissions` | one run, the tools named in the call | writes the named tools at the tier given in the call |
| Descriptor rule (§4.1) | reject the descriptor | `accept-<rule>`, one per rejection rule in §4.1 (eight) | one run | that one rule is not checked; every other rule still is |

**Control characters.** A value in the descriptor is checked by §4.1, so it passes only with
`accept-control-characters`, and `allow-control-characters` does not cover it. A value from anywhere else passes
only with `allow-control-characters`. Neither setting implies the other.

**Not in the table.** Declined consent (§3.4) is the user's choice, not a rule of the library. The state-directory
boundary (§3.5) divides the work with ccsrvlib and blocks no action of this library. "One format is never written
into another's file" (§3.6) blocks no action: the library always writes a file in that file's own format, so there
is nothing to allow. No test overrides "never overwrite a real client configuration": every test runs in a
temporary home (§3.8).

**Tests (planned).** Each setting gets two tests. With the setting off, the action is refused and the output names
the setting. With it on, the action takes place. That is 34 tests:
- `allow-unsupported-platform`: 2 unit tests of §4.2.
- The eight `accept-<rule>` settings: 16 unit tests of §4.1.
- The other eight settings: 16 fixture tests in a temporary home (§3.8).

**Existing hardcoded blockers.** The library has no code yet, so it has none. In the build, `make test` fails on
zero tests (§1, "an empty suite is never a pass"). That rule is process, so it goes to Ccutillib-Orc, for
prioritization by creator.

## 4. Proposed first units (pending review)

Proposals only. Neither is approved for implementation, and no code exists. Each is pure: it takes plain values,
touches no file, process, network or clock, and is proven by unit tests alone, so it needs no fixtures. The fixtures
of §3.8 begin with the first unit that touches a client home.

### 4.1 Tool descriptor and its validation (§3.2)

**Contract.** A tool descriptor is a plain value holding:
- name: the identifier the tool's entries are written under;
- binary: the absolute path of the tool's executable;
- relay: the stdio relay command;
- port: optional, the HTTP port; the HTTP entry is always `http://127.0.0.1:<port>/mcp`, so no host is ever taken;
- skills and hooks: lists of relative paths inside the tool's own files;
- service: optional, the command, its arguments and its environment as name and value pairs;
- tools: each tool's name and its tier (read, additive write, change, destructive).

Validation takes a descriptor and returns either the descriptor, accepted, or every problem found, each naming its
field. It never stops at the first problem and never changes anything. A descriptor is rejected when:
- the name is empty or holds characters outside lower-case letters, digits and `-`;
- the binary is empty or not an absolute path;
- the relay command is empty;
- the port is 0;
- any path or value holds a control character;
- a skill or hook path is absolute or climbs out with `..`;
- a service is present with an empty command;
- a tool name is empty or appears twice.

A descriptor with no port is accepted; whether it is wired over stdio is §3.9's open question.

**Tests.** Ten unit tests, each rejection test with a descriptor broken in that one way only:
1. a name with an upper-case letter, and an empty name, are rejected;
2. an empty binary, and a relative binary path, are rejected;
3. an empty relay command is rejected;
4. port 0 is rejected;
5. a value with a newline is rejected;
6. an absolute skill path, and a hook path with `..`, are rejected;
7. a service with an empty command is rejected;
8. an empty tool name, and a tool name given twice, are rejected;
9. a full valid descriptor, and one with no port, are accepted;
10. a descriptor broken in several ways reports every problem.

### 4.2 Platform selection (§3.7)

**Contract.** Takes an operating system and an architecture as plain values (never probing the machine itself) and
returns either a supported platform or unsupported with the reason. Supported now: macOS arm64, Linux x86_64 and
Windows x86_64. Linux arm64 and Windows arm64 join the list, each with its own test, when Code Chi ships for them;
until then they are unsupported. Any other target Code Chi comes to support is added the same way. Intel macOS
(macOS x86_64) is
unsupported with the reason that Intel macOS is retired, and every other pair not on the list is unsupported with the
reason that it is not a supported target. A caller given unsupported writes nothing.

**Tests.** Six unit tests: macOS arm64, Linux x86_64 and Windows x86_64 each return supported; Intel macOS returns
unsupported as retired; Linux arm64 returns unsupported as not a supported target; Windows arm64 returns unsupported
as not a supported target. Each arm64 test changes to supported when its platform joins the list.
