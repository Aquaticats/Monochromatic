# Own the Rust JSONC parser and exact-number representation

## Status

Accepted,
2026-09-24.
Foundation adoption was authorized by the user in this session after both vet reports recorded saturated discovery,
equal-depth validation,
frozen-rubric scores,
sensitivity reruns and full rankings.

## Context

`doc/planning/jsonc-edit-rust-port.md` defines the port:
a native Rust crate named `monochromatic-jsonc-edit` that keeps the maintained TypeScript package's identity
(JSONC container roots,
canonical output,
immutable edits,
separately queryable comments on keys and values) while adding exact mathematical number comparison,
retained unedited spelling,
escaped unpaired UTF-16 surrogate support and mandatory memory safety.

Two selection runs under `.agents/skills/choosing-technology/SKILL.md` produced the evidence:

- [`tech-jsonc-edit-rust-parser-foundation-vet-2026-09-24-63342231.md`](../audit/tech-jsonc-edit-rust-parser-foundation-vet-2026-09-24-63342231.md)
   scored the repository-owned translation 23 of 25
   and the `biome_json_parser` 0.5.7 projection composition 10 of 25,
   with the owned candidate rated at least as high on every frozen criterion.
- [`tech-jsonc-edit-rust-exact-number-foundation-vet-2026-09-24-e8e0034a.md`](../audit/tech-jsonc-edit-rust-exact-number-foundation-vet-2026-09-24-e8e0034a.md)
   saturated with one survivor after 13303 registry records were screened
   and every published alternative exited on a source-verified hard gate.

Both survivors were validated at equal depth:
the shared TypeScript conformance corpus,
independent UTF-16 and comment-owner oracles,
an external consumer lifecycle at depth 512,
bounded malformed and over-depth inputs,
and Windows GNU plus macOS ARM64 cross-target checks.

## Decision

The native crate implements its own JSONC foundation:

- Its own byte scanner,
   iterative container-frame parser,
   canonical emitter and comment-attachment model.
- Its own raw-token plus mathematical-identity number representation,
   keeping the source spelling separately from the compared value.
- No third-party parser,
   syntax-tree,
   decimal or bigint dependency;
   the standard library only,
   apart from `serde` behind a feature that is off by default
   (section "The optional `serde` feature").
- No `unsafe` block anywhere in the crate.

These behavior gates are mandatory in the product crate,
not scratch-prototype conveniences:

- Accept 512 nested containers and reject the 513th **before** constructing deeper state.
- Retain escaped unpaired UTF-16 surrogates as code units,
   with a fallible conversion to Rust `String`.
- Keep one normalized comment queryable on every object key and every value,
   including multi-line value comments after emission and reparse.
- Compare numbers by exact mathematical value while retaining unedited spelling.
- Accept only JSONC container roots:
   comments and trailing commas,
   never JSON5-only forms.
- Terminate line comments at CR,
   LF or CRLF.

The maintained TypeScript package stays supported.
Shared language-neutral fixtures and the confirmed defect fixes land in both implementations:
the comma-after-trivia rejection,
multi-line value-comment ownership,
CR-only line comments,
clean-input number spelling loss,
and the clean `JSON.parse` fast-path depth bypass.

## Consequences

- This repository owns the parser,
   emitter,
   normalizer and their tests permanently.
   No upstream fixes,
   fuzzing corpus or external review arrive for free.
- There is no dependency graph to re-audit on version bumps,
   and the license notice burden is this crate's own LGPL-3.0-or-later text.
- Behavior changes are single-place edits,
   and TypeScript parity is enforced through shared fixtures rather than memory.
- Measured parse-to-editor-value cost was 3.5 to 7 times lower than the Biome projection across six workload
   shapes in scratch prototypes;
   product-level numbers must be re-measured before any performance claim is published.
- The Biome composition stays documented as the only other validated path,
   together with the obligations it would impose:
   a diagnostics gate before projection,
   a preparse depth preflight,
   and a source-length guard.

## The optional `serde` feature

Accepted by the owner on 2026-12-17.
Programs here that only read a `.jsonc` file each walked the parsed document by hand,
and `before-enter` had built a tree with positions of its own on top of it.
The owner:
"We shouldn't own a jsonc parser in this package at all.",
and to adding an optional `serde` feature to this crate:
"do it."

- `serde` is a trait library and no parser,
  so the scanner,
  the parser and the numbers stay owned here.
- It is off by default,
  so a build without it has the standard library only.
- It reads and does not write,
  because writing through types would lose the comments this crate exists to keep.
- The other way was the published `jsonc-parser` with its own `serde` feature.
  It would have been a second JSONC parser in this repository,
  with other rules on what is valid:
  in a trial on 2026-12-17,
  version 0.34.2 took `{ "a": 1 "b": 2 }` without its comma and keys without quotes unless told otherwise.

## Texts and numbers keep only their spelling

Since version 0.2.0 a key,
a text and a number hold the spelling from the document and nothing else
(`JsoncText` and `JsoncNumber` in `src/spelling.rs`).
Before that every one of them also held its decoded UTF-16 code units or its exact value,
worked out while parsing.

- Both follow from the spelling,
  so nothing is lost,
  and the two can no longer disagree in a value built by hand.
- Of the programs here that read texts,
  nearly all turned the code units into a Rust text at once,
  and only two ever asked for the exact value of a number.
- Two values still compare equal exactly when their spelling and their comments are the same.

Measured on 2026-12-17 on a busy machine,
in 41 alternating rounds against version 0.1.3,
as the middle of the ratios of the parse times
(the release against itself gave 0.96 to 1.01):

