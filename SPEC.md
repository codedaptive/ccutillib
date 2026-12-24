---
version: v0.1
status: build and test interface in effect; installer charter in review
---

# ccutillib specification

The installer library's behaviour is specified here once its charter is approved. Until then this file holds only the
repository's build and test interface.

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
