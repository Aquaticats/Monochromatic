# Shared-file workload reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records the TypeScript repository options and seeded workload decisions before the Rust port of
`package/git-policy/cli/e2e/scenario-shared-file-fixture.ts`
and
`package/git-policy/cli/e2e/scenario-subsumption-fixture.ts`.
The owner has not accepted the Rust port or these fixtures.

## Boundary

`workload_shared_edits_cases.json`
is the durable oracle for the two TypeScript scenario definition files:

- `shared-file-non-overlapping-hunks`
- `shared-file-overlapping-hunks`
- `shared-file-adjacent-edits`

For each of the seeds `0`,
`1` and `4294967295`
with Git `2.56.1`,
it records:

- the suite's exact per-scenario generator fork seeds
  (`deriveSeed({ seed, label: '<scenario>@2.56.1' })`,
  then `fork('repository')` and `fork('workload')`),
- the actual `definition.repository(...)` result,
  including the exact `shared.txt` seed bytes,
- the seeded workload decisions
  (`firstFrom` and `secondFrom` for the hunk pair,
  `at` and `placement` for adjacent edits,
  and the later placements drawn when a later seed would pick another placement),
- the pure TypeScript prepared contents and expectation records,
- the observed arrivals,
  captured text,
  exits and branch tip of the positive-control run,
- the service actions the shared-file pair performs
  (`settle-service-work`, then `restart-service`),
- the TypeScript rejection rows for out-of-range adjacent line indexes
  and the failing expectation names of the planted unit-test runs.

Live workload comparisons use the existing TypeScript suite reports under
`fixtures/concurrent-commit-suite/current-service`
for these same scenarios and seeds.
Those reports record each scenario's verdict,
workload digest,
attempt exits and violations.

## Captured revision

Captured from checkout `63a2f3e1edf08e978d3cb8f015de90bc5863381d`.
The capture ran with Node v26.15.1 and Git 2.56.1.
No live commit service,
wrapper invocation,
Git repository or network was used for the capture;
it loaded the TypeScript modules and called their pure scenario repository and workload
helper paths with fixed inputs.

## Reproduction steps

At the captured revision,
run Node with type stripping from any directory and import
`scenario-shared-file-fixture.ts`,
`scenario-subsumption-fixture.ts`,
`seeded-random-fixture.ts`,
`content-fixture.ts`,
`shared-file-hunk-fixture.ts`,
`shared-file-hunk-expectations-fixture.ts`,
`subsumption-adjacent-edits-fixture.ts`
and
`subsumption-adjacent-edits-expectations-fixture.ts`
by absolute path.
For each recorded seed and scenario,
derive the scenario seed with label `'<scenario>@2.56.1'`,
fork `'repository'` for `scenario.repository`,
fork `'workload'` for the seeded decisions,
and build the pure contents and expectations with the fixed synthetic attempt records
and conflict findings recorded in the file.
Serialize the document with two-space JSON indentation and one final newline.
The capture script is not committed because this file is the durable oracle.
Two runs into separate folders matched byte for byte,
including both rejected adjacent index paths.

## Normalization limits

No output field is normalized.
All inputs are fixed seeds,
line indexes,
strings and synthetic attempt records.
Node Buffer values use the wire shape `{"type":"Buffer","data":[...]}`.
The file stores no path,
time,
process number,
host fact or machine identifier.
The live workload schedule,
commit service interleaving and wrapper output are outside this pure capture;
they are covered by the existing current-service reports named above.
