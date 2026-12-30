---
version: v0.17
status: "Build and test interface in effect; installer scope accepted for specification (creator #204); ccsrvlib contract, inputs, file and entry ownership, overrides proposed, pending Bob; first units §4.1 and §4.2 implemented (creator #645); optional repository configuration files §5 authorized for implementation (creator #796, #797)."
---

# ccutillib specification

This file holds the repository's build and test interface (§1–2), the installer library's specification (§3), its
first units (§4), and optional repository configuration files (§5). The pure first units, the Rust configuration
API (§5.1–3), and the optional subprocess for non-Rust callers (§5.4) are implemented.
The native Python interface (§5.5) is approved for a private pilot on the 1.1 line.
The rest of the installer is specified, not implemented, and there is no release until review allows it.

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
| `make clean` | removes only this checkout's own Cargo build output (§1.4) |
| `make tingclean` | unregisters this checkout from Ting and removes only its own Ting databases (§1.4) |

`CARGO` overrides the cargo binary. `CARGO_TEST_ARGS` is appended to the cargo test call.

### 1.3 When a test target fails

- cargo test exits non-zero: the target exits with cargo's code.
- Zero tests passed: exit 1, `no test ran`. An empty suite is never a pass.
- An unknown tier: exit 2.
- `test-one` without `DIR`, or with a `DIR` other than `.`, `crates` or `crates/<crate>`: exit 2.

On success the target prints `<target>: <n> passed`, where `n` sums every `test result: ok` line.

### 1.4 Cleaning (Bob via creator #464)

`make clean` and `make tingclean` are independent, and neither one runs the other.
- `make clean` removes only this checkout's own Cargo build output. It runs with `CARGO_TARGET_DIR` unset and with
  this checkout's own manifest, and does nothing when there is no build output. It never touches Ting.
- `make tingclean` unregisters this checkout from Ting and removes only this checkout's own Ting databases. It
  never touches the Cargo build output.

**Checks (planned).** After `make clean`, the checkout's Ting databases are still present. After `make tingclean`,
the Cargo build output is still present. `make clean` with no build output exits 0 and changes nothing.

## 2. Crates

`crates/ccutillib` (package `ccutillib`, `publish = false` until a release is approved) is the product library. It
holds descriptor validation (§4.1), platform selection (§4.2) and the overrides value they share (§3.11). All three
are pure and do not depend on repository configuration.

The `config-file` Cargo feature, off by default, adds `ccutillib::config_file` (§5). Only this feature needs
`serde` 1, `toml` and `tempfile` 3. The caller can derive Serde traits on its own settings type. Path construction
and TOML conversion are pure. File operations sit behind a trait in a small interface crate; the filesystem
implementation owns directory creation, safe replacement and relocation. The installer does not use this module.

## 3. Installer

### 3.1 Purpose

One Rust library that every Code Chi tool's `install` and `uninstall` calls, so every tool wires every client the same
way and a client fix made once reaches every tool. Its product crate is `ccutillib` (§2); there is no approved release yet.

### 3.2 Inputs

Every input reaches the library as a plain value from the tool. The library reads no environment variable, asks the
user nothing, and probes neither the machine nor the server.

**Install takes:**
- **descriptor**: the tool's descriptor (§4.1);
- **platform**: the operating system and architecture, as given to platform selection (§4.2);
- **roots**: absolute paths for the home root, the platform's config root, the platform's app-data root, and the
  install-record root (§3.10). Every client location is resolved under these roots, never from the environment.
- **consent answers**: one yes or no for each client that discovery returned. A client with no answer counts as no.
- **overrides**: the set of settings that are on (§3.11). An empty set means every default applies.
- **server state**: what the tool reports after it asked ccsrvlib to stop the server. It is either `stopped` (no
  server was running, or the stop succeeded) or `still-running` (the stop failed).

**Uninstall takes** the descriptor, the platform, the roots and the overrides. It takes no consent answers and no
server state: it removes only what the install record holds, and the tool stops its server after uninstall
(§3.5, step c).

**Discovery** takes the platform and the roots and returns the supported clients present under those roots. The tool
asks its user about each one and passes the answers back as consent answers.

