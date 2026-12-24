# Library crates

This directory belongs to the library lane. The installer charter is under review.

- `bootstrap-smoke`: a non-published smoke-test crate with one pure function, `greet`, that proves the workspace builds and runs its tests through Make. `greet(name)` returns `hello, ` followed by the supplied name, including when the name is empty. Not product code; to be renamed.