- plain texts 0.32,
  long texts 0.19,
  texts with escapes 0.36,
  other alphabets 0.40;
- numbers 0.49,
  nested containers 0.62,
  entries with comments 0.80;
- one comment of 2,000 lines 0.03,
  because joining the lines had copied all earlier ones for every new line.

`package/jsonc-edit/core-rust.bench` times the crate against `serde_json`.

## Faster without a change for the programs that use it

What made parsing and writing faster after version 0.2.0:

- A string is looked at eight bytes at a time until something special comes.
- Nothing is joined where there is no comment,
  which is the case for most keys and values.
- A comment is written straight into the document,
  without a text of its own in between.
- A key is compared by its length first,
  and the last entry with a key is looked for from the end.
- A finished value goes straight into its container,
  without a stop in the main loop.

Measured on 2026-12-17 on a busy machine,
in 61 alternating rounds against version 0.2.0,
as the middle of the ratios
(the release against itself gave 0.99 to 1.00):

- parsing long texts 0.46,
  plain texts 0.66,
  numbers 0.69,
  other alphabets 0.71,
  nested containers 0.72,
  texts with escapes 0.75,
  one long comment 0.81,
  entries with comments 0.83;
- writing entries with comments 0.29,
  one long comment 0.73,
  nested containers 0.74;
- finding one of the middle keys of 2,000 entries 0.22 in one build and 0.35 in the next,
  which did not touch that code.

On 342,000 generated documents,
of which 120,884 were valid,
both versions gave the same values,
written documents,
places,
error offsets and messages.
A copy whose string scan let control characters pass was told apart on 10,368 of them.

Two ideas were slower and were taken out again:

- Looking at strings 32 bytes at a time and then searching the piece byte by byte
  cost more than it saved for short texts and for texts with escapes.
- Counting lines and columns in separate passes over each piece
  cost more than one pass,
  because the pieces between two places are short.

Two more were measured in a copy against the code with everything else in it,
and left out:

- Keeping short texts and numbers inside the value (`compact_str`) left the parse time as it was
  and took 0.88 to 0.97 of the time for parsing and freeing together,
  which is too little for the first dependency of this crate.
- Keeping a comment behind a pointer makes an entry 64 bytes large instead of 112.
  Parsing took 0.85 to 0.93 of the time for the generated documents
  and 0.95 to 1.03 for the configuration files of this repository,
  which is no difference there,
  and it would change the public type of both comment fields.

## Rejected alternatives

- `biome_json_parser` 0.5.7 with a projection adapter:
   87 selected registry packages,
   an unsafe `biome_rowan` pointer surface with release-disabled lexer assertions,
   a measured stack overflow while dropping an 8192-deep tree,
   a published helper that panics on an unterminated string
   ([`biome-json-syntax-unterminated-string-range.md`](../troubleshooting/biome-json-syntax-unterminated-string-range.md)),
   and a published crate line that predates upstream's own lexer fix.
- Published JSONC parsers and editors,
   each excluded as-is on a cited hard gate:
   `jsonc-parser` 0.33.2 and `jwc` (unpaired surrogate rejection),
   `nojson` (depth 128 plus surrogate rejection),
   `jsontape` (lone-surrogate grammar),
   `momoa` 3.2.6 (unchecked `char::from_u32_unchecked` on surrogates),
   `edikt-jsonc` and `json5format` (regex-defined production lexing),
   `json-five` 0.3.1 (block-comment span corruption
   in [`json-five-unterminated-block-comment.md`](../troubleshooting/json-five-unterminated-block-comment.md)),
   `fjson` (depth 128 and non-JSON whitespace),
   `serde_jsonc`,
   `serde_jsonc2` and `serde_json_lenient` (comments consumed as whitespace,
   trailing-comma rejection,
   and a CR-only line-comment swallow in
   [`serde-json-lenient-cr-line-comment.md`](../troubleshooting/serde-json-lenient-cr-line-comment.md)),
   plus `babbel_json`,
   `jqf-codec-json`,
   `subc-jsonc`,
   `fig`,
   `fracturedjson`,
   `dprint-plugin-jsonc`,
   `prim-fmt`,
   `jcfmt`,
   `zetch`,
   `patchloom`,
   `qubit-json`,
   `jsonrepair-rs` and `zoko-parser` on category,
   comment-model,
   regex or grammar gates.
- Published exact-number representations:
   `json-number` 0.4.10 (documented unsized-layout gap in
   [`json-number-unsized-layout.md`](../troubleshooting/json-number-unsized-layout.md)),
   `serde_json` `arbitrary_precision`,
   `jstrict` and `reliakit-json` (lexical equality),
   `bigdecimal`,
   `scientific`,
   `b10`,
   `ordecimal`,
   `decimal-bytes`,
   `fpdec`,
   `rust_decimal`,
   `hypercast`,
   `postgres-jsonb-canonical` and `puremp` (bounded exponent or scale),
   `dashu-ratio`,
   `bigfixed` and `fraction` (magnitude materialization on admitted input),
   `bignumber` and `number-general` (binary floating-point projection),
   and `qubit-json` (integer and float range rejection).
- Git-only leads without a published artifact:
   `richplastow/jsonc-lexer`,
   `hayas1/json-with-comments`
   (source-proven unchecked surrogate conversion in
   [`json-with-comments-surrogate-escape.md`](../troubleshooting/json-with-comments-surrogate-escape.md))
   and `jessevanassen/json5_parser`.
   Adopting any of them would mean vendoring or forking,
   which costs more than owning the parser and adds an unaudited surface.
