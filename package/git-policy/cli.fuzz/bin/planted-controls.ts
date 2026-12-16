#!/usr/bin/env node
/**
 Positive controls for the fuzz invariants.
 Plants one defect at a time in a disposable copy of the subject and requires the generator controls,
 which call the same invariant functions as the fuzz targets, to fail.
 The worktree is only read; every edit and build happens under the operating system's temporary directory.
 */
import {
  mkdir,
  mkdtemp,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import {
  NativeVerificationError,
} from '../../cli/bin/native-verification-process.ts';
import {
  copySnapshotEntries,
  wrapperSnapshotEntries,
} from '../../cli/bin/native-wrapper-snapshot.ts';
import {
  controls,
  observations,
  type PlantObservation,
} from './planted-controls-observations.ts';

// Scratch lives inside the package's gitignored node_modules/.monochromatic, never the system temporary directory,
// whose backing device is unknowable.
/**
 Parent of every scratch directory this script creates.
 */
const scratchBase = join(
  import.meta.dirname,
  '..',
  'node_modules',
  '.monochromatic',
  'git-policy-fuzz'
);
await mkdir(
  scratchBase,
  { recursive: true }
);

/**
 Repository-relative inputs of this package itself; the subject and the crates it links come from the list every container
 snapshot of the wrapper shares.
 */
const ownInputs = [
  'package/git-policy/cli.fuzz/Cargo.toml',
  'package/git-policy/cli.fuzz/Cargo.lock',
  'package/git-policy/cli.fuzz/src',
  'package/git-policy/cli.fuzz/fuzz_targets',
  // The corpus `controls::tests::every_seed_spells_its_scenario` reads back through `CARGO_MANIFEST_DIR`, without which
  // every seed of the copy answers "unreadable" and the baseline controls fail before any plant runs (measured
  // 2026-11-29; the control landed in `ef06047c8a` and this list never named the folder).
  'package/git-policy/cli.fuzz/seed',
];

// Copy the inputs, prove the unplanted controls pass, then require every plant to fail a control.
/**
 The repository root, which the inputs are copied from.
 */
const repository = resolve(
  import.meta.dirname,
  '../../../..',
);
/**
 The disposable copy of the repository inputs that every plant edits.
 */
await using root = await mkdtempDisposable(join(
  scratchBase,
  'cli-git-fuzz-planted-',
));
/**
 Directory under the package's `target/` that keeps the evidence of every run.
 */
const evidenceRoot = join(
  process.cwd(),
  'target',
  'verification',
);
await mkdir(
  evidenceRoot,
  { recursive: true },
);
/**
 Evidence directory of this run.
 */
const evidence = await mkdtemp(join(
  evidenceRoot,
  'planted-',
));
await copySnapshotEntries({
  context: root.path,
  entries: [
    ...wrapperSnapshotEntries({ context: root.path }),
    ...ownInputs.map(function ownEntry(input) {
      return {
        from: join(
          repository,
          input,
        ),
        to: join(
          root.path,
          input,
        ),
      };
    }),
  ],
});
/**
 The controls on the unplanted copy, which must pass for a plant's failure to mean anything.
 */
const baseline = await controls({ root: root.path });
if ((baseline.status !== 0) || (baseline.passed === 0)) {
  await writeFile(
    join(
      evidence,
      'baseline.log',
    ),
    baseline.output,
  );
  throw new NativeVerificationError(`Unplanted generator controls did not pass; inspect ${evidence}.`);
}
console.log(`Unplanted controls: ${baseline.passed} passed`);
/**
 One observation per planted defect.
 */
const results: PlantObservation[] = [];
for await (const result of observations({
  root: root.path,
  evidence,
}))
  results.push(result);
await writeFile(
  join(
    evidence,
    'results.json',
  ),
  `${JSON.stringify(
    {
      baselinePassed: baseline.passed,
      results,
    },
    null,
    2,
  )}\n`,
);
console.log(`Planted-control evidence: ${evidence}`);
/**
 Defects that no control noticed.
 */
const unnoticed = results.filter(function isUnnoticed(result) {
  return !result.noticed;
});
if (unnoticed.length > 0) {
  throw new NativeVerificationError(`Planted defects were not noticed: ${unnoticed.map(function nameOf(result) {
    return result.name;
  })
    .join('; ')}.`);
}
