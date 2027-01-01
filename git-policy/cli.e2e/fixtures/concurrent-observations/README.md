# Concurrent observation reference corpus

This directory holds the deterministic TypeScript oracle for the four observation modules under test:

- `package/git-policy/cli/e2e/observation-fixture.ts`
- `package/git-policy/cli/e2e/observation-fixture-the-observations.ts`
- `package/git-policy/cli/e2e/observation-attempt-fixture.ts`
- `package/git-policy/cli/e2e/observation-attempt-fixture-the-attempt-parts.ts`

The corpus was captured at source revision `85db6933b9cea4b57b989086b173863b1d87cc92`
on Node `v26.15.1` and Git `2.56.1`.
It holds 43 cases across `findLeftovers`,
`findStagedDifferences`,
`findAmendedPublished`,
`acceptableContents`,
`laterCaptureContents`,
`settledPushRecords`,
`observeAttempt` and `observeRun`.
Each function has accepted cases and rejection paths;
the cases cover moved and in-place amends,
clean merges and conflicts,
leftover roots and kept references,
staged reverts and harness staging,
later captures,
settled and ignored work records,
hooks,
events,
push rejection messages and branch reachability.

## Reproduction

The generating script is deliberately not committed.
It imported the four TypeScript modules with Node 26 type stripping
and called them on disposable Git repositories.
Each repository lived under a scratch folder with its own `HOME`,
`XDG_CONFIG_HOME` and `XDG_RUNTIME_DIR`,
with no session bus and with plain `git` from a minimal `PATH`.
The observation code ran real Git for its reads,
while a small inert `git` stand-in recorded only the notice-showing command.
The same prepared repositories were captured twice and the two JSON files were compared byte for byte;
both runs matched.

`observation_cases.json` stores:

- the fixture repository shape,
- the external reads each case needs,
- the typed operation input,
- the expected success value or normalized error text.

Rust tests replay the stored external reads through the typed read trait,
then compare the Rust value with `expected` semantically.

## Normalization limits

Only the following fields are normalized:

- Repository and environment paths use `/fixture/<case>/root/...` placeholders.
- `ProcessOutcome.durationMs` in fixture inputs is `0`;
  observation reads only `exitCode`,
  `signal`,
  `stdout` and `stderr`.
- Recursive common-directory entries are sorted with `localeCompare`,
  because filesystem listing order is not stable.
- `settledPushRecords` entries are sorted by object id,
  because map insertion order follows directory listing order.
- Error text replaces the disposable capture root with its fixture path.
- An absent `signal` field stays absent,
  matching the TypeScript optional field.

No timing,
temporary path,
host name,
user name or machine identifier is retained.
SSH signing key generation was refused by the host profile
(see `doc/troubleshooting/apparmor-ssh-keygen-refuses-a-key-in-a-runs-scratch-folder.md`),
so `signatureValid` is captured for unsigned commits only;
its true branch is covered by a deterministic fixture control in Rust.
