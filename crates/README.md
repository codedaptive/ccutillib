# Library crates

This directory belongs to the library lane.

- `ccutillib`: the non-published product library, with pure descriptor validation, platform selection and their shared overrides. Client writes and service registration remain unimplemented. The current validator does not yet reject empty or drive-relative skill and hook paths required by [the specification](../SPEC.md).
