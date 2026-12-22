# Split library code uses reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript library-use,
crate-name-path and counted-path modules;
open:
the Rust test binding and the planted-defect proof.

## Boundary and revision

The captured source revision is `66113721af6f77512e14ffd87a215a8da8c31e95`.
`index.json` records each captured TypeScript source file with its SHA-256 digest and byte count,
each case file with its digest and size,
the case names and the capture revision.

The primary sources under `package/git-policy/cli/bin/` are:

- `the-crate-split-rounds-left-library-uses.ts`
- `the-crate-split-rounds-left-library-file-uses.ts`
- `the-crate-split-rounds-left-crate-names-in-a-text.ts`

The supporting TypeScript readers those three call are recorded under `sources` in `index.json`.
The matching TypeScript test sources at the same revision are:

- `the-version-bump-library-names-no-program-file.unit.test.ts`
- `the-repair-librarys-test-files-name-no-program-file.unit.test.ts`

## Operations in the corpus

The corpus captures every public export of the three primary modules:

- library use predicates:
  `orderOf`,
  `writtenNameOf`,
  `crateOfPackage`,
  `isTheProgram`,
  `isAbove` and
  `moduleNamedByAPath`.
- crate-name path reading:
  `cratePathsIn`.
- counted path shapes and categories:
  `beginningLabelOf`,
  `noPathsCounted`,
  `noUsesFound`,
  `countedBy`,
  `totalOf`,
  `countedPathsOfACrateFile`,
  `countedPathsOfALiftedFile` and
  `LIBRARY_PATH_BEGINNINGS`.

## Fixture groups

- `cases/<case>.json`:
  one request and its expected TypeScript answer.
  A case derived from a named TypeScript `it` carries the source test path and name in
  `sourceTest`.
- `index.json`:
  the capture revision,
  the captured TypeScript source digests and the case file digests.

Cases cover:
hyphen-to-underscore spelling,
package-name to crate-name conversion,
order positions and missing order entries,
folded crates,
crate root,
`self::` and repeated `super::` resolution,
the longest placed module run and the base fallback,
tree-held module rejection,
brace lists,
nested lists,
globs,
aliases,
attributes,
line and block comments,
literal text,
list end skipping,
duplicate written crate spellings,
unicode prefix text,
all five use categories,
every path beginning,
counted and total readouts,
paths in a comment and literal,
empty text and empty segments,
own-crate against program precedence,
folded crate precedence,
unknown crate names,
lifted-crate item and program-root precedence,
and a crate name spelling that overlaps an own-crate path.

## TypeScript test cases covered

Each named TypeScript case below that reaches the three modules has a captured case with `sourceTest`:

- `the-version-bump-library-names-no-program-file.unit.test.ts`:
  - `reports the library file that names a program module, under the level`:
    `typescript-version-bump-reports-library-file-under-level`.
  - `reports the same library file one level up, by the row keyed with the level`:
    `typescript-version-bump-reports-library-file-one-level-up`.
  - `reports no path of a library file that names no program module, in either shape`:
    `typescript-version-bump-names-no-program-under-level` and
    `typescript-version-bump-names-no-program-one-level-up`.
  - `reports a lifted library file that names a program module by the program crate's name`:
    `typescript-version-bump-lifted-file-names-program`.
  - `reads no library file in a tree that holds none, which the first case refuses`:
    `typescript-version-bump-no-library-file-counts-nothing`.
- `the-repair-librarys-test-files-name-no-program-file.unit.test.ts`:
  - `reports the library test file that names a program module, under the level`:
    `typescript-repair-reports-library-test-file-under-level`.
  - `reports the same library test file one level up, by the row keyed with the level`:
    `typescript-repair-reports-library-test-file-one-level-up`.
  - `reports no path of a library test file that names no program module, in either shape`:
    `typescript-repair-names-no-program-under-level` and
    `typescript-repair-names-no-program-one-level-up`.
  - `reads no library test file in a tree that holds none, which the first case refuses`:
    `typescript-repair-no-library-test-file-counts-nothing`.
  - `reads the library's test file in its own package, and reports the program crate's name it writes`:
    `typescript-repair-lifted-file-names-program`.

The remaining named TypeScript cases in those two files assert placement results and file counts
through pending placement and lifted-source modules.
They do not call the three captured modules directly.
The version-bump `reads every file...` and repair `reads every test file...` cases reach the counted-path
functions only after those pending modules gather inputs,
so their counted-path boundary is covered by the under-level and one-level-up cases above.
The version-bump `places the three differential fixtures...`,
`places the same file...` and repair
`places the toolchain repair's controls...` cases call only the pending placement modules.

## Normalizations

- Object keys are sorted in the recorded JSON.
  Arrays keep the order the TypeScript returned.
- No timings,
  temporary paths,
  host names,
  addresses or machine identifiers appear.
- No field is normalized.
  Every expected answer is the live TypeScript answer on its input.
- Each capture ran twice into separate disposable directories.
  `diff -r` reported no difference.
- Living Markdown files are not hashed into `index.json`.

## Limitations and gaps

- The capture helper is not committed (`SCR`,
  `NMJ`).
  The corpus and `index.json` are the durable oracle.
- The captured functions throw no errors on any recorded input.
  Rejection cases in this boundary are semantic:
  a path that names no placed module is
  `unplaced`,
  a crate absent from the order is read `below`,
  a tree-held module name rejects the fallback,
  a name-touching crate-word occurrence is not a path,
  and a brace with no separator before it is not a list.
- Inputs are inline JSON strings and maps,
  so the corpus needs no source or manifest fixture files to materialize.
- The corpus holds only pure text and predicate answers.
- No network call,
  container run,
  host change or benchmark was performed.
