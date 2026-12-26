# ccutillib

Code Chi installation utilities. The installer is not yet implemented. Descriptor validation and platform selection are authorized for coding in the planned product library `crates/ccutillib`; client writes and service registration are not authorized. The descriptor validation specification checks paths as text consistently across platforms and uses zero-based indexes in problem field labels. See [SPEC.md](SPEC.md) for the rules, scope and open questions.

## Test targets

The Cargo workspace includes the non-published `bootstrap-smoke` crate. `make test GROUP=unit|integration|all` runs the selected workspace tests offline. `make test-one DIR=crates/<crate> GROUP=unit|integration|all` selects a crate by directory name; use `DIR=.`, `DIR=crates`, or `DIR=crates/` to select the whole workspace. The default tier is `unit`; `GROUP` takes precedence, and a tier supplied in `CLASS` is used only when `GROUP` is empty. Both targets fail if the test command fails or no tests pass. `make check` (also available as `make clippy`) runs offline workspace Clippy on all targets with warnings treated as errors.

## Cleanup targets

`make clean` runs Cargo clean with this checkout's manifest and `CARGO_TARGET_DIR` unset when its `target` directory exists and is not a symlink. Otherwise, it removes nothing. It does not run `tingclean`.

`make tingclean` attempts to unregister this checkout from Ting if `ccting` is available, then removes regular, non-symlink Ting database and search database files from this checkout's `.ccting` directory and reports the number of files and bytes removed. Other files, including `.ccting/.gitignore`, are left in place. If the directory is absent or is a symlink, it removes nothing; repeated runs are safe. It does not run Cargo clean.
