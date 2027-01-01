# Client death workload reference fixtures

## Status

Unapproved reference capture for issue 6360.
It records TypeScript behavior before the Rust port of the client death and lock-gc scenario workloads.
The owner has not accepted the Rust port or these fixtures.

## Boundary and revision

The corpus was captured from the TypeScript files at commit `63a2f3e1edf08e978d3cb8f015de90bc5863381d`.
The captured sources are:

- `package/git-policy/cli/e2e/scenario-sigkill-fixture.ts`
- `package/git-policy/cli/e2e/scenario-sigkill-fixture-the-kill-points.ts`
- `package/git-policy/cli/e2e/scenario-sigkill-fixture-the-kill-scenarios.ts`
- `package/git-policy/cli/e2e/scenario-lock-gc-fixture.ts`
- the imported seeded random,
  scenario helper,
  content,
  and landed commit modules named in the document source list.

No live commit service,
wrapper process,
host worktree,
network or user state was part of the capture.
Only disposable directories under the capture run's scratch folder were written.

## Fixture file

`workload-client-death.json` records:

- the scenario metadata rows in TypeScript report order,
- the kill-point outcome table,
- the largest worker start offset,
- repository options for every assigned scenario from run seeds `0`,
  `1` and `4294967295`,
  derived with the suite label `<scenario>@2.56.1` and the repository generator fork,
- `victimOutcome` expectation records for absent,
  single and multiple landed commit lines,
- the rejection message of `victimOutcome` when its real Git read exits nonzero,
- scenario names outside this module that the Rust entry must reject.

Seed file bytes use the Node `Buffer` JSON shape.
Each case records the scenario seed and repository seed beside its expected options.

## Determinism and normalization

The capture ran twice in separate Node processes and separate output folders.
The two `workload-client-death.json` files matched byte for byte.

Normalization applied before writing:

- The fake real Git path in the rejected `victimOutcome` message is replaced by `<realGit>`.
- Victim outcome cases use a fixed token and symbolic commit lines,
  so no path,
  timestamp,
  process number,
  host or user appears in these records.
- Repository options are copied unchanged,
  including ordered hook events,
  optional fields and exact seed bytes.

## Reproduction steps

1. Run Node v26.15.1 with an uncommitted script outside the repository.
2. Import `SIGKILL_SCENARIOS` and `LOCK_GC_SCENARIOS` from the TypeScript modules at the captured revision.
3. For each run seed and scenario,
   create `createSeededRandom(deriveSeed({ seed, label: `${name}@2.56.1` }))`,
   fork `repository`,
   call `definition.repository` with the forked source,
   and record the returned options and seeds.
4. For each victim outcome and landed commit count,
   write a disposable fake real Git executable that prints the configured lines and run `victimOutcome`.
5. Capture the failing real Git exit message and replace the fake executable path with `<realGit>`.
6. Serialize with two-space JSON indentation and a final newline.
7. Run the capture twice into separate directories and compare both files with `cmp`.

The capture generator stays outside the repository because these fixtures are the durable oracle.

## Live report comparison

`package/git-policy/cli.e2e/fixtures/concurrent-commit-suite/current-service/seed-0.json`,
`seed-1.json` and `seed-4294967295.json` are the existing TypeScript suite reports for live comparisons.
They record the scenario names,
pass statuses,
attempt exit labels and workload digests of the captured revision.
The Rust controls compare the assigned scenario names,
attempt labels and accepted outcomes against these reports.

## Covered TypeScript tests and limitations

The four captured TypeScript files have no dedicated unit test files.
The catalog fixture and the current-service reports cover their scenario names,
metadata and observed outcomes.
The workload cases pin metadata,
repository options,
kill-point outcomes and `victimOutcome` outputs and rejection.
They do not start the commit service or the wrapper;
the process,
service,
barrier,
landing-kill,
leftover and observation fixture families cover those behaviors separately.
The unknown scenario name rejection belongs to the Rust dispatch contract and has no TypeScript counterpart.
