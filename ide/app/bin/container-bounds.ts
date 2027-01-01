/* oxlint-disable no-restricted-syntax/no-regex -- why-regex: fixed literal format or wording checked against known strings; input-bound: one line or a short completed output; backtracking-safety: linear patterns with no nested quantifiers. */
// The resource bound of the IDE's build and test containers, in one place.
// What: the podman limit arguments, the build environment, and the image build arguments, all derived from one
// CPU count and one memory size.
// Why: the bound used to be copied into BUILD and seventeen inspection scripts, so changing it meant
// editing every copy, and the thread count of the test runner never followed the CPU limit of the container.
// The tasks and scripts import this file (node strips the types); the pure functions are tested in
// container-bounds.test.ts, and no number below is a host measurement.

import {
  availableParallelism,
  totalmem
} from 'node:os';

import {
  diskWeightArguments,
  LOWEST_DISK_WEIGHT
} from '../../../container-limit/core/src/index.ts';

/**
 The VALUE_30 value used by this script.
 */
const VALUE_30 = 30;

// The disk weight and its two options come from the shared package; this file re-exports the arguments for the tasks
// and scripts that import them from here.
export { diskWeightArguments } from '../../../container-limit/core/src/index.ts';

/**
 Share of the host's maximum that a container may use unless the caller says otherwise.
 
 Owner decisions (recorded in doc/handover/slint-ide-0x.md): on 2026-10-18 the containers used 75 percent of the
 host's CPUs and memory; on 2026-10-22, after "Use my system (almost) fully instead of limiting to only a very limited
 subset of it", the owner chose 90 percent. The share is computed from the host at run time; a loaded host lowers it
 with the variables below.
 */
export const hostShare = 0.9;

/**
 Share of the host a container may use when the machine runs nothing else, such as a CI runner.
 */
export const dedicatedHostShare = 1;

/**
 Memory in GiB a container leaves to Podman and the runner on a machine that runs nothing else.
 */
export const ciRunnerMemoryReserveGiB = 4;

/**
 Smallest memory in GiB that the toolchain image and a cargo build work in.
 */
export const minimumMemoryGiB = 2;

/**
 Smallest process limit; a larger CPU count raises it by {@link pidsPerCpu}.
 */
export const minimumPids = 512;

/**
 Processes per CPU when that exceeds {@link minimumPids}: test threads each spawn helpers.
 */
export const pidsPerCpu = 256;

/**
 Open-file limit of every container; it does not scale with the CPU count.
 */
export const defaultOpenFiles = 4_096;

/**
 CFS period in microseconds that `podman build --cpu-quota` is measured against.
 */
export const cpuPeriod = 100_000;

/**
 Lowest weight podman accepts for a container's disk I/O (`podman run --blkio-weight` takes 10 to 1000), from
 `package/container-limit/core`, which holds the one copy.

 Repository rule HXR (AGENTS.md) runs containers that can exhaust the host at the lowest disk weight, because a
 rootless container sits in its own `libpod-<id>.scope` outside the launcher's unit and ignores the launcher's
 `IOWeight`. The default weight is 100, so at this weight a started container gets a tenth of the disk time of a
 default sibling when both want it.
 */
export const lowestDiskWeight: number = LOWEST_DISK_WEIGHT;

/**
 The variables a caller may set; an unset or empty one leaves the computed value.
 */
export const variableNames = {
  cpus: 'IDE_CONTAINER_CPUS',
  memory: 'IDE_CONTAINER_MEMORY',
  pids: 'IDE_CONTAINER_PIDS',
  openFiles: 'IDE_CONTAINER_NOFILE',
  jobs: 'IDE_CONTAINER_JOBS',
  testThreads: 'IDE_CONTAINER_TEST_THREADS',
} as const;

/**
 What a caller sees when a variable is malformed.
 */
export class ContainerBoundError extends Error {
  /**
   The name property.
   */
  override name = 'ContainerBoundError';
}

/**
 Host maximum the default bound is a share of.
 */
export type Host = {
  readonly cpus: number;
  readonly memoryBytes: number
};

/**
 The default CPU count and memory size computed from a host.
 */
export type HostBound = {
  readonly cpus: number;
  readonly memoryGiB: number
};

/**
 Everything a container run needs, as the strings podman and cargo take.
 */
