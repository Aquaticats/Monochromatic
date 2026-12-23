/**
 The one lowest disk weight, and the Podman options that bound a started container or an image build.

 Repository rule HXR (`AGENTS.md`) starts every container that can exhaust the host with CPU, memory, process and
 disk-weight limits, because a container sits in its own cgroup scope outside the unit of whatever launched it and
 ignores that unit's `IOWeight`.
 The tasks, runners and workflows that start containers used to spell the weight themselves (several copies, one per
 package); they take it from here.

 The weight is left out on a machine whose control groups cannot hold it, so a container still starts with its other
 limits and one line on standard error says why. The inspection is in {@link diskWeightSupportOf}.

 The file imports only Node built-ins, so a `BUILD` script of a package without a `package.json` can import it by
 relative path and node strips its types, as those scripts already import
 `package/test-harness/core-matrix/src/bin/*.ts`.
 */

import type { DiskWeightOptions, } from './disk-weight-options.ts';
import { diskWeightSupportOf, } from './disk-weight-support.ts';

export {
  type DiskWeightOptions,
  type DiskWeightSupport,
} from './disk-weight-options.ts';
export { diskWeightSupportOf, } from './disk-weight-support.ts';
/**
 The x86-64 CPU level that chooses a CachyOS image, shared with the container
 matrix and mvm, exposed here for both.
 */
export {
  type CachyosLevel,
  type CachyosLevelLogger,
  detectCachyosLevel,
  type LevelDetection,
  LoaderUnavailableError,
  readLoaderOutput,
} from './cachyos-level.ts';

/**
 Lowest weight Podman accepts for a container's disk I/O (`podman run --blkio-weight` takes 10 to 1000).

 The container-wide default is 100, so at this weight a started container gets a tenth of the disk time of a default
 sibling when both want it.
 `.github/workflows/pnpr-publish.yml` spells it as a literal for `docker run`, which has no second option, and a test
 in this package reads the workflow and fails when the two differ.
 */
export const LOWEST_DISK_WEIGHT = 10;

/**
 Name of the environment variable that turns the disk weight off.

 GitHub-hosted runners do not delegate the cgroup `io` controller to the user that runs `podman`, so a container started
 with the weight is refused there: run 42447009237 of `.github/workflows/music-player-release.yml` (2026-11-08) failed in
 the jobs `test-alpine-x86_64` and `test-alpine-aarch64` with `crun: opening file 'io.weight' for writing: No such file
 or directory`.
 A workflow whose jobs start containers on such a runner sets this variable to {@link DISK_WEIGHT_OFF}; nothing else
 reads it, and a developer machine never sets it.
 */
export const DISK_WEIGHT_SWITCH = 'CONTAINER_LIMIT_DISK_WEIGHT';

/**
 The only value of {@link DISK_WEIGHT_SWITCH} that turns the weight off; any other value, an empty one included, keeps it.
 */
export const DISK_WEIGHT_OFF = 'off';

/**
 Length of one CFS scheduling period in microseconds, which is also Podman's own default period.
 */
export const CFS_PERIOD_MICROSECONDS = 100_000;

/**
 Line written to standard error when a machine cannot carry the weight, so the container starts without it.
 */
const DISK_WEIGHT_UNAVAILABLE_NOTE =
  'container-limit-core: this machine\'s control groups offer no io.weight disk weight, so containers start without the disk-weight limit; the memory, CPU and process limits stay';

/**
 Bounds of one container.
 */
export type ContainerLimits = {
  /**
   Podman memory size: digits and an optional unit, such as `2g` or `512m`.
   */
  readonly memory: string;
  /**
   CPUs the container may use; fractions allowed.
   */
  readonly cpus: number;
  /**
   Processes (threads count) the container may run.
   */
  readonly pidsLimit: number;
};

/**
 Bounds of one image build: the part of {@link ContainerLimits} that `podman build` accepts.
 */
export type ImageBuildLimits = Pick<ContainerLimits, 'cpus' | 'memory'>;

