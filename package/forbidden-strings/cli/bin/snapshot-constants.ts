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
 Memory, CPUs and process count every verification run uses: 2 GiB, 2 CPUs and 128 processes.
 */
export const containerBounds = {
  memory: '2g',
  cpus: 2,
  pidsLimit: 128,
} as const;

/**
 Container options every verification run uses: init, no network, the bounds of `containerBounds` with the lowest disk
 weight from `containerLimitArguments` in `@monochromatic-dev/mutation-test-cli-cargo-mutants` (repository rule HXR in
 `AGENTS.md`: a rootless container sits outside the launcher's unit and ignores the launcher's `IOWeight`), and a file
 descriptor limit.
 */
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
