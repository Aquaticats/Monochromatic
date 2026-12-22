# Concurrent leftovers reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records TypeScript behavior before the Rust port of the leftover classifier,
scratch-tree ageing,
client connection observation and barrier marker wrappers.
The owner has not accepted the Rust port or these fixtures.
What was done,
what was checked and what stays open is stated here.

## Boundary and revision

The corpus was captured from the TypeScript files at revision
`05ebeceef77c305fc473a743cab99ed153af6618`,
the last change to the captured TypeScript files.
The capture worktree was at `85db6933b9cea4b57b989086b173863b1d87cc92`.
The captured files are:

- `package/git-policy/cli/e2e/leftover-fixture.ts`
- `package/git-policy/cli/e2e/leftover.unit.test.ts`
- `package/git-policy/cli/e2e/client-connection-fixture.ts`
- `package/git-policy/cli/e2e/barrier-fixture.ts`
- `package/git-policy/cli/e2e/process-fixture.ts`

No live concurrency suite,
container workload,
wrapper invocation or Git repository was part of the capture.
Only disposable directories under the capture run's scratch tree were written.
The client connection capture uses a Unix domain socket inside that scratch tree
and never opens a network connection.

## Fixture files

- `leftover_cases.json`:
  `classifyLeftovers` inputs and sorted outputs,
  a real nested common-directory listing and its classified roots,
  the `.git/` identity forms used by the observation code,
  `SCRATCH_TREE_ABANDONED_AFTER_MS`,
  and the scratch ageing and collection observations.
- `client_connection_cases.json`:
  `CONNECTION_TIMEOUT_MS`,
  `holdsSocket` observations for a live socket holder,
  a live process without extra sockets,
  an exited process and a missing process number,
  and `waitForConnection` outcomes `connected`,
  `settled` and `timeout`.
- `barrier_cases.json`:
  `BARRIER_TIMEOUT_MS`,
  `holdAt` and `releaseAt` file names and contents,
  `reached` outcomes `marker`,
  `settled` and `timeout`,
  `settleWithin` true and false outcomes,
  and missing marker directory rejections of `holdAt` and `releaseAt`.

Each JSON file records the source revision,
the captured files and its normalization limits.

### Planted Rust source samples

The Rust declaration-scan control keeps its planted source bytes in three
`.rs.fixture` files beside the JSON corpus:

- `planted_wrong_abandonment_age.rs.fixture`:
  one declaration with a different age.
- `planted_unreadable_abandonment_age.rs.fixture`:
  one declaration with a non-numeric factor.
- `planted_duplicate_abandonment_age.rs.fixture`:
  two declarations in one source tree.

The Rust test copies each sample into a disposable folder and checks that the scan
rejects or disagrees with it.

## Reproduction steps

At the recorded source revision,
run Node v26.15.1 with an uncommitted scratch script outside the repository.
Import
`classifyLeftovers`,
`ageAbandonedScratchTrees`,
`waitForScratchTreesCollected`,
`SCRATCH_TREE_ABANDONED_AFTER_MS`,
`holdsSocket`,
`waitForConnection`,
`CONNECTION_TIMEOUT_MS`,
`holdAt`,
`releaseAt`,
`reached`,
`settleWithin`
and `BARRIER_TIMEOUT_MS`
from the captured TypeScript files.
Build the fixed inputs recorded in these files.
Set `Date.now` to the recorded fixed value while ageing scratch trees,
advance `Date.now` for collection deadlines,
advance `performance.now` for the barrier timeout,
and use disposable directories for the trees,
marker files and Unix socket.
Serialize every output document with two-space JSON indentation and a final newline.
Run the capture twice into separate output directories and compare each file with
`cmp`.
The two captures matched byte for byte for every file,
including the rejection paths.
The capture script was not committed because these fixtures are the durable oracle.

## Encoding and normalization

- `leftover_cases.json` normalizes no output field.
  Clock readings are injected,
  and temporary work paths and process numbers are omitted.
  Scratch tree mtime offsets and unrelated file mtimes are exact integer milliseconds.
  The nested listing keeps its readdir order as an input;
  classification output is sorted by the TypeScript comparator.
- `client_connection_cases.json` normalizes no output field.
  Live child process numbers are replaced by `pidKind` labels,
  and the disposable socket path is omitted.
  The timeout case advances `Date.now` so the wait reaches its deadline in one poll.
- `barrier_cases.json` sorts the `holdAndRelease.files` directory listing by name.
  File contents are exact.
  The timeout case advances `performance.now` so the wait reaches its deadline.
  The `settleWithin` window is 25 milliseconds in both cases.

No timing,
duration,
temporary path,
runtime version,
user,
host or machine identifier appears in the files apart from the fixed clock values.
The `source.revision` value is the TypeScript revision,
not the commit that adds this corpus.

## Covered TypeScript tests

The TypeScript test names covered by `leftover_cases.json` are:

- `keeps persistent roots and ignores objects`
- `reports a commit client scratch directory once, in the common directory, in the repository scratch directory and in a linked worktree directory`
- `does not report after-commit work records or a staging file as Git leftovers, and still reports a lock in the same folder`
- `reports a shadow repository under the data folder of either spelling and keeps the folder itself`
- `ages every commit scratch tree in both scratch folders past the abandonment age and leaves other entries alone`
- `matches the abandonment age the crate declares`
- `reports locks, lock directories, transactions, staging directories, legacy directories, shadow repositories, and transient capture-store entries once each`

The fixture also covers the rejection path where a scratch root is not a directory,
and the collection wait both with remaining trees and after their removal.
`leftover.unit.test.ts` has no direct tests for `client-connection-fixture.ts` or
`barrier-fixture.ts`;
their cases come from the exported functions and their source.

## Limitations

- The corpus does not start a commit service,
  run Git,
  or verify the production sweep end to end.
  It records the fixture's ageing and collection helpers;
  the Rust test scans the production source for the abandonment age declaration.
- `classifyLeftovers` sorting follows `localeCompare` on the capture host.
  The captured path names use lowercase ASCII letters,
  digits,
  hyphens,
  slashes and dots,
  where the shared UTF-16 order used by the Rust port agrees with the captured order.
  Path names that differ only by letter case or locale-specific collation were not
  captured.
- `holdsSocket` reads `/proc/<pid>/fd` on Linux.
  The standard descriptors are excluded,
  and a small child process without additional sockets is used as the negative case.
  Descriptors closed between listing and reading are not pinned deterministically.
- The barrier marker waits take the marker waiter and settled checks from the
  process fixture.
  The capture pins only the barrier wrappers,
  their constants,
  the hold and release files,
  and their arguments' outcomes.
- The TypeScript capture binds its disposable Unix socket at a filesystem path.
  The Rust real-process control binds a Linux abstract-namespace socket with the
  same `socket:` descriptor link,
  because the workspace path exceeds the filesystem socket path limit.
  The observation reads `/proc/<pid>/fd` in both cases.