/**
 Disk-weight options of a started container, in the two forms the two block-layer weight files need.

 `--blkio-weight` sets the cgroup file `io.bfq.weight`, which the BFQ I/O scheduler reads, and leaves `io.weight`
 (which the iocost controller reads) at the default; `--cgroup-conf=io.weight=` sets `io.weight` and leaves
 `io.bfq.weight` at the default.
 Passing both puts whichever file the host's scheduler reads at {@link LOWEST_DISK_WEIGHT}.
 `podman build` has neither option, so image builds are not covered.

 On a machine whose control groups offer no `io.weight`, the machine's other limits stay and the weight is left out,
 with one line on standard error saying so. When the inspection cannot tell, today's two options stay.

 @param environment - where {@link DISK_WEIGHT_SWITCH} is read; the process environment unless a test gives its own

 @param controlGroupRoot - cgroup hierarchy root to inspect; `/sys/fs/cgroup` unless a test gives its own

 @param userId - account that starts the container; the process effective user unless a test gives its own

 @param rootful - whether rootful podman starts the container; derived from the account when absent

 @param stderr - sink the one absence note is written to; standard error unless a test gives its own

 @returns `['--blkio-weight=10', '--cgroup-conf=io.weight=10']`, or no argument when the switch says off or the machine has no disk weight

 @example
 ```ts
 const options = diskWeightArguments();
 ```
 */
export function diskWeightArguments({
  environment = process.env,
  controlGroupRoot,
  userId,
  rootful,
  stderr,
}: DiskWeightOptions = {},): readonly string[] {
  if (environment[DISK_WEIGHT_SWITCH] === DISK_WEIGHT_OFF)
    return [];
  /**
   What the control-group hierarchy says about the disk weight.
   */
  const support = diskWeightSupportOf({
    ...((controlGroupRoot === undefined) ? {} : { controlGroupRoot, }),
    ...((userId === undefined) ? {} : { userId, }),
    ...((rootful === undefined) ? {} : { rootful, }),
  },);
  if (support === 'absent') {
    (stderr ?? process.stderr)
      .write(`${DISK_WEIGHT_UNAVAILABLE_NOTE}\n`,);
    return [];
  }
  return [
    `--blkio-weight=${String(LOWEST_DISK_WEIGHT,)}`,
    `--cgroup-conf=io.weight=${String(LOWEST_DISK_WEIGHT,)}`,
  ];
}

/**
 Every bound of a started container: memory, CPUs, processes and the lowest disk weight.

 @param memory - Podman memory size

 @param cpus - CPUs the container may use

 @param pidsLimit - processes the container may run

 @param environment - where {@link DISK_WEIGHT_SWITCH} is read

 @param controlGroupRoot - cgroup hierarchy root to inspect

 @param userId - account that starts the container

 @param rootful - whether rootful podman starts the container

 @param stderr - sink the one absence note is written to

 @returns the `podman run` or `podman create` options; the weight is left out when {@link DISK_WEIGHT_SWITCH} says off
   or the machine has no disk weight

 @example
 ```ts
 const options = containerLimitArguments({ memory: '2g', cpus: 2, pidsLimit: 512 });
 ```
 */
export function containerLimitArguments({
  memory,
  cpus,
  pidsLimit,
  environment,
  controlGroupRoot,
  userId,
  rootful,
  stderr,
}: ContainerLimits & DiskWeightOptions,): readonly string[] {
  return [
    `--memory=${memory}`,
    `--cpus=${String(cpus,)}`,
    `--pids-limit=${String(pidsLimit,)}`,
    ...diskWeightArguments({
      ...((environment === undefined) ? {} : { environment, }),
      ...((controlGroupRoot === undefined) ? {} : { controlGroupRoot, }),
      ...((userId === undefined) ? {} : { userId, }),
      ...((rootful === undefined) ? {} : { rootful, }),
      ...((stderr === undefined) ? {} : { stderr, }),
    },),
  ];
}

/**
 Bounds of `podman build`, which has no `--cpus`, `--pids-limit` or disk-weight option.

 @param limits - memory and CPUs sized to the build

 @returns memory, the CFS period and the quota derived from the CPUs (rounded, because floating point turns
   `0.1 * 100000` into `10000.000000000002`)

 @example
 ```ts
 const options = imageBuildLimitArguments({ memory: '4g', cpus: 4 });
 ```
 */
export function imageBuildLimitArguments(limits: ImageBuildLimits,): readonly string[] {
  return [
    `--memory=${limits.memory}`,
    `--cpu-period=${String(CFS_PERIOD_MICROSECONDS,)}`,
    `--cpu-quota=${String(Math.round(limits.cpus * CFS_PERIOD_MICROSECONDS,),)}`,
  ];
}
