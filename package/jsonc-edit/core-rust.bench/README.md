# jsonc-edit-bench

Times `monochromatic-jsonc-edit` of this checkout against its last release on crates.io.

```sh
# run from anywhere in the repository
mise run //package/jsonc-edit/core-rust.bench:bench
mise run //package/jsonc-edit/core-rust.bench:bench -- some-file.jsonc
```

Each line is one job on one document:
the middle of all rounds and the lowest and highest round,
as the time of this checkout divided by the time of the release.
0.50 means half the time.
A round times the release,
this checkout,
and the release once more.
The second measurement of the release,
divided by the first,
is printed beside it:
it would be 1 on a quiet machine,
and a difference smaller than its spread says nothing.

The documents are made by `src/documents.rs`,
so they are the same everywhere.
Each of them is mostly one thing
(plain texts,
escapes,
numbers,
comments,
nesting),
so a change shows up where it matters.
