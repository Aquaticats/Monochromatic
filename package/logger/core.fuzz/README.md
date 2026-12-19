# @monochromatic-dev/logger-core.fuzz

Property-based verification campaign for [`@monochromatic-dev/logger-core`](../core/README.md).

Non-runtime sidecar,
mirroring `package/jsonc-edit/core-ts.fuzz` and `package/css/core-edit.fuzz`:
the runtime package's `src` stays pure production code and ships in its tarball,
while the scripted fake sinks,
the reference model,
the properties,
the run-budget tooling,
and the coverage gate live here and never publish.

The logger differs from the parser campaigns in one structural way:
its bugs are timing and interleaving bugs,
not input bugs.
So the generators are a scheduler over sink hook settlements,
not a grammar,
and every oracle is the reference model in `src/model.ts`.
Decision record:
`doc/decision/logger-fuzzing.md`.
Plan and grill record:
`package/logger/core/bulletproofing.plan.md`.

## Layout

- `src/fuzz-budget.ts`:
   the two run layers (bounded in `test:unit`,
   time-budgeted in `fuzz`) keyed on `LOGGER_FUZZ_BUDGET_MS`;
   campaign mode passes fast-check's `interruptAfterTimeLimit` plugin through
   `params.plugins`,
   because fast-check 5 ignores the retired runner parameters
   (`doc/troubleshooting/fast-check-5-ignores-retired-interrupt-runner-parameters.md`).
- `src/fuzz-budget.unit.test.ts`:
   the probe that the campaign budget interrupts a property settling in
   microtasks alone.
- `src/fake-sink.ts`:
   a `Sink` driven by a per-hook script of outcomes,
   each hook a per-call sequence with a repeating tail,
   with a stable identity so a shrunk counterexample reads as
   `sink 2: verify [resolve*] write [reject, resolve*] flush absent`.
- `src/model.ts`:
   reference model predicting,
   per sink,
   the exact records received and the final availability,
   whether `flush()` settles within its deadline,
   the dropped-count marker record,
   and the breadcrumb count,
   for an operation sequence and the observed hook settlement order.
- `src/boundary-corpus.ts`:
   the committed message corpus behind the sink boundary properties,
   with no fast-check import.
- `src/adversarial-message.ts`:
   record arbitraries interleaving that corpus with binary text and control characters.
- `src/sink-boundary-harness.ts`:
   a throwaway package directory for the file sink,
   readers that reparse what the JSONL sinks persisted,
   and an independent reference for the console sink's output.
- `src/coverage-driver.ts` and the other `src/coverage-*.ts` modules:
   the fixed-input reachability driver over the runtime package's `/ts` source,
   its stand-ins for storage,
   page lifecycle,
   and hostile hosts;
   the V8 line-coverage projector and baseline gate live in `@monochromatic-dev/fuzz-coverage-gate`,
   and `src/coverage-report.ts` calls it with this sidecar's title and target exclusions.
- `coverage-baseline.json`:
   covered code lines per runtime source file;
   the gate fails on any per-file decrease.
- `src/browser/`:
   the Playwright browser property layer:
   a page bundle of fast-check,
   the neutral artifact,
   and the localStorage,
   IndexedDB,
   and OPFS properties,
   plus the Playwright test that loads it into the harness page and prints each browser's outcomes.
- `src/*.property.unit.test.ts`:
   the properties;
   every one imports the built runtime artifact through the package name,
   never the runtime package's source.
   `dist` is not committed,
   so a build older than the runtime source runs the reference model against code the source no longer has,
   and both layers therefore build the runtime first.
- `src/artifact-freshness.unit.test.ts`:
   the guard for that import,
   failing with the build task to run when the artifact is older than any runtime source file it was built from.

## Coverage baseline history

Recorded 2026-12-06T11:50-05:00,
unapproved and non-final:
the round that repaired the gate wrote this section,
and the coordinating session has not reviewed it.

- First freeze,
   2026-09-06:
   3376 of 3623 code lines across 27 runtime source files,
   as recorded in `../../../doc/decision/logger-fuzzing.md`.
