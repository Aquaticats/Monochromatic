# Source move apply reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript source move apply family;
open:
the Rust port,
its test binding and the missing shared helper integration points.

## Boundary and revision

These fixtures capture the applying,
committing,
undoing,
formatting and dirty-tree refusal behaviour of issue 6360.
The captured source revision is `2d62fe86f14607f7458401a242d814985ab8f450`.
`index.json` records the captured TypeScript source files with their SHA-256 digests and byte counts,
each fixture case file with its digest and size,
the case names and the capture revision.

The boundary covers these sources:

- `native-source-folder-move-applying-a-move.ts` and its `-the-folders-a-write-needs` sibling.
- `native-source-folder-move-committing-a-move.ts` and its `-the-git-command` sibling.
- `native-source-folder-move-undoing-a-stopped-move.ts` and its `-the-undo-log` sibling.
- `native-source-folder-move-formatting-the-rust-files-a-move-wrote.ts`.
- `native-source-folder-move-refusing-an-uncommitted-tree.ts`.
- The shared records and sentinels of `native-source-folder-move-types.ts`.

The boundary calls two helpers outside the named family during move application:
`linkTargetAfterTheMove` and `spellingsThatDisagree`.
The Rust port exposes typed integration points for them and does not duplicate them in production code.
The capture uses the live TypeScript helpers for those two calls.
The replay tests use typed stand-ins:
a reference link target rule matching the captured helper behavior,
and the captured disagreement messages recorded in the disagreement case input.

## Fixture groups

Each `cases/<case>/case.json` records one operation,
its input and the expected outcome.

- File and folder lookups:
  `foldersToMake`,
  `isThere` and `textOrNothing`.
- Plan application:
  exact disposable directory contents before application,
  after application and after undo,
  including files,
  links and folders.
- Disagreement refusal:
  the live TypeScript `spellingsThatDisagree` refusal sentence.
- Partial failures:
  one failure whose rollback is blocked by the recorded failed rename,
  and one failure after completed writes whose rollback restores the tree.
- Undo log:
  every recorded step kind,
  empty-folder handling,
  restored links of both kinds and a Git index failure.
- Path listing and ordering:
  `everyWrittenPath`,
  `emptiedFolders` and `repositoryPath`.
- Git boundary:
  the Git command wrapper,
  dirty-tree refusal,
  uncommitted-path refusal,
  unstaging,
  staging and committing with recorded command argument arrays and working directories.
- Process text:
  exit code and output tail extraction for failed processes.
- Check command:
  a successful command,
  a failing command and a failing command whose tail keeps the last twenty lines of both streams.
- Formatter:
  Rust file selection,
  excluded removed files,
  the bounded formatter call,
  rollback after success and after failure,
  and a missing formatter program.

## Normalizations

- The disposable case root is recorded as `<root>` in messages,
  paths and recorded working directories and arguments.
- Operating system file errors are recorded as `<os error>`;
  their wording is not compared because Node and Rust report them differently.
- A missing Git index answer is recorded as `{"kind": "no-answer"}` and an answered
  index failure as `{"kind": "answer", "text": "..."}` instead of the TypeScript symbol.
- Recorded JSON object keys are sorted.
  Arrays keep the operation order.
- Git and rustfmt calls are recorded by scripted stand-ins.
  No real Git command mutates a repository,
  no real `git commit` runs and no real formatter runs.
- Each case ran twice into separate disposable roots.
  The two output trees were byte-identical by `diff -r`.

## Reproduce

The capture generator is not committed (`SCR`,
`NMJ`).
The committed corpus and `index.json` are the durable oracle.
To replay the corpus from the recorded revision:

```sh
# package/git-policy/cli.container-tests/fixtures/source-move-apply/README.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- --test source_move_apply_captured_cases --test source_move_apply_fixture_index
```

The original capture ran Node `v26.15.1` with a scratch generator that imported the
listed TypeScript modules and synthetic folders under the agent scratch folder.
The generator is not committed;
`cases/*/case.json` and `index.json` are the durable oracle.

## Limitations and missing dependencies

- `linkTargetAfterTheMove` and `spellingsThatDisagree` are typed integration points in
  the Rust port because their source files belong to another port family.
- The scripted Git,
  formatter and check-command stand-ins replace real programs in every capture and Rust test.
  Production implementations that start real programs are checked
  for compilation only;
  no real `git commit`,
  `git`,
  `rustfmt` or `/bin/sh` check ran in the Rust replay.
- The Rust integration traits are the typed integration points for
  `linkTargetAfterTheMove` and `spellingsThatDisagree`,
  whose source belongs to other port families.
  No production implementation of either trait is supplied here.
- Operating system error wording is normalized,
  as stated above.
- The failed-rename partial failure keeps the live TypeScript outcome where rollback is
  aborted by the recorded rename of a missing source path.
- No real repository,
  live source tree,
  container,
  host service or commit was touched.
