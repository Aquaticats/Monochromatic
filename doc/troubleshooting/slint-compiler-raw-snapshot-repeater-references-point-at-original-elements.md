# `i-slint-compiler` 1.19.1 raw snapshot leaves repeater item and index references pointing at the original elements

## Symptom

A reader of the raw early document returned by `load_root_file_with_raw_type_loader` sees
`Expression::RepeaterModelReference` and `Expression::RepeaterIndexReference` values
whose `element` weak pointer no longer upgrades after the call returns.
The compose generator refused every `for` binding that reads its item or index with:

```text
example/repeated_rows.slint:44: a repeated row's item outside its row can't be written as Compose yet
example/repeated_rows.slint:45: a repeated row's index outside its row can't be written as Compose yet
```

Bindings that do not use the loop item or index (`if` conditions over parent properties,
`for` rows that only use parent properties) worked,
so the failure was tied to the repeater references,
not to the raw document in general.

## Root cause

Read from the installed crate source at
`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/i-slint-compiler-1.19.1/`.

`Snapshotter::snapshot_expression` copies an `Expression::RepeaterModelReference` or
`Expression::RepeaterIndexReference` by upgrading the original element and taking a new weak pointer
to that original element (`typeloader.rs:805-835`):

```rust
Expression::RepeaterIndexReference { element } => Expression::RepeaterIndexReference {
    element: if let Some(el) = element.upgrade() {
        Rc::downgrade(&el)
    } else {
        Weak::default()
    },
},
Expression::RepeaterModelReference { element } => Expression::RepeaterModelReference {
    element: if let Some(el) = element.upgrade() {
        Rc::downgrade(&el)
    } else {
        Weak::default()
    },
},
```

Unlike `PropertyReference`,
whose named reference is snapshotted through the loader's element map,
these weak pointers are not redirected to the snapshot document's elements.
`Snapshotter::finalize` snapshots the kept original elements and then drops the `keep_alive_elements` vector,
releasing every original element unless something else still owns it (`typeloader.rs:222-230`):

```rust
let mut elements = std::mem::take(&mut self.keep_alive_elements);
while !elements.is_empty() {
    for (s, t) in elements.iter_mut() {
        self.snapshot_element(s, &mut t.borrow_mut());
    }
    elements = std::mem::take(&mut self.keep_alive_elements);
}
```

`load_root_file_with_raw_type_loader` returns the lowered `TypeLoader` as the middle tuple element
beside the raw snapshot (`lib.rs:549-557`):

```rust
pub async fn load_root_file_with_raw_type_loader(
    ...
) -> (diagnostics::BuildDiagnostics, typeloader::TypeLoader, Option<typeloader::TypeLoader>) {
    let mut loader = prepare_for_compile(&mut diagnostics, compiler_config, path);
    let raw_type_loader = loader.load_root_file(path, source_code, true, &mut diagnostics).await;
    (diagnostics, loader, raw_type_loader)
}
```

That original loader still owns the elements the weak references name.
When the generator named it `_loader` and dropped it at the end of `read()`,
every upgraded weak pointer became `None`;
when it is kept beside the raw loader,
the weak pointers upgrade again.

## Verification

Version under test:
`i-slint-compiler 1.19.1` from crates.io,
Cargo.lock checksum `1667da24d1930e9f28e41a987e74611c6c923598d7c67a338ed585ad8b43a900`.

Harness:
the generator's own example fixtures and `compose-from-slint` binary:

```sh
cd package/compose-from-slint/cli
cargo build --locked
./target/release/compose-from-slint \
  --slint-file example/repeated_rows.slint \
  --component '*' --kotlin-package test.screens --output-folder out
```

Patterns that fail without keeping the lowered loader:

- `for row[index] in root.rows : ToggleRow { item: row; row-index: index; }`
  refuses both `RepeaterModelReference` and `RepeaterIndexReference` bindings.
- `for line[index] in root.lines : HorizontalLayout { if line.note != "" : Text { ... } }`
  refuses the condition's item reference and the bindings inside the conditional.
- `example/conditional_row.slint` has no repeater reference and is written cleanly either way.

Patterns that work after keeping the lowered loader:

- All five fixtures `conditional_row`,
  `repeated_rows`,
  `if_in_for`,
  `for_in_if` and
  `repeated_sources` generate,
  and the Rust tests pass (`cargo nextest run --locked --release`).
- The Kotlin compile test generates and compiles the output of all five fixtures.

Evidence logs from the rented run are in the run's `keep/` folder:
`red-beam-1.log` (refusal before the workaround) and `green-beam-4.log`.

## Verified workaround

`package/compose-from-slint/cli/src/reading_a_slint_file.rs` keeps the middle loader alive beside the raw loader
in `ReadSlint.keep_alive`.
Because the snapshot element and the original element are different allocations,
`package/compose-from-slint/cli/src/writing_kotlin/element/mod.rs` finds the owning scope first by element address and then by the element's written source location.

Tradeoffs:

- The generation run holds the lowered loader's document tree in memory until generation ends.
- Matching by source location assumes one repeated element per written location;
  two distinct repeated elements cannot share one source span in a `.slint` file.

## What does not work

- Keeping only the raw `TypeLoader` drops the original elements and leaves every repeater weak pointer dead.
- Matching `RepeaterModelReference` against the snapshot document's element addresses fails because the snapshot expression still points at the original allocation.

## Upstream filing decision

Not filed.
The defect belongs to `i-slint-compiler`'s snapshotter (constraint 1 passes),
and upstream can redirect these two expression variants through the element map (constraint 2 passes).
The contribution policy and existing tracker were not checked (constraints 3 to 6 not assessed),
so this record is not a filing draft and no issue or comment was posted.