- Second freeze,
   2026-12-06:
   5525 of 6050 code lines across 42 runtime source files,
   and one file's count fell,
   `src/create-logger.ts` from 530 to 513.
   Two commits moved covered code out of that file,
   rather than deleting it:
   `853a5c2e44` (2026-10-18) moved its write tracking into `pending-writes.ts`,
   `ad819520e9` (2026-11-08) took the verify machinery into `sink-probe-watch.ts`,
   `sink-verification-reports.ts`,
   `with-host-timeout.ts`,
   and `error-format.ts`,
   and `9424fa43de` (2026-11-09) reshaped its flush wait.
   The file holds 522 code lines today,
   fewer than the 530 the first freeze demanded,
   so that count was out of reach from `853a5c2e44` on.
   Its nine uncovered lines are four internal guards:
   a missing sink entry,
   a duplicate verdict,
   a second `initialize` call,
   and a flush catch whose operation never rejects.
   The first freeze recorded two of that kind.
   Of the 27 files it measured,
   26 are at or above the count it recorded;
   `src/sink/file.ts` is one of them,
   which this round's driver now reaches completely (267 of 267).
   The second freeze also adds 15 modules the gate did not measure before.
   The drop is not a Node or V8 counting shift:
   the 10 files whose code is unchanged since the first freeze,
   apart from indentation,
   still report exactly the counts it recorded,
   under Node 26.14.0 / V8 14.6.234,
   while that freeze ran the floating `node = "latest"` of 2026-09-06.
- Third freeze,
   2026-12-16T23:13:53-05:00:
   `src/create-logger.ts` fell from 513 to 511 covered lines because
   issue 2353 removed the call that retired a sink whose flush hook rejected.
   The same refreeze absorbed increases merged on main after the second freeze in `src/node.ts`,
   `src/pending-writes.ts`,
   `src/sink/file-retention-clean.ts`,
   `src/sink/indexed-db.ts`,
   `src/sink/record-buffer.ts`,
   and `src/sink/session-storage-store.ts`.
- Fourth freeze,
   2026-12-17T10:20:31-05:00,
   unapproved and non-final:
   issue 653 moved the shared buffered-sink members into
   `src/sink/buffered-sink.ts` (150 covered lines) and the web storage
   engines' eviction walk into `src/sink/web-storage-eviction.ts` (144 covered
   lines),
   lowering the six moved-from files by the moved lines while adding those two
   files,
   the previously unrecorded `src/sink/stderr.ts` (38 covered lines),
   and one line in `src/sink/index.ts`.
   The baseline holds 45 files and 5719 covered lines,
   up from 42 files and 5691 covered lines.
- Gate repair,
   2026-12-17T03:18:48-05:00,
   unapproved and non-final:
   `src/sink/file-retention-sweep.ts` stayed at 264 covered lines,
   and its fresh-stamp throttle return in `sweepLogDirectory` had
   been reached only when a default logger's project log directory still
   held a `.logger-retention-sweep` stamp from an earlier run within the five-minute interval,
   so a hosted runner with no left-over log directory reported 263.
   The driver now sweeps one staged destination twice at one instant,
   covering the throttle return on every run,
   and the gate names the uncovered line numbers of each regressed file in its failure message.

## Running

The committed [`BUILD`](BUILD) file defines this package's tasks.
Run one with `pants --no-pantsd export-codegen //package/logger/core.fuzz:<task>`.
The unit suite runs each property 60 times by default.
Both layers build `//package/logger/core` first,
because the properties compare that build with the reference model:
`fuzz` and `test:unit` both run it through their `depends`.
Runs that do not go through this package's `test:unit` task need the build first:
a bare `node src/orchestration.property.unit.test.ts`,
or the root `test:unit`,
which starts each test file directly.
`src/artifact-freshness.unit.test.ts` names that step when it is missing,
because a stale build made a property report a model disagreement
(`no-backend throw agreement`) on 2026-11-10
that no current source produced.
The browser property layer runs locally in podman:
build the bundle with `bundle:browser-properties` first,
then run `pants --no-pantsd export-codegen //:test.browser -- package/logger/core.fuzz/src/browser/properties.browser.test.ts`.
