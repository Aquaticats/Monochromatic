# Assert fresh source and layered builds fixtures

Status:
unapproved and non-final.

This folder holds the cheap fixture inputs for the real-Cargo controls in
`tests/assert_fresh_source_and_layered_builds.rs`.

- `layered-crate/`:
  a dependency-free library and binary crate materialized into a disposable tree,
  given a lock by real Cargo,
  and converted into the layered build's stand-in tree before a real
  `cargo check --offline --locked --lib --bins` runs in that tree.
  The `.fixture` suffix keeps these files out of this repository's Cargo packages.

The other controls write their tiny probe crate or reuse the committed
`fixtures/check-sidecar-programs` crates without changing them.
