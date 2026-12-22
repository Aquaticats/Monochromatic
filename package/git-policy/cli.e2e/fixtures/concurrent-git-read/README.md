# Concurrent git read reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records the TypeScript behavior before the Rust port of
`git-read-fixture.ts`,
`landed-commit-fixture.ts`,
`push-notice-fixture.ts`,
`push-rejection-fixture.ts`
and `push-rejection.unit.test.ts`.
The owner has not accepted the Rust port or these fixtures.
What was done,
checked and what stays open is stated in this file.

## Boundary

These files are the durable oracle for the named TypeScript modules of
`package/git-policy/cli/e2e`.
They cover read-only real-Git history,
tree and blob reads,
ancestry,
first-parent chains,
three-way text merges,
landed commit lookup by token,
push failure notice detection,
and the push rejection surfacing decision.
They do not define Rust names,
crate layout,
task bindings,
shared interfaces or production rollout.
No live checkout,
service,
network,
credentials or real user state is used.
Every Git command runs in a disposable fixture under the capture run's own scratch tree
with its own `HOME`,
isolated `XDG_RUNTIME_DIR`,
`GIT_CONFIG_NOSYSTEM=1`,
`LANG=C`,
`LC_ALL=C`
and no session bus address.

## Captured revision

Captured from the checked-out tree at
`81589f916c16595794644238140737a1ffa9cd73`.
The last changes to the captured TypeScript files are
`75e8c15fd5999d391e687bddd43bc32b76a2be4a` for `git-read-fixture.ts`,
`cb72400c00836a76cfc8d3cf4cce97a66eb006c3` for `landed-commit-fixture.ts`,
`7aed53446452e9592b83068b1e09c466ff06881a` for `push-notice-fixture.ts`
and `push-rejection-fixture.ts`,
and `431e55a35ad5e1d4101efba72a9aca66d1c8ad63` for `push-rejection.unit.test.ts`.
The capture ran with Node v26.15.1 and Git 2.56.1.

## Files

- `git-read-cases.json`:
  the deterministic repository recipe and the captured answers of
  `readHistory`,
  `stateOf`,
  `treeBytes`,
  `isAncestor`,
  `changedPaths`,
  `firstParentChain`,
  `mergeOnto`
  and `landedCommit`.
  The recipe builds one main repository with
  a root commit,
  a modifying commit with a leading newline in its message,
  a feature branch commit,
  a main-only commit,
  an empty commit,
  a no-fast-forward merge commit
  and a local bare remote holding all branches.
  Files cover exact text bytes,
  binary bytes with NUL and invalid UTF-8,
  an empty file,
  a nested path,
  executable mode,
  a symlink target blob,
  a unicode path and a path with a space.
  Cases cover both `git log` rejection in a non-repository and
  blob rejection for a directory path and an unknown commit,
  byte equality for tree reads,
  ancestry with and without `--git-dir`,
  changed path order without rename detection,
  first-parent chain endpoints and bounds,
  clean and conflicting merges,
  and fixed-string token lookup.
- `push-rejection-cases.json`:
  the captured answers of `rejectionReachedPerson`
  for all three cases of `push-rejection.unit.test.ts`
  and additional boundary cases:
  partial notes,
  reconcile failure line,
  embedded phrases,
  foreign mode,
  later amend/index/explicit modes,
  equal start time,
  non-wrapper auxiliary
  and multiple later attempts.
  Inputs use the ledger `AttemptRecord` and `AuxiliaryRecord` JSON shapes.
- `push-notice-cases.json`:
  the captured behavior of `showPushNotices`
  on absent notice and Git directories,
  an empty notice directory,
  one notice file,
  a file and a directory entry,
  and a notice path that is a regular file.
  Each case records whether the wrapped command ran,
  its arguments and working directory,
  the ledger auxiliary record
  and any rejection.
  The wrapped command in the capture is an inert stand-in executable
  that logs its arguments and current directory.

## Determinism and normalization

Each capture ran the same uncommitted Node script twice in separate output directories,
and `diff -r` compared both output directories with no differences.
The script is not committed because these fixtures are the durable oracle.

The capture sets no `GIT_AUTHOR_DATE`,
`GIT_COMMITTER_DATE`
or `--date`.
Commit timestamps therefore differ between runs,
so the recipe makes each commit wait until the wall-clock second has advanced before committing.
That keeps the commit-time order of `git log --branches` stable without setting date variables.
The following fields are normalized:

- Every commit object ID is replaced by `commit:<recipe name>`
  using the name of the recipe operation that created it.
  This applies to history,
  ancestry inputs and results,
  chain results,
  landed lookup results,
  changed path inputs
  and rejection messages.
  Blob and tree object IDs are content-only and stay exact.
- Absolute capture paths in error messages and stand-in wrapper working directories
  are replaced by `<root>`,
  `<caseRoot>`,
  `<worktree>`
  and `<gitDir>`.
- In `push-notice-cases.json`,
  the stand-in command finishes in less than one millisecond,
  so the recorded auxiliary outcome has `durationMs` normalized to `0`.
  Exit code,
  standard output,
  standard error,
  label,
  `mustSucceed` and `wrapper` stay exact.

No timestamp,
temporary path,
runtime version,
user,
host or machine identifier appears in a fixture.

## Reproduction steps

At revision `81589f916c16595794644238140737a1ffa9cd73`:

1. Run Node v26.15.1
   with a TypeScript capture script kept outside the repository.
2. Import `treeBytes`,
   `stateOf`,
   `readHistory`,
   `isAncestor`,
   `changedPaths`,
   `firstParentChain`
   and `mergeOnto` from `package/git-policy/cli/e2e/git-read-fixture.ts`,
   `landedCommit` from `landed-commit-fixture.ts`,
   `rejectionReachedPerson` from `push-rejection-fixture.ts`
   and `showPushNotices` from `push-notice-fixture.ts`.
3. Materialize the repository recipe in a disposable directory under the capture scratch tree
   with `git` from `/usr/bin/git`,
   the isolated environment named under Boundary,
   and a wait until the wall-clock second changes before every commit after the first.
4. Run each listed case,
   normalize the named fields above,
   and write each document with two-space JSON indentation and a final newline.
5. Repeat steps 1 to 4 into a second output directory and compare the two with `diff -r`.

## Limitations

- Commit object IDs are not pinned because the capture sets no Git date variables;
  recipe names map them and the tests rebuild the same recipe to compare structure.
- The notice capture uses an inert stand-in for the wrapped executable,
  so it pins the decision to run `status --short`,
  the label and `mustSucceed`,
  not the real wrapper's output or exit status.
- The tests do not capture a live commit service,
  remote push over a network,
  credentials,
  or a host service manager.
- `readHistory` order depends on Git's commit-time ordering,
  which the recipe stabilizes with one-second gaps;
  the fixture does not test equal-timestamp Git ordering.
- Git and Node behavior is pinned by the versions named above.
