# Concurrent catalog reference fixtures

These files are the TypeScript oracle for the scenario catalog metadata,
the Git version skip matrix,
the scenario outcome predicates and verdict,
the queue expectation,
and the concurrent suite consumer helpers in `package/git-policy/cli/e2e`.

## Boundary and revision

The corpus was captured from TypeScript at revision `85db6933b9cea4b57b989086b173863b1d87cc92`,
the checkout from which the capture ran.
The captured files are:

- `package/git-policy/cli/e2e/git-version-fixture.ts`
- `package/git-policy/cli/e2e/scenario-model-fixture-the-scenario-types.ts`
- `package/git-policy/cli/e2e/scenario-model-fixture.ts`
- `package/git-policy/cli/e2e/scenario-outcome-fixture.ts`
- `package/git-policy/cli/e2e/scenario-catalog-fixture.ts`
- `package/git-policy/cli/e2e/scenario-queue-fixture.ts`
- `package/git-policy/cli/e2e/scenario-model.unit.test.ts`
- `package/git-policy/cli/e2e/concurrent-e2e-consumer.ts`
- `package/git-policy/cli/e2e/scenario-expectation-fixture.ts`

The fixture files are:

- `catalog.json`:
  every exported catalog entry in `SCENARIO_CATALOG` order,
  with `name`,
  `group`,
  `summary`,
  and the optional `minimumGit`,
  `replayPlumbing` and `expectedViolations` fields.
  Workload and repository functions are omitted.
- `behavior-cases.json`:
  the exported constants,
  `compareVersions`,
  `replayPlumbingSkip`,
  the four outcome predicates,
  `amendLandingVerdict`,
  `queuedExpectation`,
  and the consumer helpers `splitFilter`,
  `parseSeed`,
  `installedGitVersion`,
  and scenario filter selection.
- `skip-matrix.json`:
  `runScenario` results for every catalog entry against seven Git releases,
  either the actual skip result with detail and zero duration or a mark that the
  minimum Git and replay plumbing checks allow the scenario to run.
- `expectation-cases.json`:
  `allSucceeded` and `landedOrConflicted` results for fixed attempt lists covering successes,
  failures,
  accepted conflict outcomes,
  pruned attempts and Unicode trim.

No live concurrency suite,
container workload,
repository or host Git service was started for the capture.
The skip matrix called `runScenario` only for rows that return before any repository or service is started.

## Reproduction steps

Run Node v26.15.1 with type stripping from the repository root.
Import the TypeScript modules directly.
For the consumer,
a scratch copy may append an export list for its private helpers and replace the
`/usr/bin/git` literal with a stand-in executable path chosen by the capture script.
Run the capture twice into separate folders and compare each output file with `cmp`.
The two captures matched byte for byte for every output file.
The capture script is not committed because these files are the durable oracle.

No normalization is applied to catalog entries,
version comparisons,
replay plumbing outcomes,
outcome predicates,
amend verdicts,
queue expectations,
split filters,
seed parsing,
scenario selection,
or skip matrix rows.
The only normalized field is the stand-in executable path inside `consumer.installedGitVersion[].error.message`,
replaced with `<git>` because the scratch stand-in path varies per capture run.

## Covered behavior

`behavior-cases.json` covers:

- `NOTE_LENGTH`,
  `SCENARIO_TIMEOUT_MS` and `REPLAY_PLUMBING_GIT`.
- `compareVersions` over a grid of versions,
  short versions,
  empty parts,
  non-numeric parts,
  leading zeros,
  and releases past two digits.
- `replayPlumbingSkip` for `absent`,
  `required` and `unused` on the same version grid.
- `isReportedConflict`,
  `isAlreadyCommitted`,
  `isBranchKeptChanging` and `isPrunedBeforeLanding` over exit codes,
  finding texts,
  bounded-retry texts,
  prune texts and selected path lists.
- `amendLandingVerdict` for in-place replacement,
  moved landing,
  root commits,
  wrong scope,
  wrong bytes,
  unobserved paths,
  path order and duplicates,
  and multiple problems in check order.
- `queuedExpectation` for no queued attempts,
  all queued,
  mixed queued and unqueued,
  duplicate tokens and an empty token.
- `splitFilter` for empty and whitespace text,
  Unicode trimming,
  duplicate entries and empty entries.
- `parseSeed` for blank text,
  leading and trailing whitespace,
  boundaries,
  non-decimal and out-of-range spellings,
  and fresh callback calls.
- `installedGitVersion` for release lines,
  platform suffixes,
  leading zeros,
  missing prefixes and missing releases.
- Scenario selection for empty filters,
  one name,
  two names in either order,
  a missing name and a mix of a known and a missing name.
  The TypeScript keeps a missing filter name as an empty selection;
  the Rust consumer refuses missing and duplicate scenario names as requested.

`skip-matrix.json` covers the minimum Git and replay plumbing skip order for all 39 catalog entries on Git 2.39.5,
2.39.99,
2.40.0,
2.53.9,
2.54.0,
2.56.1 and 3.0.0.

## Limitations

- No workload body,
  repository setup,
  service lifecycle or invariant observation is captured here.
- The skip matrix marks rows as `run` without executing them.
- The scenario filter selection records TypeScript behavior for missing names,
  which the Rust port intentionally strengthens to a refusal.
- The installed Git version parser capture uses stand-in executables that print fixed text,
  not the host Git's real output.
