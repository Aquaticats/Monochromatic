# Scenario kept evidence reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records the TypeScript behavior before the Rust port of
`scenario-kept-reference-fixture.ts`,
`scenario-kept-reference-judge-fixture.ts`
and the applicable kept-evidence controls of
`scenario-phase-kill-fixture.unit.test.ts`.
The owner has not accepted the Rust port or these fixtures.
What was done,
what was checked and what stays open is stated in this file.

## Boundary

These files are the durable oracle for the named TypeScript modules of
`package/git-policy/cli/e2e`.
They cover kept and scratch reference names,
pruned-log parsing,
service keep-line parsing,
commit-subject token checks,
the kept-reference judgement,
real-Git reference listing,
commit-subject reads,
branch,
remote and tag reachability,
recovered-reference reads and the bounded settle wait.
They do not define Rust names,
crate layout,
task bindings,
shared interfaces or production rollout.
The capture runs no live wrapper,
commit service,
network,
credential or real user state.
Every Git command runs in a disposable fixture under the capture run's own
scratch tree with its own `HOME`,
isolated `XDG_RUNTIME_DIR`,
`GIT_CONFIG_NOSYSTEM=1`,
`LANG=C`,
`LC_ALL=C`
and no session bus address.

## Captured revision

Captured from the checked-out tree at
`19c8ea515295aff8a610a5db84657ed54e8e2b7f`.
The last change to each captured TypeScript file is
`46b78f5adbd50e757b75de4217700770d33d14e3`
for `scenario-kept-reference-fixture.ts`,
`scenario-kept-reference-judge-fixture.ts`,
`scenario-phase-kill-fixture.ts`
and `scenario-phase-kill-fixture.unit.test.ts`.
That revision includes the post-issue-7161 change:
the recovered identity comes from the service keep line,
and a pruning record for `reached-a-branch` is accepted only when a local branch,
remote-tracking reference or tag reaches the commit.
The capture ran with Node v26.15.1 and Git 2.56.1.

## Files

- `pure_cases.json`:
  the deterministic answers of the constants,
  `isKeptReferenceName`,
  `attemptTokensInSubject`,
  `subjectCarriesOneOfAttemptTokens`,
  `parsePrunedKeptReferences`,
  `parseKeptRecoveryLog`,
  `recoveredKeptReferenceIdentities`
  and `judgeKeptReferences`.
  Each case stores its operation,
  input and expected success value or rejection text.
  Cases cover all three service keep-line shapes,
  malformed and non-object log lines,
  missing and wrong-typed log fields,
  the after-branch-move branch,
  absence,
  wrong token,
  extra token and prefix token subjects,
  malformed and dangling kept names,
  wrong pruning reasons,
  unreachable pruning records
  and replaced or changed final references.
- `git_cases.json`:
  the repository recipe and the captured answers of
  `sideRefs`,
  `readKeptReference`,
  `readPrunedKeptReferences`,
  `branchReachableCommits`,
  `recoveredKeptReferences`
  and `settledKeptReferences`.
  The recipe builds one main repository with a seed commit,
  a feature-branch commit,
  a tag-only commit,
  a remote-tracking-only commit,
  two kept-reference-only commits,
  two scratch references and a not-a-repository folder.
  Cases cover absent and malformed pruning logs,
  a dangling commit object,
  a missing Git executable,
  an absent namespace,
  a non-repository worktree,
  branch,
  remote and tag reachability,
  recovered keep lines in both service shapes,
  a keep line after the branch move,
  a dangling recovered object,
  the settle wait that ends when a reached reference disappears,
  the settle wait that reaches its deadline,
  and reading without a pruning pass.

## Determinism and normalization

Each capture ran the same uncommitted Node script twice in separate output
directories and `diff -r` compared both output directories with no
differences.
The script is not committed because these fixtures are the durable oracle.

The capture sets no `GIT_AUTHOR_DATE`,
`GIT_COMMITTER_DATE`
or `--date`.
Commit object IDs therefore differ between runs,
so the following fields are normalized:

- Every commit object ID is replaced by `commit:<recipe name>`
  using the commit name in the recipe.
  This applies to reference listings,
  kept-reference reads,
  recovered references,
  pruning records and rejection messages.
- Disposable case roots in messages and missing executable paths are replaced
  by `<root>`.
- Reachability results are sorted after replacing commit IDs with tokens.
- V8 `JSON.parse` syntax-error messages are normalized to `invalid JSON`.
  Structural parser error messages keep their exact text,
  including the offending line.
- Tree and blob object IDs do not appear in the captured cases.

No timestamp,
temporary path,
host name,
user name or machine identifier is retained.

## Reproduction steps

At revision `19c8ea515295aff8a610a5db84657ed54e8e2b7f`:

1. Run Node v26.15.1
   with a TypeScript capture script kept outside the repository.
2. Import the exported constants and functions from
   `package/git-policy/cli/e2e/scenario-kept-reference-fixture.ts`
   and `package/git-policy/cli/e2e/scenario-kept-reference-judge-fixture.ts`.
3. Materialize the recipe in `git_cases.json` in a disposable directory
   under the capture scratch tree with plain `git` from a minimal `PATH`,
   the isolated environment named under Boundary,
   and no Git date overrides.
4. Run every pure case and every Git read case,
   normalize the named fields above,
   and write each document with two-space JSON indentation and a final newline.
5. Repeat steps 1 to 4 into a second output directory and compare the two with
   `diff -r`.

## Limitations

- Commit object IDs are not pinned because the capture sets no Git date
  variables.
  The recipe names map them and tests rebuild the same recipe.
- The V8 `JSON.parse` syntax-error text is not reproduced by the Rust parser.
  Rejected syntax cases compare the normalized `invalid JSON` marker,
  while structural messages are exact.
- The settle-wait deadline case waits the production ten-second interval
  during capture.
  The Rust test can use shortened timing to check the same state transition,
  because the result keeps the final references and pruning records.
- The Rust declaration guards in the TypeScript unit test read the wrapper
  crate's Rust sources at test time.
  They are not part of this JSON corpus.
- The TypeScript unit test also checks the phase-kill scenario names.
  That workload is outside this kept-evidence port,
  so only the fault-point declaration check is carried here.
- The capture runs no live commit service,
  wrapper,
  remote push,
  credential or host service manager.
