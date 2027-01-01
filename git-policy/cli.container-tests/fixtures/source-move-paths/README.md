# Source move path reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript rewriting and path-lexing modules;
open:
the Rust port and its test binding.

## Boundary and revision

These fixtures capture the path-rewriting group of issue 6360.
The captured source revision is `2d62fe86f14607f7458401a242d814985ab8f450`.
`index.json` records each captured TypeScript source file with its SHA-256 digest and byte count,
each fixture file with its digest and size,
the case names and the capture revision.

The boundary covers these sources:

- `native-source-folder-move-includes-and-path-attributes.ts`,
  `includeRewritesOf`,
  `bracedUseRewritesOf`,
  `superRewritesOf` and `changedLines`.
- `native-source-folder-move-rewriting-a-files-text.ts`,
  `rewriteText` and `sourceTextsOf`.
- `native-source-folder-move-the-path-attributes-a-file-declares.ts`,
  `declaredPairsOfThePlacedFiles`.
- `native-source-folder-move-the-path-attributes-of-a-file.ts`,
  `pathAttributeRewritesOf`.
- `native-source-folder-move-the-path-rewrites-of-a-move.ts`,
  `rewritePaths`,
  `escapeForRegExp`,
  `modulePathOf`,
  `folderPathOfPlacement` and `carriedFoldersOf`.
- `native-source-folder-move-the-spellings-a-file-writes.ts`,
  `spellingsOfAFolderIn` and `crateChainsOf`.
- `native-source-folder-move-a-file-that-writes-a-folder-twice.ts`,
  `spellingsThatDisagree`,
  `useNamesKept` and `replaceWholePath`.
- `native-source-folder-move-the-files-a-move-rewrites.ts`,
  `levelMoves`,
  `everyEntryUnder`,
  `filesToRewrite`,
  `isATestFile` and `productionTextOf`.
- `native-source-folder-move-the-new-text-of-every-file.ts`,
  `theNewTextOfEveryFile`,
  with the crate-root,
  widening and parent-dropping collaborators supplied by the caller.

The boundary excludes the move command,
the widening,
crate-root and parent-dropping modules,
the path-of-each-move and folders-a-line-names modules
as public port targets.
Their needed behavior is either ported inside the assigned prefix or reported as a missing shared dependency.

## Fixture groups

- `bases/<name>`:
  small synthetic crates for the filesystem readers.
  Sample Rust,
  manifest,
  markup and data files are stored with a `.fixture` suffix so their bytes stay unchanged;
  the test copies them into a disposable folder and strips the suffix.
- `cases/<case>/case.json`:
  the request and the expected outcome.
  Success outcomes hold the function's answer with maps as ordered key-value pair arrays.
  Rejections keep the TypeScript error name and exact sentence.

## Normalizations

- The disposable fixture root in `filesToRewrite` paths and refusal sentences is recorded as `<crate>`.
  No other part of a sentence or path is changed.
- Object keys are sorted in the recorded JSON.
  Arrays keep the order the TypeScript returned,
  including map entries recorded as pair arrays.
- No timings,
  temporary paths,
  host names,
  addresses or machine identifiers appear.
- Each case ran twice into separate disposable directories.
  The two generated trees were byte-identical by `diff -r`.

## Limitations and gaps

- The capture helper is not committed (`SCR`,
  `NMJ`).
  The corpus and `index.json` are the durable oracle.
- The new-text cases use the TypeScript package's real filesystem helpers,
  while the Rust `the_new_text_of_every_file` exposes widening,
  parent dropping and crate-root text as typed collaborator points
  because those modules belong to other port groups.
  The captured cases choose inputs where those collaborator transforms are the identity,
  so they pin the rewritten texts,
  changed-line reports,
  refusal sentences and file ordering of this group.
- No move,
  host change,
  container run or benchmark was performed.
