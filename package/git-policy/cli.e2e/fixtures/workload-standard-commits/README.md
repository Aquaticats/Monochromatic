# Standard commit workload reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records TypeScript behavior before the Rust port of
`package/git-policy/cli/e2e/scenario-baseline-commit-fixture.ts`
and `package/git-policy/cli/e2e/scenario-concurrent-paths-fixture.ts`.
This record cites no owner acceptance of the Rust port or these fixtures.

## Boundary and revision

This corpus is the durable oracle for the repository options and workloads of
these five scenarios:

- `baseline-explicit-commit`
- `baseline-index-commit`
- `baseline-trace-sequential`
- `concurrent-disjoint-paths`
- `concurrent-trace-replay`

The capture ran at checked-out revision
`63a2f3e1edf08e978d3cb8f015de90bc5863381d`.
The last commits that changed the two scenario files were `8fc0d7f35fc` for both files.
The capture ran with Node `v26.15.1`,
Git `2.56.1` and the committed `commit-shape-trace.json`.
It defines no Rust names,
crate layout,
task bindings or production rollout.
No live commit service,
container workload,
host repository,
network or user state was used.
Every temporary root lived under the capture run's own scratch folder with its own `HOME`,
`XDG_CONFIG_HOME`,
`XDG_RUNTIME_DIR`,
`GIT_CONFIG_NOSYSTEM=1`,
`LANG=C` and `LC_ALL=C`,
and the session bus address was unset.

## Files

- `capture_summary.json`:
  the source revision,
  Node and Git versions,
  scenario names,
  owner seeds,
  `MAX_JITTER_MS` value and normalization list.
- `repository_options.json`:
  `repository_options(name, random)` results for all five scenarios at seeds `0`,
  `1` and `4294967295`.
  Each row records the scenario name,
  owner seed,
  `name@gitVersion` label,
  root seed,
  `repository` fork seed,
  `workload` fork seed and complete repository options with exact seed file bytes.
- `workload_runs.json`:
  the happy-path workload state for all five scenarios at seeds `0`,
  `1` and `4294967295`.
  Each row records the returned expectations,
  workload digest,
  normalized ledger,
  final worktree file digests and stand-in wrapper invocations.
- `workload_rejections.json`:
  seven rejection paths captured with the same sterile stand-ins.
  The cases cover a directory read failure,
  a directory write failure,
  a missing wrapper program,
  all index rewrite writes failing,
  a failed real Git seed commit,
  a failed concurrent disjoint rewrite and a failed concurrent trace seed push.
- `trace_plans.json`:
  the seeded trace window,
  planned operations and seed files for `baseline-trace-sequential` and
  `concurrent-trace-replay` at all three owner seeds,
  using the workload `window` fork.

## Reproduction steps

1. Import the scenario catalog and the assigned scenario definitions from
   `package/git-policy/cli/e2e` with Node's type stripping.
2. Build the scenario source with `deriveSeed({ seed, label: `${name}@2.56.1` })`,
   then fork `repository` and `workload` exactly as the scenario runner does.
3. For repository options call `definition.repository(random.fork('repository'))`
   and serialize the complete returned options.
4. For each workload case create a disposable root with `repo`,
   `bin`,
   `emptybin`,
   `state`,
   `home`,
   `markers` and `logs` folders.
   Write the option seed files into `repo`,
   then install one inert executable `git` stand-in.
   The stand-in records each invocation and its complete environment,
   answers `rev-parse HEAD` with a fixed stand-in object name,
   answers `ls-files` and `cat-file` from the current worktree bytes,
   and exits zero for `add`,
   `commit` and `push`.
5. Build a scenario repository record with isolated complete environments,
   a fresh ledger from `createLedger`,
   the workload random source and the committed trace,
   then call the scenario `run` function.
   Rejection cases alter only filesystem layout or an environment switch on the stand-in.
6. Normalize as listed in `capture_summary.json`,
   serialize each file as `JSON.stringify(value, null, 2)` plus one newline,
   run the whole capture twice in separate output folders,
   and compare with `diff -r`.
   The two captures matched byte for byte.
   The capture driver stayed in the run's scratch folder and is not committed.

## Normalization limits

Only the following values are normalized:

- the disposable case root becomes `<root>` in strings,
  environments and error messages;
- `AttemptRecord.startedAt` and every `ProcessOutcome.durationMs` become `0`;
- attempt captured bytes and final worktree files are stored as ledger content state
  digests and byte lengths instead of full byte arrays;
- ledger worktree entries and file entries are sorted by path,
  staged paths are sorted,
  and attempts and auxiliaries are sorted by label;
- wrapper invocations are sorted by normalized JSON text for
  `baseline-index-commit`,
  `concurrent-disjoint-paths` and `concurrent-trace-replay`,
  whose TypeScript capture code starts several writes or path captures through `Promise.all`;
- the rejected `concurrent-disjoint-paths` directory write names one
  `w-<index>.txt` path,
  replaced by `w-<index>.txt` because the first rejected path varies.

No commit object name,
process identifier,
runtime version,
user,
host or machine identifier appears in the corpus.
The stand-in object name `0123456789abcdef0123456789abcdef01234567` is the stand-in's fixed answer,
matching the existing worker fixtures' stand-in answer,
and is not a real commit.

## Covered behavior

`repository_options.json` covers:

- the scenario repository seed paths and order for each scenario;
- the `repository` and `workload` generator forks at all three owner seeds;
- exact seed file bytes through Node `Buffer` JSON shapes.

`workload_runs.json` covers:

- seeded path bytes and content digests for explicit-path modify,
  add and delete commits;
- index-mode capture of two paths beside an unrelated unstaged edit;
- seeded trace window selection,
  seed file writes and sequential trace commits;
- seeded disjoint worker count,
  jittered starts,
  rewrites and explicit-path commits;
- seeded concurrent trace replay with path claims,
  staging commands and completion exits;
- returned expectation names,
  holds flags and details,
  workload digests,
  ledger attempts,
  auxiliaries,
  staged paths and final worktree files.

`workload_rejections.json` covers rejection propagation for:

- `EISDIR` while reading the modified path;
- `EISDIR` while writing the added path;
- `FixtureCommandError` when the wrapper program is missing;
- `EISDIR` from concurrent index path rewrites;
- `FixtureCommandError` from a failed seed commit;
- `EISDIR` from concurrent disjoint rewrites;
- `FixtureCommandError` from a failed trace seed push.

`trace_plans.json` covers the exact seeded windows and operations consumed by both trace workloads.

## Limitations

- Filesystem rejection messages are stored in Node's wording (`EISDIR: ...`).
  Rust's standard filesystem errors use the operating-system wording,
  so the Rust controls match those rows by the directory error number and compare other rejection messages exactly.
- The stand-in does not run Git or the commit service,
  so it creates no real commits,
  work records or service claims.
  It isolates the workload functions' seeded decisions,
  written intent bytes,
  captured paths,
  exits,
  expectations and command arguments from wrapper and service behavior.
- Live service claims and full-image runs come from the existing TypeScript suite reports in
  `package/git-policy/cli.e2e/fixtures/concurrent-commit-suite/current-service`,
  not from this sterile corpus.
- The capture does not exercise linked worktrees,
  hooks,
  SSH signing,
  editors or service interruption scenarios.
