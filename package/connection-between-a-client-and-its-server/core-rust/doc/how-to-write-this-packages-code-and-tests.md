# How to write this package's code and tests

Write the Rust code the way its sibling crates do,
with the comment template of the `dum-dum-non-ts` skill.
Keep public names free of any one program's words:
a browser,
`mvm` and any other program with a client and a server share this crate.

Tests stand beside the file they test as `_tests.rs` sidecars,
mounted with `#[cfg(test)] #[path = "..."]` from that file.
Every test binary starts with an empty home through `use monochromatic_empty_home as _;`.
