# Concurrent worker reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records TypeScript behavior before the Rust port of the concurrent suite's worker,
foreign commit and editor option wiring.
The owner has not accepted the Rust port or these fixtures.
What was done,
checked and what stays open is stated in this file.

## Boundary

These files are the durable oracle for the exported functions of:
- `package/git-policy/cli/e2e/worker-fixture.ts`,
- `package/git-policy/cli/e2e/foreign-commit-fixture.ts`,
- `package/git-policy/cli/e2e/editor-attempt-fixture.ts`.
`editorOptions` is already ported in `commit_helper_editor_attempt.rs`,
and `editor_options.json` keeps its captured answers beside the worker cases that use it.
The capture covers attempt tokens,
worktree writing,
reading and removal,
real Git index capture,
commit launch arguments and environments,
ledger updates,
auxiliary wrapper commands,
process start rejection and process-group kill behavior.
It defines no Rust names,
crate layout,
task bindings or production rollout.
No live service,
host repository,
network or user state is used.
Every temporary root lives inside the capture run's own scratch folder.

## Captured revision

Captured at the checked-out revision `5f58fa190e2fb2d4ac805d07f60001d7ca83aab9`,
with the TypeScript sources of `package/git-policy/cli/e2e` at that revision.
The capture ran with Node v26.15.1 and Git 2.56.1.
No Git commit was made in any fixture repository,
so no commit identifier or timestamp appears in a fixture.

## Files

- `attempt_tokens.json`:
  `attemptToken` for empty,
  ordinary,
  spaced,
  nested-prefix,
  bracketed,
  newline and non-ASCII labels.
- `editor_options.json`:
  `editorOptions` for trailer off and on,
  with the scripted editor path normalized to `<root>`.
- `worktree_cases.json`:
  `writeWorktree` and `readWorktree` operation sequences,
  the resulting captured paths,
  the normalized ledger snapshot and rejected filesystem operations.
  Cases cover nested directories,
  overwrites,
  removals,
  removal of a missing path,
  empty and binary content,
  reading a directory,
  writing under a file and removing a directory.
- `index_capture_cases.json`:
  `readIndexEntry` on disposable real Git repositories.
  Setup operations are recorded as typed `git`,
  `write` and `remove` rows.
  Cases cover an untracked path,
  a staged file,
  a staged file whose worktree later changed,
  an empty staged file,
  binary bytes,
  a nested path,
  a path with a space and non-ASCII letters,
  a cached staged deletion,
  an absent path in a repository and a directory that is not a repository.
- `launch_cases.json`:
  `startAttempt`,
  `startForeignCommit` and `runWrapper` driven with inert stand-ins,
  plus `kill` before and after settlement.
  Each case records the inputs,
  the attempt or outcome result,
  the normalized ledger snapshot and the process invocation records of the
  wrapper Git stand-in and the real Git stand-in.
  Cases cover explicit commits with and without the editor trailer,
  amend,
  index capture,
  a refused explicit commit,
  a foreign commit with and without `core.lockfilePid`,
  a refused foreign commit,
  a successful and failed auxiliary wrapper command,
  a missing wrapper program,
  a held process killed while open and a kill after settlement.

## Determinism and normalization

Each file was produced twice in separate Node processes with separate temporary roots,
and the two output folders were compared with `diff -r`.
Every file matched byte for byte.

Normalization applied before writing:

- Every occurrence of the case's temporary root in paths,
  environments and error messages is replaced by `<root>`.
- Complete environment maps logged by the stand-ins are sorted by variable name.
  The stand-in receives only the complete environment built by the fixture,
  never the capture process environment.
- `startedAt` and every `outcome.durationMs` in the normalized ledger snapshots
  and returned result copies are replaced by `0`.
  Real elapsed time is not part of the captured contract.
- A held process is killed only after its stand-in wrote its ready file,
  so the kill outcome is the stable signal `SIGKILL` with exit code `-1`.
- The non-repository index case sets `GIT_CEILING_DIRECTORIES` to its temporary root,
  so Git never discovers an enclosing host repository.

Outputs were written as `JSON.stringify(value, null, 2)` plus one newline.
No timestamp,
duration,
process identifier,
runtime version,
user,
host or machine identifier appears in a fixture.

## Reproduction steps

The capture driver was a Node v26.15.1 TypeScript script kept in the run's scratch folder and is not committed.
Its stand-in was a short Node program that logged its arguments,
working directory and explicit environment,
answered `rev-parse HEAD` and configured responses,
or waited after writing a ready file.
To reproduce a family from the repository root:

1. Import the named TypeScript modules from `package/git-policy/cli/e2e` with Node's type stripping.
2. Create a fresh disposable root under the run's scratch tree,
   with separate `home`,
   `markers`,
   `logs`,
   `runtime`,
   `tools` and `repo` folders.
3. For `worktree_cases.json`,
   replay the typed steps through `writeWorktree` and `readWorktree`,
   recording each result or rejection and the ledger snapshot.
4. For `index_capture_cases.json`,
   replay the typed setup rows with plain `git` under the isolated environment,
   then call `readIndexEntry`.
5. For `launch_cases.json`,
   install the stand-ins into disposable `wrapbin` and `standin` folders,
   build the case repository metadata,
   call `startAttempt`,
   `startForeignCommit` or `runWrapper`,
   wait for a ready file before a held kill,
   and read each stand-in's invocation log.
6. Normalize as listed above,
   serialize with a trailing newline,
   run the whole capture twice and compare both folders with `diff -r`.

## Limitations

- The launched commits use inert stand-ins so that exact argument vectors,
  complete environments and working directories are observed without a wrapper service.
  Index capture itself is exercised against real Git in `index_capture_cases.json`.
  The index launch case fixes the stand-in's `ls-files` and `cat-file` answers
  to isolate launch composition from Git's index implementation.
- Rejection rows record the Node error name,
  code,
  errno and message.
  The Rust boundary returns a `String` error,
  so tests compare the rejection condition and the operating-system error number
  for filesystem failures,
  and the message for a refused process start;
  Node wording itself is not an interface contract.
- The held process was started by the capture's Node stand-in.
  The Rust process implementation must produce the same signal name,
  exit code and killed flag using the shared process supervisor,
  without requiring the Node stand-in.
- The fixtures cover the three named modules and their helper dependencies,
  not the whole concurrent suite.