### 3.3 Clients

Version 1.0 supports Claude Code, Codex, Grok Build and Google Antigravity. Other clients follow as 1.x feature
releases. The skill, hook, MCP and config locations of each client are confirmed against the client when its support
is built. The library never writes `~/.cursor`.

### 3.4 What it does

1. **Discovery.** Returns which supported clients are present under the given roots (§3.2).
2. **Consent.** Changes nothing for a client without an explicit yes in the consent answers.
3. **Server entry.** Wires the tool's MCP server into each consenting client: an HTTP entry at
   `http://127.0.0.1:<port>/mcp`, and a stdio entry with the relay command only for a client that cannot speak HTTP.
4. **Skills and hooks.** Copies each skill from the descriptor's source root into the client's skill location, as a
   whole file the tool owns. For each hook it writes an entry into the client's hook configuration (§4.1, hooks). A
   client that has no event of that name gets no entry, and install says so.
5. **Least permissions.** Writes the tool's permissions in tiers (read, additive write, change, destructive), from
   the tool's own list. It grants no more than the tool declares and adds to the client's permissions. An entry it
   did not write is never widened, replaced or removed (§3.10).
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
(in `<config root>/systemd/user`; on Linux the tool passes as the config root `$XDG_CONFIG_HOME` when that is set
and absolute, else `~/.config`, so the library reads no variable itself, §3.2). These are the
names Ting uses today (`com.codedaptive.ccting` at `crates/cli-host/src/install/service/service_label.rs:4` and
`ccting.service` at `systemd_unit_name.rs:5` in creator's Ting snapshot `ting-7917904d25`).

**Register.** Before install, the tool asks ccsrvlib to stop any running server and passes the result as the server
state (§3.2). With `still-running`, only the service file is blocked: it is not written or registered, and install
reports it with the setting `write-service-while-running`. A service started beside a server that holds the lock
would restart in a loop. Client entries, skills and hooks are still installed. A client entry can start the server
through its relay, but that relay finds the running server and uses it, so it cannot cause the loop. With `stopped`, the service file is recorded (§3.10), written and started.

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

**Isolation.** Every test gets its own temporary roots (§3.2) under the team folder: a home root, config root,
app-data root and install-record root made for that test alone. Service fixtures stand in for launchd, systemd and
the Windows task scheduler. No test reads or writes a real client configuration, runs a real client CLI, or registers
a real service. A test whose roots resolve to a real home fails before it writes.

**Kinds** (rule 11). Pure logic (descriptor validation, platform selection, permission tiering, entry building) is
proven by unit tests with no file system. Anything that reads or writes a fixture root or a service fixture is an
integration test.

**Per client** (Claude Code, Codex, Grok Build, Antigravity), each its own tests:
1. Discovery: present when its marker is under the fixture roots; absent otherwise; absent on a platform where the
   client does not exist, with that reported.
2. Install: the server entry, skills, hook entries and permissions land where the client reads them. Each skill is
   copied from the source root, and each hook entry points at the hook's absolute path under the source root.
3. A second install changes no byte.
4. A declined consent writes nothing for that client, while a consenting client in the same run is installed. A
   client with no consent answer is treated as declined.
5. Foreign entries survive: a config holding another tool's entries keeps them byte-for-byte through install and
   uninstall.
6. Uninstall removes exactly what install wrote, and a second uninstall changes nothing.
7. Where the client has its own CLI for the change, a stand-in CLI in the fixture records the calls made, and the
   config file is not edited directly.
8. A hook whose event the client does not have gets no entry, and install reports it.

**Per config format** (JSON, TOML, YAML): round-trip keeps unrelated content; a malformed file is reported and left
unchanged; one format is never written into another's file.

**Inputs (§3.2):** with roots pointed at a test's temporary roots, nothing is written outside them, and the library
reads no environment variable to find a location. Uninstall run without consent answers or a server state removes
what the record holds.

**Permissions:** the written entries match the tool's declared tiers and nothing wider; existing entries are never
removed or widened.

**Service registration:** register and unregister against each platform's service fixture; registering twice
changes nothing; unregister leaves other services alone. Proven on Linux and Windows as well as macOS (rule 18),
since it depends on the platform.

**Owned files (§3.10):** a pre-existing skill, hook or service file that install did not write is skipped and
reported. A file changed since install is left by uninstall and reported. A failed record leaves nothing written. A
control character in a path is refused before anything runs.

**Shared-config entries (§3.10):**
- Collision: a config already holding an entry under this tool's key that the record does not hold keeps it
  byte-for-byte. Install reports it with the setting `change-unowned-entries`.
- A recorded entry that the user changed is left by a second install and by uninstall, and both report it with
  `change-unowned-entries`.
- `overwrite-unowned-files` on does not change a shared config file or any entry in it.

**Malformed-file backup (§3.11):** with `replace-malformed-files`, the backup is recorded and the replaced file holds
only this tool's entries. Uninstall keeps the backup. An existing `<file>.malformed` blocks the replacement unless
`overwrite-unowned-files` is also on.

**Widening (§3.11):** widening an unowned entry within the tool's declared tier needs `change-unowned-entries` only.
Beyond the declared tier, either setting alone is refused, and the entry is widened only with both settings on.

**Service contract (§3.5):** with server state `still-running`, no service file is written, client entries, skills
and hooks are written, and the output names `write-service-while-running`. Uninstall runs in the order of §3.5
against fixtures. Nothing under the fixture state directory is read, written or deleted. A held-port repair
rewrites only the HTTP entries.

**Platforms:** Intel macOS is reported unsupported and nothing is written (§4.2).

### 3.9 Open

- A tool with only a stdio MCP server (Xiu): whether the library writes a stdio entry for it, or every wired tool
  must run an HTTP server. Bob decides; nothing that depends on it is built until he does.
- Login service scope: whether production install registers login services, and whether Windows gets one. Bob
  decides.
- Where the install record (§3.10) lives under the install-record root (§3.2): outside the tool's state directory,
  one per tool.
- ccsrvlib's agreement that the port reaches this library as a plain value from the tool.

### 3.10 Ownership safeguards (proposal)

The library writes two kinds of thing, and owns each kind differently.

**Whole owned files**: skill files, the service file, and every backup install makes (§3.11). This tool writes the
whole file.
- **Install record.** Before writing a file, install records its path and a digest of what it writes. A written file
  is always recorded, and a record that fails leaves nothing written.
- **Never overwrite.** A file already at a path that the record does not hold, or that changed since install wrote
  it, is left as it is, and install says it skipped it (setting `overwrite-unowned-files`).
- **Remove only what is unchanged.** Uninstall removes a recorded file only when it still matches its digest.
  Anything changed is left, and uninstall says so (setting `remove-changed-files`). A recorded service whose file is
  already gone is still unregistered. A backup is never removed by uninstall, because it holds the user's data.

**Entries in shared client configs**: the MCP server entry, hook entries and permission entries. The config file
belongs to the client and its user, never to this tool. The library owns only the entries it records.
- **Install record.** Before writing an entry, install records the file, the entry's key and a digest of the entry.
  A record that fails leaves nothing written.
- **Same-key entries.** An entry under this tool's key that the record does not hold, or a recorded entry the user
  changed since install wrote it, is unowned. Install and uninstall leave it byte-for-byte and report it (setting
  `change-unowned-entries`).
- **Remove only what is unchanged.** Uninstall removes a recorded entry only when it still matches its digest, and
  leaves every other entry and the rest of the file as they were.
- `overwrite-unowned-files` never applies to a shared config file or to an entry in one.

**One line per path.** A path or value holding a control character is refused before anything runs or is written.

### 3.11 Overrides for blocking rules (proposal; Bob via creator #390)

Every rule in this library that blocks an action has its own override. Each override is off by default, so the
default behaviour is the one described above. There is no setting that turns off more than one rule. The overrides
reach the library as one plain value in the install or uninstall call (§3.2), and the pure units take the same value
(§4.1, §4.2). The tool decides how its user sets them, for example a flag named after the setting. The library never
reads an override from the environment or from a file. Every refusal or skip prints the reason and the setting that
would allow the action: `<what> <path or item>: <reason> (override: <setting>)`.

| Rule (section) | Default | Setting | Scope | Effect when on |
|---|---|---|---|---|
| Unsupported or retired platform (§3.7, §4.2) | refuse, write nothing | `allow-unsupported-platform` | one run | installs as if the platform were supported; reported as unsupported in the output |
| Owned file not in the record, or changed since install wrote it (§3.10) | skip and report | `overwrite-unowned-files` | one run, owned files only, never a shared config | overwrites the file and records it with its new digest |
| Owned file changed, at uninstall (§3.10) | leave and report | `remove-changed-files` | one run, owned files only; backups are never removed | removes recorded owned files even if they changed |
| Control character in a value that is not from the descriptor, such as a client config path (§3.10) | refuse before anything runs | `allow-control-characters` | one run | writes the value as given, through the format's parser |
| Install record fails (§3.10) | write nothing | `write-without-record` | one run | writes anyway and reports each file and entry as unrecorded; uninstall cannot remove them |
| Malformed config file (§3.8) | report and leave the file | `replace-malformed-files` | one run, the clients named in the call | moves the old file aside as `<file>.malformed`, recorded as an owned backup that uninstall keeps, and writes a file holding only this tool's entries |
| Unowned entry in a shared config: same key and not recorded, or recorded and changed by the user (§3.10) | leave byte-for-byte and report | `change-unowned-entries` | one run, the entries named in the call | replaces, widens or removes the named entries and records them |
| Server still running (§3.5) | write no service file; the rest of install goes ahead | `write-service-while-running` | one run | writes and registers the service with the server still running |
| Permissions wider than declared (§3.4) | never wider than the tool declares | `allow-wider-permissions` | one run, the tools named in the call | writes the named tools at the tier given in the call |
| Descriptor rule (§4.1) | reject the descriptor | `accept-<rule>`, one per rejection rule, eleven in all (§4.1) | one run | that one rule is not checked; every other rule still is |

**Control characters.** A value in the descriptor is checked by §4.1, so it passes only with
`accept-control-characters`, and `allow-control-characters` does not cover it. A value from anywhere else passes
only with `allow-control-characters`. Neither setting implies the other.

**Malformed-file backup.** The backup is a whole owned file, so the record rule of §3.10 applies to it: it is
recorded before the move, and a record that fails leaves the malformed file where it was. When `<file>.malformed`
already exists, it is an owned file that the record does not hold. Nothing is replaced, and the report names
`overwrite-unowned-files`. With that setting also on, the old backup is overwritten.

**Widening an unowned entry.** `change-unowned-entries` allows changing an entry this tool does not own.
`allow-wider-permissions` allows a tier wider than the tool declares. Widening an unowned entry up to the declared
tier needs `change-unowned-entries`. Widening it beyond the declared tier needs both settings.

**Not in the table.** Declined consent (§3.4) is the user's choice, not a rule of the library. The state-directory
boundary (§3.5) divides the work with ccsrvlib and blocks no action of this library. "One format is never written
into another's file" (§3.6) blocks no action: the library always writes a file in that file's own format, so there
is nothing to allow. A hook event a client does not have (§3.4) is something the client cannot take, not a rule.
No test overrides "never overwrite a real client configuration": every test runs in temporary roots (§3.8).

**Tests (planned).** Each setting gets two tests. With the setting off, the action is refused and the output names
the setting. With it on, the action takes place. That is 40 tests:
- `allow-unsupported-platform`: 2 unit tests of §4.2;
- the eleven `accept-<rule>` settings: 22 unit tests of §4.1;
- the other eight settings: 16 fixture tests in temporary roots (§3.8).
The backup and widening cases in §3.8 are planned on top of these.

**Existing hardcoded blockers.** In the build, `make test` fails on
zero tests (§1.3, "an empty suite is never a pass"). That rule is process, so it goes to Ccutillib-Orc for
prioritization by creator.

## 4. First units

§4.1 and §4.2 are implemented in `crates/ccutillib` (§2). Nothing else in §3 is authorized: no client writes
and no service registration. Each is pure: it takes plain values,
touches no file, process, network or clock, and is proven by unit tests alone, so it needs no fixtures. The fixtures
of §3.8 begin with the first unit that touches a client root.

### 4.1 Tool descriptor and its validation (§3.2)

**Contract.** A tool descriptor is a plain value holding:
- name: the identifier the tool's entries are written under;
- binary: the absolute path of the tool's executable;
- source root: the absolute path of the tool's installed files; every skill and hook path is relative to it;
- relay: the stdio relay command;
- port: optional, the HTTP port; the HTTP entry is always `http://127.0.0.1:<port>/mcp`, so no host is ever taken;
- skills: relative paths under the source root, each copied as a whole file (§3.4);
- hooks: each with an event name (the client's hook event, for example a session start or a tool call), a command
  path relative to the source root, and an optional matcher (plain text naming the tools the hook applies to). The
  entry written for a client runs the command at its absolute path under the source root;
- service: optional, the command, its arguments and its environment as name and value pairs;
- tools: each tool's name and its tier (read, additive write, change, destructive).

Validation takes a descriptor and the overrides (§3.11). It returns either the descriptor, accepted, or every
problem found. Each problem names its field, its rule id and the setting that would accept it. Validation never
stops at the first problem and never changes anything. A rule whose setting is on is not checked.

**Problem order.** A field broken under a rule gives exactly one problem for that rule, however many times it
breaks it. One field broken under two rules gives two problems. Problems come in the order of the rule table
below. Within one rule they follow the contract's field order, and list items within a field follow their index.

| Rule id | A descriptor is rejected when | Setting |
|---|---|---|
| `invalid-name` | the name is empty or holds characters outside lower-case letters, digits and `-` | `accept-invalid-name` |
| `invalid-binary` | the binary is empty or not an absolute path | `accept-invalid-binary` |
| `invalid-source-root` | the source root is empty or not an absolute path | `accept-invalid-source-root` |
| `empty-relay` | the relay command is empty | `accept-empty-relay` |
| `port-zero` | the port is 0 | `accept-port-zero` |
| `control-characters` | any path or value holds a control character | `accept-control-characters` |
| `escaping-path` | a skill or hook path is absolute, drive-relative (§4.1, paths) or climbs out with `..` | `accept-escaping-path` |
| `empty-path` | a skill path or a hook command path is empty | `accept-empty-path` |
| `empty-hook-event` | a hook has an empty event name | `accept-empty-hook-event` |
| `empty-service-command` | a service is present with an empty command | `accept-empty-service-command` |
| `invalid-tool-name` | a tool name is empty or appears twice | `accept-invalid-tool-name` |

A descriptor with no port is accepted; whether it is wired over stdio is §3.9's open question.

**Paths and field labels.** Paths are checked as text, the same way on every platform.
- A path is absolute when it starts with `/` or `\`, with a drive letter and a separator (`C:\` or `C:/`), or is a
  UNC path (`\\server\share`).
- A path is drive-relative when it is a drive letter and a colon not followed by a separator (`C:x`, `C:`). It
  escapes the source root, so it is rejected as escaping.
- A path escapes when any of its components is `..`, with components separated by `/` or `\`.
- A problem's field label uses the contract's names, with list items given by their 0-based index, separated by
  spaces: for example `binary`, `skills 2`, `hooks 0 event`, `service environment 1 value`.

**Tests.** Eighteen unit tests, with an empty overrides value. Each rejection test uses a descriptor broken in that
one way only:
1. a name with an upper-case letter, and an empty name, are rejected;
2. an empty binary, and a relative binary path, are rejected;
3. an empty source root, and a relative source root, are rejected;
4. an empty relay command is rejected;
5. port 0 is rejected;
6. a value with a newline is rejected;
7. an absolute skill path, and a hook path with `..`, are rejected;
8. a hook with an empty event name is rejected;
9. a service with an empty command is rejected;
10. an empty tool name, and a tool name given twice, are rejected;
11. a full valid descriptor (with a hook and its matcher), and one with no port, are accepted;
12. a descriptor broken in several ways reports every problem;
13. every problem carries its field, its rule id and its setting as in the table, and a problem in a list item is
    labelled with its 0-based index (`hooks 0 event`);
14. each absolute form (`/x`, `\x`, `C:\x`, `C:/x`, `\\server\share`) is rejected as a skill path, and each is
    accepted as the binary;
15. a hook path with a `..` component separated by `\` (`a\..\b`) is rejected, and a name merely holding dots
    (`a..b`) is accepted;
16. a drive-relative skill path (`C:x`), and a drive-relative hook path (`C:`), are rejected as `escaping-path`;
17. an empty skill path, and an empty hook command path, are rejected as `empty-path`;
18. a descriptor with a newline in its name and an upper-case letter in its name gives exactly two problems:
    `invalid-name` first, then `control-characters`. Two hooks with empty events give `hooks 0 event` before
    `hooks 1 event`.
The twenty-two override tests (§3.11) come on top of these.

### 4.2 Platform selection (§3.7)

**Contract.** Takes an operating system, an architecture and the overrides (§3.11) as plain values, and never probes
the machine itself. It returns either a supported platform or unsupported with the reason, the rule id and the
setting. Supported now: macOS arm64, Linux x86_64 and Windows x86_64. Linux arm64 and Windows arm64 join the list,
each with its own test, when Code Chi ships for them; until then they are unsupported. Any other target Code Chi
comes to support is added the same way.
- Intel macOS (macOS x86_64) is unsupported because Intel macOS is retired: rule id `retired-platform`.
- Every other pair not on the list is unsupported because it is not a supported target: rule id
  `unsupported-platform`.
- Both rule ids carry the setting `allow-unsupported-platform`. With that setting on, the pair is returned as
  supported by override, still with its reason.
A caller given unsupported writes nothing.

**Tests.** Six unit tests, with an empty overrides value: macOS arm64, Linux x86_64 and Windows x86_64 each return
supported; Intel macOS returns `retired-platform`; Linux arm64 returns `unsupported-platform`; Windows arm64 returns
`unsupported-platform`. Each arm64 test changes to supported when its platform joins the list. The two override
tests (§3.11) come on top of these.

## 5. Optional repository configuration files

**ADR-001 — One file per product (built in wzrtpkywrttsrxtqzrvkmsyvquokkusu; creator #796 and #797).** Share the file operations,
not a settings schema. Each tool can read its own file without knowing about any other tool. The caller chooses
the directory and product, supplies the type, defaults and validation, and decides whether to move an old file.
Relocation transfers bytes rather than decoding and encoding TOML, so it preserves comments and formatting.
This is independent of client configuration edits (§3.6). There is no registry, directory scan, VCS lookup,
parent search, inheritance, override, merge or automatic migration.

### 5.1 Interface

The implementation was built in squash `rlkqtxqmnuqtpqpqslmmtypunoquoupr` (request `wo-lib-004`); the
ADR-001 attribution to `wzrtpkywrttsrxtqzrvkmsyvquokkusu` is incorrect.

With `config-file` enabled, `ccutillib::config_file` exposes `ConfigFile` and `Error`. `Path` is `std::path::Path`;
`DeserializeOwned` and `Serialize` are `serde::de::DeserializeOwned` and `serde::Serialize`.

| `ConfigFile` operation | Result on success |
|---|---|
| `new(dir: &Path, product: &str) -> Result<Self, Error>` | Bind exactly `<dir>/.code-chi/<product>.toml` without accessing disk. |
| `path(&self) -> &Path` | Borrow that path. |
| `exists(&self) -> Result<bool, Error>` | `true` for a file, `false` only if missing. |
| `read<T: DeserializeOwned>(&self) -> Result<Option<T>, Error>` | `Some(value)` decoded from TOML, `None` only if missing. |
| `write<T: Serialize>(&self, value: &T) -> Result<(), Error>` | Create or replace the entire file with the encoded value. |
| `relocate_from(&self, old: &Path) -> Result<(), Error>` | Move the caller's explicit source file unchanged to the unoccupied destination. |

`product` is one nonempty filename stem, not a path or a filename with a `.toml` suffix. Reject empty input,
`.` and `..`, separators (`/` or `\`), drive prefixes, NUL and a supplied `.toml` suffix as `InvalidStem` on
every platform. The implementation also rejects stems ending in a dot or Unicode whitespace, characters below
U+0020, `< > : " / \ | ? *`, a `.toml` suffix regardless of ASCII case, and Windows device names (including those
with extensions). The device names are `CON`, `PRN`, `AUX`, `NUL`, `CONIN$`, `CONOUT$`, and `COM` or `LPT` followed
by a single digit 0–9 or ¹, ², ³. For this comparison only, take the part before the first dot (or the whole stem
if there is no dot), trim only trailing ASCII spaces and compare without regard to ASCII case.
`my.tool`, `two words`, `設定` and `com10` are valid stems. For example, `ConfigFile::new(dir, "findings")`
selects `<dir>/.code-chi/findings.toml`.

### 5.2 File and error behavior

- Neither `exists` nor `read` writes anything, even when `.code-chi` is absent. A directory at the file path,
  denied access or another filesystem error is not absence. `Io` preserves the underlying I/O error kind.
  Invalid TOML or a mismatch with `T` gives `Decode`, not a default value.
- Only `write` and `relocate_from` may create `.code-chi`, and only when needed. Encode before writing;
  serialization failure gives `Encode`. Stage the complete file in the destination directory and replace the
  target atomically. A failed write leaves any existing file intact.
- Relocation never overwrites an entry, even if the bytes match or the entry appears during the move. Use a
  no-replace operation to publish the complete file. An occupied destination gives `Conflict` even if the source
  is missing or unreadable; with an unoccupied destination a missing source gives `Io` with kind `NotFound` and
  other source read failures retain their I/O kind. Do not remove the source before the destination is complete.
  If removing the source then fails, return `SourceRetained` with both copies intact. Every failure preserves
  the source.

### 5.3 Acceptance examples

Use local Make targets (§1) with Jin off. Check stem validation without disk access. In disposable project-local
fixtures, show that missing reads create nothing, typed values round-trip, malformed input is reported unchanged,
and a failed replacement preserves the prior bytes. Move a file with comments and verify exact bytes and source
removal. On collision verify both originals survive. Distinguish failure to remove the source after publication
from failure to publish. In the replacement fixture, close the original reader before writing on Windows; on other
platforms, keep it open across replacement and check that it still reads the original bytes. In both cases, read
back the complete replacement through `ConfigFile`. Keep the default build independent of the feature. Never use
live client files.

### 5.4 `cc-config` subprocess

**ADR-002 — Share the Rust file operations with Python (accepted, creator #952 and #959).** Both Python callers
can invoke one local binary instead of implementing file handling twice. TOML on the streams preserves TOML
value types without a JSON translation. The `ccutillib` binary target `cc-config` requires `config-file` and adds
no dependencies or distribution mechanism. It calls `ConfigFile` for all paths and file operations. The caller
still owns the settings schema, defaults, validation and decision to relocate.

Pass the verb and each argument separately as UTF-8, in exactly the order shown. `DIR` and `OLD` are literal
paths supplied by the caller. `PRODUCT` is the stem from §5.1. Only `write` reads stdin.

| Invocation | Behavior on success |
|---|---|
| `cc-config path DIR PRODUCT` | Emit the path in UTF-8 followed by one LF. Do not access disk. |
| `cc-config read DIR PRODUCT` | Read a `toml::Table` and emit it as one UTF-8 TOML document. |
| `cc-config write DIR PRODUCT` | Read stdin through EOF and parse one UTF-8 TOML document as a `toml::Table` before writing the whole file. |
| `cc-config relocate DIR PRODUCT OLD` | Move `OLD` to the configured path without parsing the bytes or overwriting an entry (§5.2). |

`read` and `write` preserve values, not comments or formatting. Empty TOML is a valid empty table. A successful
read can therefore produce zero bytes. Use the exit status, not the length of stdout, to detect a missing file.

| Exit | Meaning |
|---|---|
| `0` | Success. Stderr is empty. Only `path` and `read` produce stdout. |
| `1` | Other I/O or internal failure. |
| `2` | Unknown verb, wrong argument count, invalid UTF-8 argument or `InvalidStem`. |
| `3` | `read` returned `None` or `relocate_from` returned `Io` with kind `NotFound`. |
| `4` | `Conflict` (§5.2), including an occupied destination with a missing source. |
| `5` | `SourceRetained`: the complete destination and the source both exist. |
| `6` | Invalid UTF-8 in the document or a TOML decode or encode error, including a malformed file on `read`. |

On failure emit no result on stdout. Write a short diagnostic to stderr without configuration contents. Callers
branch on the exit status, not diagnostic text, and discard any partial output if a stream fails.

**Acceptance examples.** Invoke the binary on disposable fixtures (§5.3). Distinguish a missing file, an empty
file and malformed TOML by exits `3`, `0` and `6` respectively. Check that invalid input leaves the prior file
intact, successful writes and moves are silent, a typed value survives a write and read, and a relocation
collision preserves both files.

### 5.5 Native Python configuration pilot

**ADR-003 — Call Rust directly for reads and explicit relocation (accepted, creator #980, #999 and #1104).**
Both Python callers need these two operations without starting a process for each call. A separate private
Rust `cdylib`, `ccutillib-python`, uses PyO3 and the public `ConfigFile` interface with `config-file` enabled.
This keeps the Python toolchain out of the Rust library and `cc-config`. The subprocess retains all four
verbs (§5.4) for agents, diagnostics and scripts. The binding neither invokes it nor retries a failed move:
the destination may already contain the complete file.

**Interface.** The wheel distribution and import name are both `ccutillib`. The pilot version is `0.1.0`;
`ccutillib.__version__` matches the installed distribution metadata. There are exactly two public functions.
All arguments are UTF-8 encodable Python `str` values. `dir` and `old` are literal paths; `product` is the
stem from §5.1. The caller owns the settings schema, defaults, validation and decision to relocate.

- `read(dir, product) -> str | None` reads a `toml::Table` through Rust and returns TOML text as in §5.4.
  Only a missing file returns `None`. An empty document returns a string, which may be empty. Check
  `result is None`, not truthiness. Reading creates nothing.
- `relocate(dir, product, old) -> None` calls `relocate_from` with the explicit source `old`. It moves the
  bytes unchanged without parsing or overwriting (§5.2) and returns `None` on success.

There is no native `path` or `write` function. Branch on exception type, not diagnostic text. Diagnostics
must not include configuration contents.

| Failure | Python exception |
|---|---|
| Invalid product stem | `ValueError` |
| `read`: invalid UTF-8, malformed TOML or TOML conversion failure | `ccutillib.TomlError` (subclass of `ValueError`) |
| Occupied destination, even if `old` is missing or unreadable | `FileExistsError` |
| Missing `old` with an unoccupied destination | `FileNotFoundError` |
| `SourceRetained`: destination complete, source removal failed, both copies remain | `ccutillib.SourceRetainedError` (subclass of `OSError`) |
| Other I/O failure | `OSError` or its corresponding subclass, preserving the underlying error kind |

**Installed-wheel proof.** Target CPython 3.11 and later. Prefer `abi3-py311` when supported by the pinned
toolchain; otherwise build wheels for the exact interpreters. Stage pinned PyO3 and maturin dependencies
locally. Use Make with Jin off to build offline with maturin and install the local wheel offline into a fresh
project-local virtual environment for each interpreter. Run Python in isolated mode outside the source tree.
Verify that the imported module comes from that environment and that its version matches the wheel.

Use separate disposable fixtures (§5.3) to compare the native and §5.4 results:

- Write a TOML fixture with a comment and a `false` setting under `[windows]`. Relocate it explicitly,
  compare the destination bytes with the original and check that the source is gone. Read the destination
  and parse the returned TOML. The setting must be present and false, not absent.
- Distinguish missing, empty and malformed documents: respectively `None`, a string representing an empty
  table and `ccutillib.TomlError` (CLI exits `3`, `0` and `6`).
- Attempt relocation onto an occupied destination. Expect `FileExistsError` (CLI exit `4`) and verify that
  both originals are unchanged.

Record separate macOS arm64 results for CPython 3.11.17 on Mini first and 3.15.2 on Zeta second. A wheel
tag is not evidence of execution. Report any unverified target, the source commit, wheel path and SHA-256,
actual Python, ABI and platform tags, tool versions and reproducible Make steps. The pilot does not authorize
a global install, a live migration or an external release.
