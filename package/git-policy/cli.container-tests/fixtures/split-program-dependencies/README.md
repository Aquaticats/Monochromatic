# Split program dependencies reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript implementation for issue 6360.
Open:
the Rust port under `src/split_program_dependencies*` and its planted-defect proof.

## Boundary and revision

The capture ran from source commit `dd1ed45fcae`,
whose parent includes
`d941dd868e8`.
The assigned TypeScript modules under `package/git-policy/cli/bin/` are:

- `the-crate-split-rounds-left-dependency-lines-the-program-keeps-lines-and-files.ts`
- `the-crate-split-rounds-left-dependency-lines-the-program-keeps.ts`
- `the-crate-split-rounds-left-round-thirteen.ts`
- `the-crate-split-rounds-left-round-thirteen-reads-the-programs-manifest.unit.test.ts`

The capture also reaches the shared TypeScript readers for manifest syntax,
source walking,
placement data and the lifted libraries decision at the same revision.

## What the corpus holds

- `trees/base/`:
  the fixture tree of the round thirteen unit test,
  holding the placement data,
  the program manifest,
  the lifted libraries list,
  the target-folder group file,
  one program module and both lifted packages.
  Every file carries the `.fixture` suffix so the materializer strips it in a
  disposable copy and its bytes stay unchanged in Git.
- `cases/<name>/case.json`:
  the case name,
  the TypeScript test name it covers,
  the operation,
  any removals or modes,
  and the normalized expected outcome.
  Round thirteen cases store the captured round thirteen reading and the
  round eleven reading from the same tree,
  because the TypeScript test compares both lines.
  The Rust port compares round thirteen;
  round eleven remains pending under its own group.
- `cases/<name>/files/`:
  the overlay files for that case,
  also with `.fixture` suffixes.
- `pure-cases.json`:
  direct vectors for `writtenCratePathOf`,
  `writtenCratePathOfALibrary`,
  `writesCratePath`,
  `libraryCratesOf`,
  `tookCratesOf` and `linesToLose`,
  including comments in raw code,
  literal non-ASCII before a crate path,
  trailing word-boundary cases and malformed inputs.
- `index.json`:
  the capture revision,
  assigned TypeScript files and case names.
  No living Markdown file is hashed here.

The corpus keeps the inputs and expected outputs of all thirty-seven named
cases of `the-crate-split-rounds-left-round-thirteen-reads-the-programs-manifest.unit.test.ts`,
plus direct cases for the two missing public tree operations,
the standing-library branch,
plural program-file counts,
multiple taken libraries and multiple lost lines,
missing or unreadable manifests,
invalid placement data and missing placement maps.

## Normalizations and limits

- A disposable fixture root in a path or message is recorded as `<root>`.
- An operating-system read failure is recorded with name `Error`,
  code `ENOENT` or `EACCES`,
  the normalized path,
  and message `<os-error>`.
- A JSON parse failure is recorded with name `SyntaxError` and message `<json-parse-error>`.
- The lifted-libraries decision's invalid-JSON detail is recorded as `<json-error>`,
  and an operating-system failure of that decision file as `<os-error>`.
- Object member order is not significant in compared outcomes;
  arrays keep TypeScript order.
- No timings,
  host names,
  machine identifiers,
  process identifiers or absolute checkout paths appear.
- The capture generator is not committed.
- The capture ran twice into separate fresh directories and `diff --recursive`
  reported no difference.

## Reproduction

See `REPRODUCE.md`.
