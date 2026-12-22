# Commit invariants reference fixtures

These files are the TypeScript oracle for the pure concurrency invariant checker,
its content helpers,
and the pure scenario verdict in
`package/git-policy/cli/e2e/invariant-fixture.ts`,
`package/git-policy/cli/e2e/invariant-model-fixture.ts`,
`package/git-policy/cli/e2e/scenario-model-fixture-the-scenario-types.ts`,
and `package/git-policy/cli/e2e/invariant.unit.test.ts`.

## Boundary and revision

The corpus was captured from TypeScript at revision
`c8a5c30d661342654e448deb87025d4fad25e0e2`,
the last change to the captured TypeScript files.
The captured files are:

- `invariant-verdicts.json`:
  `describeContent`,
  `sameContent`,
  `checkInvariants`,
  the real `extractPolicyEvents` and `checkExitConsistency` outputs used as event controls,
  and `judge`.
- `scenario-names.json`:
  the scenario names of `SCENARIO_CATALOG` in current catalog order,
  taken independently from
  `package/git-policy/cli/e2e/scenario-catalog-fixture.ts`.

No live concurrency suite,
container workload,
or agent run was part of the capture.

## Reproduction steps

At revision `c8a5c30d661342654e448deb87025d4fad25e0e2`,
run Node with an uncommitted scratch TypeScript script outside the repository.
Import `checkInvariants`,
`describeContent`,
`sameContent`,
`judge`,
`SCENARIO_CATALOG`,
`extractPolicyEvents`,
and `checkExitConsistency` from the captured TypeScript files.
Build the fixed observations,
event-control stderr texts,
and judge inputs recorded in these files.
Serialize both output documents with two-space JSON indentation and a final newline.
Run the script twice into separate output directories and compare both files with
`cmp`.
The two captures matched byte for byte for every case,
including observations rejected by violated invariants and verdicts rejected by a missing expected name.
The capture script was not committed because the fixtures are the durable oracle.

## Encoding and normalization

No output field was normalized.
Inputs are fixed observations whose content states use SHA-256 digests of fixed text
and whose commit IDs use SHA-1 of fixed text.
Event issue strings come from the TypeScript event extractor and exit-consistency checker
on fixed stderr inputs.
No timing,
duration,
temporary path,
runtime version,
user,
host,
or machine identifier appears in either fixture.
The `source.revision` value is the TypeScript revision,
not the commit that adds this corpus.

## Covered behavior

`invariant-verdicts.json` covers:

- `describeContent` for absent content,
  full and short digests,
  an empty digest,
  and the twelve-character prefix boundary.
- `sameContent` for absent pairs,
  present pairs with equal and different digests,
  case differences,
  and empty digests.
- `checkInvariants` for clean runs,
  merged acceptable content,
  harness-staged paths,
  landed-once outcomes for exit-zero,
  failed,
  killed,
  and commit-landed-naming attempts,
  missing and corrupted event controls,
  landed branch,
  scope,
  bytes,
  remote containment,
  push rejection surfacing,
  hook facts,
  auxiliary commands,
  worktree preservation,
  index reverts and drift,
  leftovers,
  unsettled work,
  fsck,
  and scenario expectations.
- `judge` for ordinary scenarios,
  exact positive-control expected sets,
  missing and extra found names,
  duplicate expected names,
  and JavaScript UTF-16 ordering of invariant names.
- The TypeScript unit tests covered by this corpus are:
  `accepts a clean run, including merged content and harness-staged paths`,
  `requires exit-0 attempts to land exactly once`,
  `forbids failed attempts from landing unless commit-landed names the commit`,
  `lets a killed attempt land at most once`,
  `reports wrong bytes, wrong branch, and out-of-scope paths`,
  `requires remote containment and hook facts only where they apply`,
  the amended published history exemption test,
  `reports event issues of attempts and auxiliaries`,
  `reports lost worktree edits, index reverts, drift, leftovers, unsettled work, fsck, and expectations`,
  `passes ordinary scenarios only without violations`,
  and `passes positive controls only on the exact planted set`.

`scenario-names.json` holds the independent scenario name list in catalog order.
It is an oracle for the later scenario catalog port and captures no scenario bodies.

## Limitations

- The checker corpus uses realistic injected observation records and does not run
  Git,
  a wrapper service,
  processes,
  or containers.
- Commit IDs and content digests are ASCII identifiers in the corpus.
  Rust short display uses UTF-16 code-unit prefixes like JavaScript slice,
  but a prefix that splits a surrogate pair would produce a lone surrogate in JavaScript,
  which Rust text cannot hold.
- Event issue strings are strings belonging to observations,
  not a port of JSONL event decoding.
- The scenario names fixture records names and catalog order only,
  not scenario definitions,
  groups,
  repository options,
  or workloads.
