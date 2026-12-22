# Concurrent report reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records TypeScript behavior before the Rust port of the report,
JSONL event,
ledger and work-record fixtures.
The owner has not accepted the Rust port or these fixtures.
What was done,
checked and what stays open is stated in this file.

## Boundary

These files are the durable oracle for the `report-fixture.ts`,
`jsonl-event-fixture.ts`,
`ledger-fixture.ts` and `work-record-fixture.ts` modules of `package/git-policy/cli/e2e`.
They cover the report formatter,
JSONL policy event extraction and exit-contract checks,
ledger content digests,
snapshot copies and workload digests,
and work-record listing,
claims,
placements and branch-tip reads.
They do not define Rust names,
crate layout,
task bindings,
shared interfaces or production rollout.
No live service,
Git repository,
network or host state is used.
Only disposable directories under the capture run's own scratch tree were written.

## Captured revisions

Old capture was taken at the commit checked out in this worktree,
`ce365d5d720bc7de3d96568c809fa2a108bbd734`,
with the TypeScript sources of `package/git-policy/cli/e2e` at that commit.
The captured files are:

- `package/git-policy/cli/e2e/report-fixture.ts`
- `package/git-policy/cli/e2e/jsonl-event-fixture.ts`
- `package/git-policy/cli/e2e/ledger-fixture.ts`
- `package/git-policy/cli/e2e/work-record-fixture.ts`

The branch-aware work-record capture was taken from `main` at
`248356eaaeb017d7402299f82746b7c785e92131`,
whose `work-record-fixture.ts` carries the issue 7161 repair.
`work_record_old_capture.json` preserves the pre-7161 capture unchanged.
`work_record_branch_cases.json` records the repaired branch-suffixed behavior,
including the `push-<oid>-<branchDigest>` id where `branchDigest` is the first
16 lowercase hex digits of SHA-256 over UTF-8 `refs/heads/<branch>`.
The service still reads old push ids without the branch suffix.
The capture ran with Node v26.15.1.
No Git command was run.

## Fixture files

- `report_cases.json`:
  `formatResult`,
  `summarize` and `runPassed` inputs and outputs.
  It covers status padding,
  workload prefix truncation,
  empty workload printing,
  notes,
  violations,
  detail line cap and empty detail,
  summary ordering and pass/skip/error/fail verdicts.
- `jsonl_event_cases.json`:
  `extractPolicyEvents` and `checkExitConsistency` inputs and outputs.
  Accepted cases cover ordered events,
  trust-warning filtering,
  optional fields,
  CRLF input and documented exit contracts.
  Rejected and malformed cases cover malformed JSON lines,
  missing schema version,
  missing sequence or type,
  sequence gaps,
  fractional sequences and every exit-contract violation rule.
- `ledger_cases.json`:
  `contentOf`,
  `createLedger` operation sequences with full snapshots,
  and `workloadDigest` inputs and digests.
  It covers absent and present content,
  staging add and clear,
  snapshot independence,
  attempts and auxiliaries in completion order,
  digest independence from completion order and timing facts,
  absent captured bytes,
  captured list order,
  escaped and unicode labels and paths,
  and attempt modes.
- `work_record_old_capture.json`:
  the pre-7161 capture of `pushRecordNames`,
  `waitForPushRecord`,
  `waitForBranchMove`,
  `readBranchTip` and `workRecordPlacements`.
  Its placement rows cover permitted records,
  claims,
  torn JSON,
  non-object JSON,
  non-numeric tries and absent state directories.
- `work_record_branch_cases.json`:
  the branch-aware capture of `pushBranchSuffix`,
  `pushRecordId`,
  `pushRecordNames`,
  `waitForPushRecord`,
  `waitForBranchMove` and `workRecordPlacements`.
  It covers current branch exact and claimed names,
  another branch,
  a legacy id without the branch suffix,
  the `until: 'claimed'` observation,
  wrong-branch rejection in listing and placement lookup,
  and permitted,
  torn and absent placement rows.

## Determinism and normalization

Each case was executed through the actual TypeScript code twice in separate Node
processes,
and the two output directories were compared recursively with `diff -r`.
Every file matched byte for byte.
Outputs were written as `JSON.stringify(value, null, 2)` plus one newline.

Only these fields were normalized:

- In `jsonl_event_cases.json`,
  the parenthesized parser message inside a
  `malformed JSONL line (...): <line>` issue is replaced with `<JSON.parse error>`.
  The prefix,
  separator and original line remain exact.
  The Node parser wording is implementation and version detail,
  not an interface contract.
- In `ledger_cases.json` snapshots,
  the worktree map entries are sorted by path
  and the staged set is sorted by name.
  JavaScript `Map` and `Set` insertion order is not part of the snapshot's
  semantic value.
  Attempt and auxiliary arrays keep completion order.
  Each snapshot row records `afterOperation`,
  the count of preceding operations
  applied before that snapshot was taken.
- In the missing-reference case of `readBranchTip`,
  the temporary root in the
  error message is replaced with `<root>`.
  The error name and code are stored beside it.
- Work-record placement and listing cases create at most one matching item per
  state directory,
  so the fixture records state order without depending on filesystem directory
  order.

No timestamp,
duration,
temporary path,
runtime version,
user,
host or machine identifier appears in a fixture.
The timeout outcomes of `waitForPushRecord` and `waitForBranchMove` are not
captured because the TypeScript timeout is 60 seconds.
Rust controls inject a zero deadline to exercise that branch without waiting.

## Reproduction steps

The capture driver was a Node v26.15.1 TypeScript script kept outside the
repository and is not committed.
To reproduce a family from the repository root:

1. Import the named TypeScript module from `package/git-policy/cli/e2e` with
   Node's type stripping,
   or for branch cases import `work-record-fixture.ts` from `main` at
   `248356eaaeb017d7402299f82746b7c785e92131`.
2. For each row of the fixture,
   build the filesystem setup under a fresh disposable directory when the row
   has `setup`,
   with state files under
   `<root>/git/monochromatic-git-policy-cli/work/<state>/<name>` and loose refs
   under `<root>/common/<path>`.
3. Call the TypeScript function with the row's `input` or `setup` fields,
   applying the normalization rules above.
4. Serialize with `JSON.stringify(value, null, 2)` and a trailing newline.
5. Run step 3 twice in separate processes and compare both output folders with
   `diff -r`.

## Limitations

- The old work-record capture records the pre-7161 branch-unaware push listing
  and wait behavior for old ids.
  Issue 7161 intentionally supersedes that listing and wait filter.
  The branch-aware capture records the current expected behavior.
- The fixtures cover the exported functions of the four named modules and their
  current unit-test cases,
  not the whole concurrent suite or a live service.
- The malformed JSON parser message is intentionally not matched word for word;
  only its presence and surrounding text are controlled.
- JavaScript non-finite numbers and lone surrogate strings cannot be stored in
  JSON fixtures and are not represented here.
