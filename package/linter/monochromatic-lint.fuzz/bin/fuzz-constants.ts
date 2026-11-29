/**
 Fixed names, bounds and the error class of the fuzz campaign containers.
 */
import { join } from 'node:path';

import { diskWeightArguments } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';

/**
 Preserve the failed verification boundary rather than masking it with a later copy error.
 */
export class FuzzVerificationError extends Error {
  /**
   Stable class name that tells a failed fuzz step apart from an unrelated error in a log.
   */
  override name = 'FuzzVerificationError';
}

/**
 Scratch lives inside the package's gitignored node_modules/.monochromatic, never the system temporary directory,
 whose backing device is unknowable.
 */
export const scratchBase: string = join(
  import.meta.dirname,
  '..',
  'node_modules',
  '.monochromatic',
  'monochromatic-lint-fuzz',
);

/**
 Concurrent worktrees and agents set MONOCHROMATIC_LINT_IMAGE_TAG so one campaign never runs another's image.
 */
const imageTag = process.env
  .MONOCHROMATIC_LINT_IMAGE_TAG
  ?? 'development';

/**
 Instrumented build image: package inputs, vendored dependencies and cargo-fuzz.
 */
export const buildImage: string = `localhost/monochromatic-lint-fuzz-build:${imageTag}`;

/**
 Mount-free run image: instrumented binaries, seeds and dictionary only.
 */
export const runImage: string = `localhost/monochromatic-lint-fuzz-run:${imageTag}`;

/**
 Container bounds every campaign container uses: no network, 2 GiB, 2 CPUs and the lowest disk weight the repository
 sets, so a fuzz run can never reach the host's network or crowd the disk.
 */
export const limits: readonly string[] = [
  '--init',
  '--network=none',
  '--memory=2g',
  '--cpus=2',
  '--pids-limit=128',
  ...diskWeightArguments(),
];

/**
 The fuzz targets the campaign builds and runs.
 */
export const targets: readonly string[] = [
  'merge_values',
  'configuration',
  'rust_style',
  'rust_explicit_types',
  'markdown',
  'orchestration',
];

/**
 The memory and CPU bound of one campaign image build; `podman build` has no process or disk-weight option.
 */
const buildImageLimits: readonly string[] = [
  '--memory=2g',
  '--cpu-period=100000',
  '--cpu-quota=200000',
];

/**
 Arguments of `podman build` for the instrumented build image, which is the campaign's one step that needs the network:
 the resolver's CachyOS image carries no compiler, and the instrumented build links with one.
 */
export const buildImageBuildBounds: readonly string[] = [
  '--pull=never',
  ...buildImageLimits,
];

/**
 Arguments of `podman build` for the mount-free run image, which copies binaries onto the base tag the campaign already
 pulled and needs nothing from the network.
 */
export const runImageBuildBounds: readonly string[] = [
  '--network=none',
  '--http-proxy=false',
  '--pull=never',
  ...buildImageLimits,
];
