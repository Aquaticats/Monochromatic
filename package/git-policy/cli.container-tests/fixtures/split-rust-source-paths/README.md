# Split rust source paths reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript source path and placement fact modules;
open:
the Rust port and its test binding.

## Boundary and revision

These fixtures capture the split's source path helpers, standing modules,
sidecar subjects, placement facts and target folder standing map for issue 6360.
The captured source revision is `73ee5ac9fa27a4058bafe76b5b2167246d7e7e07`.
`index.json` records each captured TypeScript source file with its SHA-256 digest
and byte count,
each fixture file with its digest and size,
the case names and the capture revision.

The boundary covers these sources:

- `package/git-policy/cli/bin/the-crate-split-rounds-left-source-paths.ts`.
- `package/git-policy/cli/bin/the-crate-split-rounds-left-subjects-of-sidecars.ts`.
- `package/git-policy/cli/bin/the-crate-split-rounds-left-modules-standing-in-each-folder.ts`.
- `package/git-policy/cli/bin/the-crate-split-rounds-left-what-a-placing-is-handed.ts`.
- `package/git-policy/cli/bin/the-crate-split-rounds-left-where-each-target-folder-stands.ts`.
- The supporting TypeScript readers those five call,
  recorded under `sources` in `index.json`.

## Fixture groups

- `bases/empty`:
  a root with no group file and no program manifest.
- `bases/movers`:
  planning data,
  one decided row file and the lifts file for the placement facts reader.
- `cases/<case>/case.json`:
  the request and the normalized expected outcome.
  Success outcomes keep the value the TypeScript returned.
  Rejection outcomes keep the error name and normalized sentence.
- `cases/<case>/files/`:
  overlay files written over the chosen base before the case runs.
  Sample manifests keep the `.fixture` suffix in the corpus and are copied
  without it into the disposable folder.

## Normalizations

- The disposable fixture root in a message is recorded as `<root>`.
- Operating system error text is recorded as `<os-error>`.
  Node writes `ENOENT: no such file or directory, open` there and Rust writes
  `No such file or directory (os error 2)`.
- A JSON parse detail is recorded as `<json-error>`.
- Object keys are sorted in the recorded JSON.
  Arrays keep the order the TypeScript returned.
- No timings,
  temporary paths,
  host names,
  addresses or machine identifiers appear.
- Each case ran twice into separate disposable roots.
  The two generated trees were byte-identical by `diff -r`.

## Limitations and gaps

- The capture helper is not committed (`SCR`, `NMJ`).
  The corpus and `index.json` are the durable oracle.
- The existing Rust planning-data reader reports a missing data file or invalid
  JSON as `PlacementDataError`,
  while the TypeScript reader throws `Error` or `SyntaxError`.
  The port wraps those two outcomes to keep the captured error names.
- The existing Rust lifts reader wraps invalid JSON in `SourceLayoutError`,
  while the TypeScript reader throws `SyntaxError`.
  No case captures invalid JSON in the lifts file.
- `PlacementDataWithTheFacts` is a type only in the captured boundary.
  Its construction from a repository root is outside this group.
- No move,
  host change,
  container run or benchmark was performed.
