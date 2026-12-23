# Split syntax in code reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript helper modules for issue 6360;
open:
the Rust port and its planted-defect proof.

## Source revision and boundary

Captured at repository revision `41063927c02320efe81bf309daab4bad328c72aa`.
The four captured modules under `package/git-policy/cli/bin/` were last changed at
`80b5ee54043eb3e1ffd7d947a9163b9f00ef9d1a`.

The boundary covers these four TypeScript modules:

- `the-crate-split-rounds-left-lines.ts`
- `the-crate-split-rounds-left-comments-of-a-text.ts`
- `the-crate-split-rounds-left-declarations-in-a-text.ts`
- `the-crate-split-rounds-left-code-scans.ts`

The corpus holds one JSON file,
`cases.json`.
Each case names an operation,
its input and the exact TypeScript answer.
Operations are the exported functions of those modules:
`linesOf`,
`entryLines`,
`isNameCharacter`,
`wordsOf`,
`oneLine`,
`lastSegmentOf`,
`nameInTree`,
`firstFew`,
`blockCommentEndOf`,
`nonCodePiecesIn`,
`commentHeldAt`,
`isTheCommentsMargin`,
`declarationOf`,
`declaredItemsIn`,
`declaresAType`,
`writesField`,
`writesParameter`,
`reExportedPathOf`,
`reExportsAName` and `textOutsideItsCommentsAndLiterals`.

For `commentHeldAt` the capture builds the `pieces` argument with `nonCodePiecesIn({ text })`,
because the cases name only the text and the place asked about.
The cases include the direct TypeScript controls of `textOutsideItsCommentsAndLiterals`,
the comment-marker and block-comment controls that reach these scanners,
and branch controls for every exported function,
including UTF-16 code-unit positions and JavaScript trimming.

## Normalizations and stability

None.
Every input is a fixed literal string,
number or name list,
and every answer is a pure value.
No timings,
temporary paths,
host names,
addresses or machine identifiers appear.
The two capture runs wrote separate files and compared byte-identical with `diff -r` and `cmp`.
The pure functions threw on no captured input;
absent declarations and re-exports keep the TypeScript empty object shape.

## Reproduction

The capture helper is not committed.
The committed `cases.json` is the durable oracle.
To recapture at the source revision,
import the four TypeScript modules and call each operation on its recorded input,
wrapping `commentHeldAt` with `nonCodePiecesIn` as above.
The Rust tests read `cases.json` and compare every case under the package's `split_syntax_in_code` test files:

```sh
# package/git-policy/cli.container-tests/fixtures/split-syntax-in-code/README.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- --test split_syntax_in_code_lines_cases --test split_syntax_in_code_comment_cases --test split_syntax_in_code_declaration_cases --test split_syntax_in_code_scan_cases
```
