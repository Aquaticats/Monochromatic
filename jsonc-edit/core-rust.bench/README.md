# jsonc-edit-bench

Times `monochromatic-jsonc-edit` against `serde_json`.

```sh
# run from anywhere in the repository
pants --no-pantsd export-codegen //package/jsonc-edit/core-rust.bench:bench
```

Each line is one job on one document:
the middle of all rounds and the lowest and highest round,
as the time of this crate divided by the time of `serde_json` on the same data.
2.00 means twice the time.
`serde_json` is timed before and after this crate in every round.
Its second time divided by its first is printed as the control:
it would be 1 on a quiet machine,
and a difference smaller than its spread says nothing.

This crate does more than `serde_json`:
it keeps comments,
the spelling of every text and number,
and halves of surrogate pairs.
So the ratio is there to compare one version of this crate with the next on any machine,
and not to reach 1.

The documents are made by `src/documents.rs`,
so they are the same everywhere.
Each of them is mostly one kind of thing
(plain texts,
escapes,
numbers,
comments,
nesting),
so a change shows up where it matters.
`serde_json` gets the same data without the comments.
