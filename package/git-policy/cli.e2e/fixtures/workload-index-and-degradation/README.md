# Workload index writer and replay degradation reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records TypeScript behavior before the Rust port of
`package/git-policy/cli/e2e/scenario-index-writer-fixture.ts` and
`package/git-policy/cli/e2e/scenario-replay-degradation-fixture.ts`.
The owner has not accepted the Rust port or these fixtures.

## Boundary

`workload-index-and-degradation.json` is the durable oracle for:
- the `repository` functions of `interleaved-index-writers`,
  `replay-unavailable-fails-fast` and `replay-unavailable-disjoint-burst`,
- the seeded workload decisions of those scenarios,
- their worktree writes and ledger records,
- their wrapper and real-Git invocations,
- their expectation records and workload digests on accepted paths,
- the TypeScript error name and message on rejected paths.

The document defines no Rust names,
crate layout,
task bindings or production rollout.
No live commit service,
host repository,
network or user state was used.
Every temporary root lived under the capture run's own scratch folder.

## Captured revision

Captured at commit `63a2f3e1edf08e978d3cb8f015de90bc5863381d`
with the TypeScript sources of `package/git-policy/cli/e2e` at that revision.
The capture ran with Node v26.15.1.
The capture driver stayed in the run's scratch folder and is not committed.

## Files

- `workload-index-and-degradation.json`:
  one document with `schemaVersion` 1,
  `source` naming the revision and captured TypeScript files,
  `normalization` listing the normalized fields,
  `repositoryOptions` and `workloads`.
  `repositoryOptions` holds the exact options of all three scenarios
  for seeds `0`,
  `1` and `4294967295`,
  derived with the suite's route `deriveSeed(seed, `${name}@2.56.1`)`
  and then `random.fork('repository')`.
  Each row records the scenario seed,
  the repository fork seed and the complete options with seed file bytes.
- `workloads`:
  twenty cases with action inputs,
  normalized ledger snapshots,
  sorted wrapper and real-Git invocations,
  inspected worktree files,
  expectations,
  workload digests and rejection records.
  Accepted cases cover the seeded schedules of all three scenarios at the fixed seeds.
  Rejection and failure cases cover:
  a staged entry lost from the index,
  a failed commit with standard output,
  failed `git add` runs,
  failed stage inspection,
  an editor barrier that never reports the marker,
  a branch that does not move after the held commit is released,
  a failed winner commit,
  a failed `HEAD` read after release,
  alternating fast failures in the burst,
  all burst commits landing,
  failures carrying a different event contract,
  and a refused real-Git start in the burst.

## Determinism and normalization

The file was produced twice in two separate Node processes with separate scratch roots,
and the two output folders matched byte for byte.

Normalization applied before writing:

- Every occurrence of the case's disposable root in paths,
  environments,
  invocations and error messages is replaced by `<root>`.
- Content states keep the SHA-256 digest computed by the TypeScript ledger's `contentOf`.
- Worktree entries in ledger snapshots are sorted by path,
  because concurrent worktree writes may record in any order.
- Ledger attempts are sorted by label and invocations sorted by canonical JSON,
  because process start and settlement order vary with the operating system scheduler.
- `startedAt` and every `outcome.durationMs` are set to `0`.
- Complete invocation environments are sorted by variable name.
- A rejected workload records no invocations,
  because `Promise.all` stops before sibling processes report;
  its ledger keeps the attempts already recorded before the rejection.
- Wrapper `git` is an inert stand-in that records its exact arguments,
  working directory and complete environment.
  It answers `add` and `commit` from a mode file,
  writes the editor barrier marker and waits for release where the case needs it,
  and writes the chosen JSONL finding text.
  Real Git is an inert stand-in that records its invocations,
  answers `rev-parse HEAD` from the mode and release state,
  answers `ls-files --stage` with a fixed blob id,
  and answers `hash-object` with a fixed blob id.
- No timestamp,
  duration,
  process identifier,
  runtime version,
  user,
  host or machine identifier appears in a fixture.

## Reproduction steps

1. Import the two scenario modules,
   `ledger-fixture.ts`,
   `seeded-random-fixture.ts`,
   `scenario-helper-fixture.ts` and `seeded-schedule-fixture.ts`
   from `package/git-policy/cli/e2e` with Node's type stripping.
2. Build the repository option rows with fresh
   `createSeededRandom(deriveSeed({ seed, label: `${name}@2.56.1` }))` instances,
   fork `repository` and call the scenario's `repository`.
3. For each workload case,
   create a fresh disposable root with
   `home`,
   `markers`,
   `logs`,
   `runtime`,
   `wrapbin`,
   `standin`,
   `repo` and `tools` folders,
   write the two stand-in executables,
   and write the case's mode file.
4. Build the repository record,
   the ledger from `createLedger()` and the scenario context with
   `random: base.fork('workload')`,
   then call the scenario's `run`.
5. Capture the returned expectations or rejection,
   the ledger snapshot,
   the inspected worktree files and the stand-in invocation log.
6. Normalize as listed above and serialize as `JSON.stringify(document, null, 2)` plus one newline.
   Run the whole capture twice in separate output folders and compare with `diff -r`.

## Limitations

- The stand-ins do not run Git or the wrapper service and create no real commits.
  They isolate seeded decisions,
  writes,
  captures,
  ledger state,
  invocations and failure handling from wrapper and service behavior.
- The live TypeScript reports in
  `package/git-policy/cli.e2e/fixtures/concurrent-commit-suite/current-service`
  remain the live comparison for `interleaved-index-writers`,
  including its workload digest and exits.
  Those reports skip both `replay-unavailable-*` scenarios on Git 2.56.1.
- Rejection records keep the Node error name and message for the capture.
  The Rust worker boundary returns a string error,
  so tests compare the message text with `<root>` normalized
  and the operating-system refusal text where a real start is refused.
