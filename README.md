# ccutillib

Code Chi installation utilities. The installer scope is accepted for specification; the installer is not yet implemented. See [SPEC.md](SPEC.md) for the scope and open questions.

## Test targets

The Cargo workspace includes the non-published `bootstrap-smoke` crate. `make test GROUP=unit|integration|all` runs the selected workspace tests offline. `make test-one DIR=crates/<crate> GROUP=unit|integration|all` selects a crate by directory name; use `DIR=.`, `DIR=crates`, or `DIR=crates/` to select the whole workspace. The default tier is `unit`; `GROUP` takes precedence, and a tier supplied in `CLASS` is used only when `GROUP` is empty. Both targets fail if the test command fails or no tests pass. `make check` (also available as `make clippy`) runs offline workspace Clippy on all targets with warnings treated as errors.
