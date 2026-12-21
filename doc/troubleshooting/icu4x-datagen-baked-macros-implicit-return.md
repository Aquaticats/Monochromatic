# ICU4X datagen 2.4.0 baked data macros fail a crate that denies Clippy `implicit_return`

## Symptom

A crate that sets `implicit_return = "deny"` includes ICU4X `icu4x-datagen` baked data macros in its
own source tree and runs Clippy.
Clippy reports `missing return statement` inside the generated `.rs.data` files,
at the tail expressions of the generated `DataProvider::load` and `DryDataProvider::dry_load` implementations.
The error repeats for every generated marker file,
and the crate's `lint.clippy` fails with `could not compile search-core (lib) due to 14 previous errors`.
The observed output is in this round's report and `doc/planning/` records the `search-core` round that hit it.

## Root cause

`icu4x-datagen` 2.4.0 writes each baked marker as a macro that implements a provider method whose
last expression is an `Ok(...)` or `Err(...)` value.
For example,
`package/music-player/search-core/src/root_order_collator_data/collation_root_v1.rs.data:54-59` contains:

```rust
Ok(icu_provider::DataResponse {
    payload: icu_provider::DataPayload::from_static_ref(Self::SINGLETON_COLLATION_ROOT_V1),
    metadata: icu_provider::DataResponseMetadata::default(),
})
```

and the empty tailoring macro at
`package/music-player/search-core/src/root_order_collator_data/collation_tailoring_v1.rs.data:17`
ends with `Err(icu_provider::DataErrorKind::IdentifierNotFound.with_req(...))`.
The crate denies Clippy's restriction lint `implicit_return` in `package/music-player/search-core/Cargo.toml:9-16`.
An `include!` file belongs to the including crate,
so the generated expansions are checked under that crate's denied lint.
The same pattern reaches generated code from Slint in
[`slint-generated-rust-implicit-return.md`](slint-generated-rust-implicit-return.md).

## Verification

- Failing catalog:
  without a module-level exemption,
  `pants --no-pantsd export-codegen //package/music-player/search-core:lint.clippy`
  reports 14 `missing return statement` errors from the generated `.rs.data` files.
- Passing catalog:
  with `#![allow(clippy::implicit_return)]` in `package/music-player/search-core/src/root_order_collator_data/mod.rs`,
  the same command finishes with no Clippy finding.
- The module attribute is scoped to the generated-data module;
  package-owned Rust in `folder_rail.rs` and `search_index_rank.rs` remains under the denied lint.

## Verified workarounds

Wrap the generated data module with `#![allow(clippy::implicit_return)]` in its `mod.rs`,
beside the `RootOrderCollatorData` provider and its `include!` lines.
The module is `package/music-player/search-core/src/root_order_collator_data/mod.rs`.
The tradeoff is that the generated `.rs.data` files are not checked for explicit returns;
the rest of the crate stays checked.
This mirrors the verified Slint workaround in
[`slint-generated-rust-implicit-return.md`](slint-generated-rust-implicit-return.md).

## What does not work

No alternative was tested in this round.
The denial cannot be removed from the crate without loosening the lint,
and adding `return` to the generated files would edit datagen output.

## Upstream filing decision

Not filing.
This is a consumer-side lint interaction at our module boundary,
the repository already records the same class for Slint generated code,
and the six-constraint upstream check was not run for this internal workaround.
