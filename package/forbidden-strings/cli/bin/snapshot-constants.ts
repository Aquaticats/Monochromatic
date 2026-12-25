/**
 Fixed names, paths and bounds of the scanner's source snapshots.
 */
import { resolve } from 'node:path';

import { containerLimitArguments } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';

/**
 Repository-relative directory of the scanner inside the image.
 */
export const scanner = 'package/forbidden-strings/cli';

/**
 Container bounds every verification run uses: memory, CPUs, processes, descriptors and the lowest disk weight (repository
 rule HXR in `AGENTS.md`: a rootless container sits outside the launcher's unit and ignores the launcher's `IOWeight`).
 The bounds and weight come from `containerLimitArguments` in `@monochromatic-dev/mutation-test-cli-cargo-mutants`, whose
 weight is the one `@monochromatic-dev/container-limit-core` owns.
 */
export const containerBounds = {
  memory: '2g',
  cpus: 2,
  pidsLimit: 128,
} as const;

export const limits: readonly string[] = [
  '--init',
  '--network=none',
  ...containerLimitArguments(containerBounds),
  '--ulimit',
  'nofile=4096:4096',
];

/**
 Directory of the scanner package, which holds this script's `bin`.
 */
export const scannerDirectory: string = resolve(
  import.meta.dirname,
  '..',
);

/**
 Root of the repository.
 */
export const repository: string = resolve(
  scannerDirectory,
  '../../..',
);
