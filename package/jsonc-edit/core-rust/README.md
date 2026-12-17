# monochromatic-jsonc-edit

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

Comment-preserving JSONC parse,
immutable edit and canonical emit for Rust.

This crate is the native sibling of the TypeScript package `@monochromatic-dev/jsonc-edit-core-ts`.
Both implement the same supported behavior:
a JSONC document is an object or array root,
`//` and `/* */` comments are data rather than discarded trivia,
trailing commas are accepted,
JSON5-only forms are rejected,
and output is canonical rather than byte-preserving.

## Model

- Every object key and every value carries at most one attached,
   normalized comment.
   Stacked comments merge in source order into a single `mixed` comment.
- Edits are immutable:
   each operation returns a new state and leaves the previous state usable.
- Numbers compare by exact mathematical value,
   so `1`,
   `1.0` and `1e0` are equal,
   while an unedited literal keeps the spelling it was written with.
- Escaped unpaired UTF-16 surrogates survive as code units,
   with a fallible conversion to Rust `String` for values that UTF-8 cannot express.
- Container nesting is bounded:
   512 open containers are accepted and a 513th is rejected before deeper state is built.
- Line comments terminate at CR,
   LF or CRLF.
- A comment belongs to the key or value it precedes,
   or to the value before a separator when it follows that separator on the same line.
   For ownership a line ends at LF or CRLF only:
   a bare CR terminates a comment body but does not start a new line,
   so a comment reached after a bare CR stays with the preceding value.
   `doc/decision/jsonc-comment-line-ownership.md` records that choice.

## Source spans

`parse_jsonc_with_spans` returns the same tree as `parse_jsonc` plus the position of every value and every object key:
byte offset,
line and column of the start and of the end (exclusive).
Spans travel beside the tree,
never inside it,
so the tree structs,
their equality and every caller that builds them by hand are unchanged.

- `JsoncSpans::values` lists the spans of all values in document (pre-)order,
   the root first;
   `JsoncSpans::keys` lists the object member keys in source order.
   A caller that walks the tree depth-first with one counter per list reads each node's span with no lookup.
- Lines and columns count from 1.
   The column counts Unicode scalar values,
   only LF ends a line,
   and a bare CR is one column.
- Spans are recorded in the same single forward pass as the tree:
   position counters only move forward,
   so the cost stays linear in the text and the 512-container bound is unchanged.
   `parse_jsonc` switches the recorder off and pays nothing.
- `jsonc_position_at(source, offset)` gives the same line and column for a bare byte offset,
   such as a parse error's `offset`.

## Reading into your own types

With the crate feature `serde`,
a document is read straight into types that derive `serde::Deserialize`:

```toml
# Cargo.toml
[dependencies]
monochromatic-jsonc-edit = { version = "0.1", features = ["serde"] }
serde = { version = "1", features = ["derive"] }
```

```rust
// src/main.rs
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Settings {
    name: String,
    #[serde(default)]
    hold: bool,
}

let settings: Settings = monochromatic_jsonc_edit::parse_jsonc_as(source)?;
```

- `JsoncReadError::Shape` names the keys that lead to the value that does not fit,
   such as `steps[0].copy.from`.
   `JsoncReadError::Syntax` has the line and column where the text stops being JSONC.
- Numbers fit by their value:
   `1`,
   `1.0` and `1e0` all fit a whole number.
- `JsoncValue` can be a field of such a type and keeps its comments and the spelling of its numbers.
   `jsonc_value_as` reads it later,
   so one wrong entry of a list leaves the others alone.
   It works with the readers of this crate only,
   not with other formats and not inside `untagged` or `flatten` types.
- `JsoncPairs<T>` is an object as a list of its keys and values in written order,
   with both of two equal keys.
- `JsoncTextOr<T>` is a value that is written as a text in the simple case and as an object otherwise.
   Unlike an `untagged` type it keeps the error of the object.
- The feature only reads.
   Write with the editing functions,
   which keep the comments.

## Dependencies

None by default.
`serde` is added by the feature of the same name.
The crate contains no `unsafe` block.
`doc/decision/jsonc-edit-rust-foundation.md` records why the parser,
emitter and exact-number identity are owned here rather than delegated to a published crate,
and `doc/audit/tech-jsonc-edit-rust-parser-foundation-vet-2026-09-24-63342231.md` plus
`doc/audit/tech-jsonc-edit-rust-exact-number-foundation-vet-2026-09-24-e8e0034a.md` hold the selection evidence.

## Status

Version 0.1.3 is being built out in this package.
Since 0.1.0 it has gained the source spans API added in 0.1.2
(`parse_jsonc_with_spans` and `jsonc_position_at`),
and two fixes found by fuzzing:
a comment body carrying a bare CR is emitted in block form instead of as a `//` line it would end early,
and replacing a scalar document root is refused.
The public API and its usage examples land with the ported modules;
this README grows as each surface is added rather than documenting items that do not exist yet.

## License

LGPL-3.0-or-later.
The license texts are in `LICENSES/`.