export type ContainerBounds = {
  readonly cpus: string;
  readonly memory: string;
  readonly pids: string;
  readonly openFiles: string;
  readonly jobs: string;
  readonly testThreads: string;
  /**
   Arguments of `podman run` that bound the container, in the order the tasks always passed them, then the lowest
   disk weight ({@link diskWeightArguments}).
   */
  readonly limitArguments: readonly string[];
  /**
   `--env` pairs for cargo and the test runner, sized to the CPU limit.
   */
  readonly environmentArguments: readonly string[];
  /**
   Arguments of `podman build` that bound the image build to the same CPU and memory.
   */
  readonly imageBuildArguments: readonly string[];
  /**
   One line naming the values, for task output.
   */
  readonly summary: string;
};

/**
 The host this process runs on.
 
 @returns The currentHost result.
 
 @internal
 */
export function currentHost(): Host {
  return {
    cpus: availableParallelism(),
    memoryBytes: totalmem()
  };
}

/* oxlint-disable no-restricted-syntax/no-nullish-union -- Mirrors NodeJS.ProcessEnv, whose index values are string | undefined. */
/**
 Whether the environment is a machine that runs nothing else, where a shared desktop's share is wrong.
 
 @param environment - The caller's variables.
 
 @returns Whether the whole host may be used.
 
 @internal
 */
export function dedicatedHost(environment: Readonly<Record<string, string | undefined>>): boolean {
  return (environment.GITHUB_ACTIONS === 'true') || (environment.CI === 'true');
}
/* oxlint-enable no-restricted-syntax/no-nullish-union */

/**
 CPU count and memory size that are a share of a host, rounded down.
 
 @returns At least one CPU and {@link minimumMemoryGiB} GiB, so a small host still gets a working container.
 
 @param host - Maximum CPU count and memory of the machine.
 
 @param share - Share of the host the machine may use.
 
 @internal
 */
function boundOf({
  host,
  share,
}: {
  readonly host: Host;
  readonly share: number;
}): HostBound {
  return {
    cpus: Math.max(
      1,
      Math.floor(share * host.cpus)
    ),
    memoryGiB: Math.max(
      minimumMemoryGiB,
      Math.floor((share * host.memoryBytes) / (2
        ** VALUE_30))
    ),
  };
}

/**
 CPU count and memory size that are {@link hostShare} of a host, rounded down.
 
 
 @returns At least one CPU and {@link minimumMemoryGiB} GiB, so a small host still gets a working container.
 
 @param host - Maximum CPU count and memory of the machine.
 
 @internal
 */
export function hostBound(host: Host): HostBound {
  return boundOf({
    host,
    share: hostShare,
  });
}

/**
 CPU count and memory size a container may use on a CI runner, leaving room for Podman and the runner.

 @returns Every processor and the host's memory less {@link ciRunnerMemoryReserveGiB} GiB, at least
 {@link minimumMemoryGiB}.

 @param host - Maximum CPU count and memory of the machine.

 @internal
 */
export function ciRunnerBound(host: Host): HostBound {
  return {
    cpus: Math.max(
      1,
      Math.floor(host.cpus)
    ),
    memoryGiB: Math.max(
      minimumMemoryGiB,
      Math.floor(host.memoryBytes / (2
        ** VALUE_30)) - ciRunnerMemoryReserveGiB
    ),
  };
}

/**
 Process limit for a CPU count: the floor, or {@link pidsPerCpu} per CPU when that is more.
 
@param cpus - The cpus argument.
 
 @returns The pidsFor result.
 
 @internal
 */
export function pidsFor(cpus: number): number {
  return Math.max(
    minimumPids,
    Math.floor(cpus) * pidsPerCpu
  );
}

/**
 The whole number value.
 */
const wholeNumber = /^[1-9][0-9]{0,8}$/u;
/**
 The cpu form value.
 */
const cpuForm = /^(?:[1-9][0-9]{0,3}|0)(?:\.[0-9]{1,2})?$/u;
/**
 The memory form value.
 */
const memoryForm = /^[1-9][0-9]{0,8}[kmgKMG]$/u;
/**
 Sentinel returned when a variable is unset or empty.
 A unique symbol; callers narrow with `=== UNSET_VARIABLE`.
 */
const UNSET_VARIABLE: unique symbol = Symbol('container bound variable is unset');

/**
 Value of a variable, or undefined when it is unset or empty.
 
 @throws When the value does not match the accepted form.
 
 @returns The readVariable result.
 */
function readVariable({
  environment,
  name,
  form,
  accepted
}: {
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors NodeJS.ProcessEnv, whose index values are string | undefined.
  readonly environment: Readonly<Record<string, string | undefined>>;
  readonly name: string;
  readonly form: RegExp;
  readonly accepted: string;
}): string | typeof UNSET_VARIABLE {
  /**
   The value value.
   */
  const value = environment[name];
  if ((value === undefined) || (value === '')) {
    return UNSET_VARIABLE;
  }
  if (!form.test(value)) {
    throw new ContainerBoundError(`${name} is "${value}", which is not accepted. Use ${accepted}, or leave it unset.`);
  }
  return value;
}

