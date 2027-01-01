# Scenario claim settlement reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records TypeScript behavior before the Rust port of service work settlement and claim recovery observation.
The owner has not accepted the Rust port or these fixtures.

## Boundary

These files are the durable oracle for these modules of `package/git-policy/cli/e2e`:

- `service-settle-fixture.ts`
- `service-settle.unit.test.ts`
- `scenario-claim-recovery-fixture.ts`

The capture also covers the claim-recovery assertions of `push-work-records.unit.test.ts`.
No live commit service,
wrapper process,
Git repository or network was used.
Only disposable directories under the capture run folder were written.
The capture records waiting for the push claim,
holder tokens in claim file names and the `tries` count the service writes into recovered records.

## Captured revision

Captured from the worktree at commit `3c11c520ae51ddc42d40df1d500548021d28169c`,
whose TypeScript sources were captured as they stood there.
The last change to each captured TypeScript file was:

- `package/git-policy/cli/e2e/service-settle-fixture.ts`:
  `e048b1feb51cdd0b1a4d82509da60f96391b3a72`
- `package/git-policy/cli/e2e/service-settle.unit.test.ts`:
  `59d39fbbd33543d9e6a21daaa69faba6197c9af8`
- `package/git-policy/cli/e2e/scenario-claim-recovery-fixture.ts`:
  `8404e74faac794fd001609ba1fad0ca6bcfddec0`
- `package/git-policy/cli/e2e/service-kill-lease.unit.test.ts`:
  `54bf3b28ce8b8d5ec1af048ac16c4e39516048c4`
- `package/git-policy/cli/e2e/push-work-records.unit.test.ts`:
  `f48bcf73575555f76e981c49f56f1459497c1ae7`

The capture ran with Node v26.15.1.
The capture driver stayed in the run's scratch folder and is not committed.

## Files

- `claim_settlement_cases.json`:
  constants read from the captured source text,
  the push and maintenance record ids used by the cases,
  `isStagingName` behavior observed through `waitForServiceWork` for staging and non-staging names,
  `waitForServiceWork` outputs for missing directories,
  staging files and real records in every outstanding state,
  state transitions of one record across `pending`,
  `claimed`,
  `recovering` and `done`,
  rejected `ENOTDIR` paths for `waitForServiceWork` and `settleServiceWork`,
  `settleServiceWork` on absent and staging-only work directories,
  `claimsAtKill` outputs including the expectation record and claimed ids,
  and `claimsRunExpectation` outputs including the recovery `tries` rule.

## Reproduction steps

At the recorded revision,
run Node v26.15.1 with an uncommitted scratch script outside the repository.
Import `waitForServiceWork` and `settleServiceWork` from `service-settle-fixture.ts`,
`claimsAtKill` and `claimsRunExpectation` from `scenario-claim-recovery-fixture.ts`
and `pushRecordId` from `work-record-fixture.ts`.
Create disposable work directories under the capture run folder.
Write work records with `{"tries":0}` or `{"tries":1}` content.
Call the waits with `deadlineMilliseconds: 0`,
use `fs.rename` for the state transition steps,
and catch the rejected directory reads to record only the error name and code.
Read the integer and string constants from the captured TypeScript source text.
Serialize the output document with two-space JSON indentation and a final newline.
Run the capture twice into separate output directories and compare the two files with `cmp`.
The two captures matched byte for byte for every case,
including the rejection paths.

## Encoding and normalization

- No output field is normalized.
  Disposable work paths and run folder names never enter the output.
  Error messages are omitted;
  only the Node error name and code are recorded.
- Each work directory listing case places at most one matching record per state,
  so filesystem `readdir` order does not vary between captures.
  The staging-name cases place one candidate in `pending` and observe whether the wait reports it.
- The `POLL_MILLISECONDS`,
  `SETTLE_DEADLINE_MILLISECONDS`,
  `CLAIMED_KINDS` and `DONE` values were read from the captured TypeScript source text
  because those declarations are not exported.

No timing,
duration,
process identifier,
host or machine identifier appears in the fixture.

## Covered TypeScript tests

The TypeScript test names covered by these cases are:

- `treats a killed writer staging file as no pending, claimed or recovering record`
- `still reports a real pending record beside a staging file`
- `recognizes a claimed push on the current branch and keeps its identity after recovery`,
  for its `claimsAtKill` and `claimsRunExpectation` calls.

That test's `waitForPushRecord` call and the settled push-record counting of
`counts one completed push on its branch and exposes duplicates across terminal states`
belong to the already ported work-record modules and are not part of this corpus.
`service-kill-lease.unit.test.ts` has no captured case in this file.
Its applicable controls run in Rust against the linked wrapper library's `CLAIM_LEASE`,
the scenario timeout and the settlement wait deadline;
the service kill scenario itself is owned by another module.

## Limitations

- The corpus neither starts a commit service nor runs the wrapper or Git.
  It records the observation helpers over disposable work directories only.
- `service-settle-fixture.ts` keeps `isStagingName` and `namesIn` private,
  so the staging predicate is pinned through the public wait result rather than a direct call.
- `waitForServiceWork` outputs are captured with a zero deadline.
  Polling until a record disappears is covered by changing the directory between calls;
  no wall-clock delay is recorded in the fixture.
- `claimsAtKill` and `claimsRunExpectation` read only `branch` and `gitDir` from the repository record.
  Common-directory and other repository fields were not part of the capture.
