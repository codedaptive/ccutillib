# Library crates

This directory belongs to the library lane. The installer scope is accepted for specification, but the installer is not yet implemented.

- `bootstrap-smoke`: a non-published smoke-test crate with one pure function, `greet`, that proves the workspace builds and runs its tests through Make. `greet(name)` returns `hello, ` followed by the supplied name, including when the name is empty. Not product code; it is removed when the approved charter names the product crates.
