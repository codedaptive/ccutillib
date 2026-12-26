# Library crates

This directory belongs to the library lane.

- `ccutillib`: the non-published product library, with pure descriptor validation, platform selection and their shared overrides. Client writes and service registration remain unimplemented. The validator rejects empty and drive-relative skill and hook paths under separate rules, each with its own override; see [the specification](../SPEC.md).
