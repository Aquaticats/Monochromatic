# @monochromatic-dev/toml-edit-core.fuzz

Property-based verification campaign for [`@monochromatic-dev/toml-edit-core`](../core/README.md).

Non-runtime sidecar,
mirroring `package/logger/core.fuzz`,
`package/jsonc-edit/core-ts.fuzz`,
and `package/css/core-edit.fuzz`:
the runtime package's `src` stays pure production code and ships in its tarball,
while the generators,
the semantic-equality oracle,
the corpus loader,
the properties,
the run-budget tooling,
and the coverage gate live here and never publish.
The campaign lived under `package/toml-edit/core/src/fuzz/` until 2026-09-06;
the decision record and the implementation plan below predate the move and name that location in places.
Decision record:
`doc/decision/toml-edit-fuzzing.md`.
Implementation plan and status:
`HANDOVER.fuzzing.md` beside this file.

## Layout

- `src/fuzz-budget.ts`:
   the two run layers (bounded in `test:unit`,
   time-budgeted in `fuzz`) keyed on `TOML_EDIT_FUZZ_BUDGET_MS`;
   campaign mode passes fast-check's `interruptAfterTimeLimit` plugin through
   `params.plugins`,
   because fast-check 5 ignores the retired runner parameters
   (`doc/troubleshooting/fast-check-5-ignores-retired-interrupt-runner-parameters.md`).
- `src/fuzz-budget.unit.test.ts`:
   the probe that the campaign budget interrupts a property settling in
   microtasks alone.
- `src/arb-*.ts`,
   `src/escape.ts`,
   `src/mutators.ts`,
   `src/corpus.ts`:
   grammar-complete generators with an independent string escaper,
   structure-aware corruption mutators,
   and the committed-fixture and live-repository corpus loader.
   The committed fixtures live in the workspace package
   `@monochromatic-dev/test-fixture-toml-edit`,
   declared as a workspace dependency so Pants carries them into the test sandbox.
- `src/equality.ts`:
   the semantic-equality oracle over the parser's static-value projection.
- `src/*.property.unit.test.ts`:
   the properties;
   every one imports the built runtime artifact through the package name,
   never the runtime package's source.
- `src/coverage-driver.ts` and the other `src/coverage-*.ts` modules:
   the fixed-seed reachability driver over the runtime package's `/ts` source;
   `src/coverage-report.ts` calls the shared
   `@monochromatic-dev/fuzz-coverage-gate` for the V8 line-coverage projector
   and baseline gate with this sidecar's title and test exclusions.
- `coverage-baseline.json`:
   covered code lines per runtime source file;
   the gate fails on any per-file decrease.

## Pre-install workflow scope

`src/ci-scope.ts` is the deployed Node entrypoint for `.github/workflows/toml-edit-fuzz.yml`.
Note 2026-12-06T15:40:00-05:00:
that workflow was deleted this day,
when `.github/workflows/push-checks.yml` replaced the nine per-push workflows,
and no workflow calls this entrypoint today
(`doc/decision/toml-edit-ci-scope.md`,
its amendment of that day).
It stays with its suite for the next workflow that needs a scope decision.
It loads only Node built-ins and local source,
so scope detection does not require pnpm installation or a build.
The workflow's `shell: node {0}` launcher delegates to this entrypoint without Bash.

Push and pull-request events run verification.
Merge-group events validate `SCOPE_BASE_SHA` and `SCOPE_HEAD_SHA` from the event payload,
require the checked-out head to match,
verify base ancestry,
and compare those exact trees.
A missing commit or failed Git operation fails the step without writing a skip decision.
Checkout fetches full history;
the command validates missing objects rather than guessing a fallback base.

The comparison includes deletions and both sides of renames,
uses NUL-delimited paths,
and matches directory boundaries or exact contract files.
Each Git call has a 30-second timeout and a 16-MiB capture limit.
Exceeding either limit fails verification rather than silently truncating the change set.

`src/ci-scope.unit.test.ts` executes the actual workflow launcher against disposable repositories,
including a deliberately fail-open copy that proves the failure oracle detects guard removal.
Tests run on the Linux workflow host and use `/usr/bin/git` with disposable home and Git configuration.
`SCOPE_TEST_NODE` can select an older Node executable for the deployed command,
while the test harness remains on the current project runtime.
The bootstrap runtime floor is Node 22.18.0.

```sh
# From the repository root
pants --no-pantsd export-codegen //package/toml-edit/core.fuzz:test.scope
pants --no-pantsd export-codegen //package/toml-edit/core.fuzz:lint.scope
pants --no-pantsd export-codegen //package/toml-edit/core.fuzz:lint.types
```

## Running

The committed [`BUILD`](BUILD) file defines this package's tasks.
Run one with `pants --no-pantsd export-codegen //package/toml-edit/core.fuzz:<task>`.
The unit suite runs each property 300 times by default.
