# Source move visibility reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript visibility,
link,
link-move and refusal modules;
open:
the Rust port and its test binding.

## Boundary and revision

Captured at source commit `2d62fe86f14607f7458401a242d814985ab8f450`.
The boundary covers the seven TypeScript modules named in `index.json`:
`native-source-folder-move-a-user-in-another-folder.ts`,
`native-source-folder-move-widening-the-visibility.ts`,
`native-source-folder-move-the-widenings-of-a-move.ts`,
`native-source-folder-move-the-links-of-a-move.ts`,
`native-source-folder-move-the-link-moves-of-a-move.ts`,
`native-source-folder-move-refusing-a-taken-target.ts` and
`native-source-folder-move-refusing-a-taken-target-the-link-targets.ts`.

The cases call the exported functions on synthetic crate trees and literal texts.
The helper functions those modules call outside this group are captured only through those calls.
No real source folder move is run,
and no checkout or live source tree is changed.

## Fixture groups

- `bases/widening`:
  a small crate with a split folder,
  its narrow declarations and two user folders.
- `bases/links`:
  a small crate with `uses/` symlinks,
  standing folders,
  target folders and a retired parent index.
- `bases/empty`:
  a manifest only,
  used for pure text and explicit-map cases.
- `cases/<case>/case.json`:
  the camelCase request and the normalized expected outcome.
  Success outcomes record `{ ok: true, value }`;
  refusals record `{ ok: false, error: { name, message } }`.
- `cases/<case>/files/`:
  optional overlay files and symlinks applied over the base before the case runs.

## Normalizations

- The disposable fixture root in a refusal sentence is recorded as `<crate>`.
  No other part of a sentence is changed.
- Object keys are sorted in the recorded JSON.
  Arrays keep the order the TypeScript returned,
  except sets the helper converts to sorted arrays.
- Rust and Cargo inputs carry a `.fixture` suffix in the corpus and lose it only in the disposable tree.
- No timings,
  temporary paths,
  host names,
  addresses or machine identifiers appear.
- Each case ran twice into separate disposable directories.
  The two generated trees were byte-identical by `diff -r`.

## Limitations and gaps

- The capture helper is not committed.
  The corpus and `index.json` are the durable oracle.
- Missing or unreadable file-system error text is not captured as an exact sentence,
  because Node and Rust report operating system errors differently.
- Symlinks in the corpus are relative and stay inside the disposable tree.
- No move,
  host change,
  container run or benchmark was performed.
