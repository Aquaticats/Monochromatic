# Rust path token reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript path-token reading;
open:
final binding to the library-use reader and the round-five command.

## Boundary and revision

These fixtures capture the path-token reading group of issue 6360.
The captured source revision is `01d55b912ae30d722a780a88bb96adcc417120cd`.
`index.json` records each captured TypeScript source file with its SHA-256 digest and byte count,
each case file with its digest and size,
the case names and the capture revision.

The boundary covers these sources:

- `package/git-policy/cli/bin/the-crate-split-rounds-left-path-characters.ts`,
  including its path characters,
  `namesFrom` and the private name run.
- `package/git-policy/cli/bin/the-crate-split-rounds-left-entries-in-a-brace-list.ts`,
  including `braceListFrom`,
  nested brace lists,
  globs,
  aliases,
  attributes and comment limits.
- `package/git-policy/cli/bin/the-crate-split-rounds-left-paths-in-a-text.ts`,
  including `PathBeginning`,
  `PATH_BEGINNINGS`,
  `PathInText`,
  `writtenBeginningOf`,
  `pathText`,
  `beginningText`,
  `PathBeginningFound`,
  `nameTouches` and `pathsIn`.

The boundary excludes the library-use reader and the round-five command.
Their callers bind to the public Rust exports of this group later.

## Fixture groups

- `cases/<case>.json`:
  one request and its expected TypeScript answer.
  The request names the operation and its borrowed text input.
  Cases cover the assigned round-five literal and comment marker cases,
  crate,
  self and repeated `super` path beginnings,
  bare and grouped relative paths,
  nested brace lists,
  aliases,
  globs,
  attributes,
  lists held inside line and block comments,
  block comment margins and nesting,
  literal markers,
  unclosed constructs,
  out-of-range positions,
  helper spellings and unicode positions.
- `index.json`:
  the capture revision,
  the captured TypeScript source digests and the case file digests.

## Normalizations

- Object keys are sorted in the recorded JSON.
  Arrays keep the order the TypeScript returned.
- No timings,
  temporary paths,
  host names,
  addresses or machine identifiers appear.
- No field is normalized.
  Every expected answer is the live TypeScript answer on its input.
- Each case set was captured twice into separate output directories.
  `diff -r` reported no difference.
- Living Markdown files are not hashed into `index.json`.

## Limitations and gaps

- The capture helper is not committed (`SCR`,
  `NMJ`).
  The corpus and `index.json` are the durable oracle.
- The three assigned TypeScript modules throw no errors.
  Invalid or incomplete inputs are represented by captured partial or empty answers,
  including unclosed lists and out-of-range brace positions.
- Captured index positions count UTF-16 code units,
  matching JavaScript string indexing.
  The Rust public API keeps that position convention at its boundaries
  and uses the shared byte-based code-region walk internally.
- The TypeScript reading counts paths inside comments and literal text.
  Cases pin that behavior rather than changing it in the port.
- No host change,
  network call,
  container run or benchmark was performed.
