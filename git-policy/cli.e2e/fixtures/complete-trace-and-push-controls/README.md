# Complete trace and push control reference fixtures

## Status

Reference capture for the remaining trace and push controls of issue 6360.
The capture records the current TypeScript answers before the new Rust integration controls are added.

## Boundary and revision

The capture reads these TypeScript files at commit `950d8f712f51c6169a13efc4af46a913f14fc39c`:

- `package/git-policy/cli/e2e/commit-shape-log-fixture.ts`
- `package/git-policy/cli/e2e/commit-shape-trace-fixture.ts`
- `package/git-policy/cli/e2e/work-record-fixture.ts`
- `package/git-policy/cli/e2e/scenario-claim-recovery-fixture.ts`
- `package/git-policy/cli/e2e/staging-one-at-a-time-fixture.ts`

The capture ran with Node v26.15.1 under an isolated home,
runtime directory and cache directory,
with no session bus and an inert search path holding no programs.
No service,
Git repository,
network or child program was used.

## Files and covered behavior

- `gitlink.raw-log.input`:
  raw `git log` text for an addition of a mode `160000` gitlink with an empty blob size map.
- `gitlink.parsed.json`:
  `parseCommitShapeLog` output for `gitlink.raw-log.input`.
- `gitlink.trace.json`:
  `serializeCommitShapeTrace` output for `anonymizeCommitShapes` over that parsed commit,
  an empty blob-size map and source `fixture`.
- `push_and_claim_cases.json`:
  two `waitForPushRecord` running observations and one `claimsRunExpectation` case.
  The first running observation sees a current-branch `done` record while settled is true.
  The second running observation sees an empty work directory while settled is true.
  The claim case settles the claimed push with `tries` one while the unclaimed maintenance record has `tries` zero.
- `staging_throw.json`:
  `runInStagingOrder` order and caught error when the first command throws.

Every input and expected output is stored without normalization.
No timing,
temporary path,
runtime version,
user or machine identifier enters the fixture.

## Reproduction

A temporary TypeScript driver imported the captured TypeScript modules by file URL,
created disposable work directories under the run's scratch folder,
and wrote the five files above with two-space JSON indentation and a final newline for JSON.
The driver ran twice into separate output folders,
and `diff -ru` printed nothing,
so the captured files were stable across both runs.
The same TypeScript test files passed under the same isolated environment:
`package/git-policy/cli/e2e/commit-shape-trace.unit.test.ts`,
`package/git-policy/cli/e2e/push-work-records.unit.test.ts` and `package/git-policy/cli/e2e/trace-replay.unit.test.ts`.
