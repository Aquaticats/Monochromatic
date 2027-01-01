# @monochromatic-dev/fuzz-coverage-gate

The one owner of the fuzz coverage gate every sidecar calls.
It decides whether a fuzz coverage run covered at least its committed baseline,
and it keeps both ways of counting the repository uses:

- **Function count** (generation A):
  per runtime source file,
  the largest number of executed functions any single coverage process saw,
  gated against a baseline keyed by package-relative source path.
  Sidecars whose runtime packages predate line coverage keep this answer,
  so their frozen baselines keep their meaning.
- **Line count** (generation B):
  per target file,
  the union of covered code lines across coverage processes,
  gated against a baseline of covered line counts.
  Logger and toml-edit keep this answer,
  and a regressed file's failure line lists the code line numbers
  still uncovered in this run so the check log says where to look.

The package owns the V8 coverage shapes,
the target classifiers,
the bitmap painter and line projector,
the baseline load,
serialize and compare,
the summary formatter,
the regression gate,
and the report command line.

## How a sidecar uses the gate

Each sidecar keeps a small `src/coverage-report.ts` naming its subject package,
its target exclusions,
and its summary title.
The gate measures the subject package's `src` reachability,
not the sidecar,
with a source marker at `<subject package>/src`.
Test files and files under the bench,
fuzz,
and conformance directories are not targets.
A sidecar may exclude further test-only source paths;
those are unreachable from the public API and covered by their own unit tests and the mutation run.
A change that makes a covered function unreachable from the public API fails the gate.

## The choice for issue 613

A session took this choice itself and offered the owner a veto;
no veto is recorded
(`doc/handover/questions-for-the-owner-sorted-2026-12-15/entries-moved-out-classed-internal.md`):
one shared package that keeps both coverage generations,
so no sidecar's baseline changes meaning.
The issue's 2026-10-08 maintainer comment also stands:
each package keeps its intended target exclusions
and its expected-error probe behavior.

## One answer where the copies disagreed

Generation B used to treat a missing baseline as an empty baseline in `check` mode,
so logger and toml-edit passed a check with no committed reachability floor,
while every generation A sidecar stopped with `ENOENT`.
A missing baseline now fails in both generations.
`write` mode still creates the baseline.

## Deepmerge-ts stays apart

`package/upstream-fork/deepmerge-ts.fuzz` keeps its own gate.
It measures the installed third-party `deepmerge-ts` `dist` file against a version-keyed baseline,
not a workspace package's `src`,
so its answer is a different question.

## Usage

```ts
import {
  runFunctionCoverageGate,
  runLineCoverageGate,
} from '@monochromatic-dev/fuzz-coverage-gate/ts';

await runFunctionCoverageGate({
  subjectPackagePath: 'package/css/core-edit',
  excludedSourcePaths: [],
  argv: process.argv.slice(2),
});

await runLineCoverageGate({
  subjectEntryUrl: import.meta.resolve('@monochromatic-dev/logger-core/ts'),
  summaryTitle: 'module-logger fuzz coverage (runtime src files, V8 line coverage):',
  nonTargetFragments: ['.test.'],
  argv: process.argv.slice(2),
});
```

## Validation

Run package validation from the repository root:

```sh
pants --no-pantsd export-codegen //package/fuzz/coverage-gate:build
pants --no-pantsd export-codegen //package/fuzz/coverage-gate:test.unit
pants --no-pantsd export-codegen //package/fuzz/coverage-gate:lint
```