/**
 Bound of one container run.
 
 Unset variables take the computed share of the host. CARGO_BUILD_JOBS and NEXTEST_TEST_THREADS follow the CPU
 limit (whole CPUs, at least one), because inside the container `nproc` and the runner's default report the host's
 CPUs, not the quota the cgroup really gives.
 
 
 @returns The strings to pass on, plus a one-line summary.
 
 @throws When a variable is set to something malformed; the message names the variable and the
 accepted form.
 
 @param options - `environment` holds the caller's variables, `host` the machine the default is computed from,
 `controlGroupRoot` where the disk weight is looked for.
 
 @internal
 */
export function containerBounds(
  options: {
    // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors NodeJS.ProcessEnv, whose index values are string | undefined.
    readonly environment?: Readonly<Record<string, string | undefined>>;
    readonly host?: Host
    readonly controlGroupRoot?: string
  } = {},
): ContainerBounds {
  /**
   The anonymous value.
   */
  const {
    environment = process.env,
    host = currentHost(),
    controlGroupRoot
  } = options;
  /**
   The share value.
   */
  const share = boundOf({
    host,
    share: dedicatedHost(environment) ? dedicatedHostShare : hostShare,
  });
  /**
   The cpus value.
   */
  const cpusValue = readVariable({
    environment,
    name: variableNames.cpus,
    form: cpuForm,
    accepted: 'a positive number of CPUs with at most two decimals, such as 4 or 1.5',
  });
  /**
   The cpus value.
   */
  const cpus = cpusValue === UNSET_VARIABLE ? String(share.cpus) : cpusValue;
  if (!(Number(cpus) > 0)) {
    throw new ContainerBoundError(`${variableNames.cpus} is "${cpus}", which is not accepted. Use a number above zero, or leave it unset.`);
  }
  /**
   The memory value.
   */
  const memoryValue = readVariable({
    environment,
    name: variableNames.memory,
    form: memoryForm,
    accepted: 'a whole number with the unit k, m, or g, such as 512m or 8g',
  });
  /**
   The memory value.
   */
  const memory = memoryValue === UNSET_VARIABLE ? `${share.memoryGiB}g` : memoryValue;
  /**
   The whole cpus value.
   */
  const wholeCpus = Math.max(
    1,
    Math.floor(Number(cpus))
  );
  /**
   The count function.
  
   @returns The count result.
   */
  function count({
    name,
    fallback
  }: {
    readonly name: string;
    readonly fallback: number
  }): string {
    /**
     The configured value.
     */
    const value = readVariable({
      environment,
      name,
      form: wholeNumber,
      accepted: 'a positive whole number',
    });
    return value === UNSET_VARIABLE ? String(fallback) : value;
  }
  /**
   The pids value.
   */
  const pids = count({
    name: variableNames.pids,
    fallback: pidsFor(wholeCpus)
  });
  /**
   The open files value.
   */
  const openFiles = count({
    name: variableNames.openFiles,
    fallback: defaultOpenFiles
  });
  /**
   The jobs value.
   */
  const jobs = count({
    name: variableNames.jobs,
    fallback: wholeCpus
  });
  /**
   The test threads value.
   */
  const testThreads = count({
    name: variableNames.testThreads,
    fallback: wholeCpus
  });
  return {
    cpus,
    memory,
    pids,
    openFiles,
    jobs,
    testThreads,
    limitArguments: [
      `--memory=${memory}`,
      `--cpus=${cpus}`,
      `--pids-limit=${pids}`,
      '--ulimit',
      `nofile=${openFiles}:${openFiles}`,
      ...diskWeightArguments({
        environment,
        ...((controlGroupRoot === undefined) ? {} : { controlGroupRoot })
      })
    ],
    environmentArguments: [
      '--env',
      `CARGO_BUILD_JOBS=${jobs}`,
      '--env',
      `NEXTEST_TEST_THREADS=${testThreads}`
    ],
    imageBuildArguments: [
      `--memory=${memory}`,
      `--cpu-period=${cpuPeriod}`,
      `--cpu-quota=${Math.round(Number(cpus) * cpuPeriod)}`
    ],
    summary: `Container bound: ${cpus} CPUs, ${memory} memory, ${pids} processes, ${openFiles} open files, ${jobs} cargo jobs, ${testThreads} test threads`,
  };
}
/* oxlint-enable no-restricted-syntax/no-regex */
