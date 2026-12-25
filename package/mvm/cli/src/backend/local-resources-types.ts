/**
 Constants, types and reading builders of the local resource probe.

 @module
 */

import type { ToolCommand, } from '../libvirt-tools.ts';

//region Constants

/**
 The `LXO` threshold for what is in use, in percent: a resource at or above it
 sends the work away.

 The value is the one rule `LXO` in `AGENTS.md` states, and it is a named
 constant so no call site writes a literal of its own.
 */
export const LXO_THRESHOLD_PERCENT = 50;

/**
 The `LXO` line for what a job would take, in percent: a job whose processors or
 memory, added to what is in use, would pass it goes elsewhere.

 A job names no share of disk busy and no GPU beforehand, so those two are left
 to {@link LXO_THRESHOLD_PERCENT}, without a guessed figure. Swap is nothing a
 job asks for. Disk space is left there too: a guest's disk is a thin image, so
 its size is what the guest may write and not what creating it takes, and a
 container is given no disk size at all.
 */
export const LXO_JOB_THRESHOLD_PERCENT = 75;

/**
 Milliseconds between the two `/proc/stat` reads the CPU reading uses.
 */
export const CPU_SAMPLE_INTERVAL_MS = 250;

/**
 Milliseconds between the two `/proc/diskstats` reads the disk busy share uses.

 Measured on a loaded computer, the share jumped between consecutive samples
 about as much at this interval as at 1 s and 3 s, and it is read beside the
 processor's sample, so it adds no time of its own.
 */
export const DISK_BUSY_SAMPLE_INTERVAL_MS = 250;

/**
 Path of the KVM device a usable local hypervisor needs.
 */
export const KVM_DEVICE_PATH = '/dev/kvm';

//endregion Constants

//region Types

/**
 Whether a resource reading carries a usable number.
 */
export type ResourceStatus = 'absent' | 'measured' | 'skipped' | 'unknown';

/**
 One resource reading of the local probe.
 */
export type ResourceReading = {
  /**
   Name of the resource, such as `cpu`, `memory` or `disk-worktree`.
   */
  readonly resource: string;
  /**
   Whether this resource was measured, absent, skipped or unreadable.
   */
  readonly status: ResourceStatus;
  /**
   Source file or program this reading came from.
   */
  readonly source: string;
  /**
   Used amount in the source's own units, when measured.
   */
  readonly used?: number;
  /**
   Total amount in the source's own units, when measured.
   */
  readonly total?: number;
  /**
   Used over total, when measured.
   */
  readonly fraction?: number;
  /**
   Whether this reading is at or above the `LXO` threshold.
   */
  readonly atOrAboveThreshold: boolean;
  /**
   Why a reading is absent, unknown or skipped, when it is.
   */
  readonly detail?: string;
  /**
   Processors of this computer, on the processor's reading, which turns the
   number a job asks for into a share.
   */
  readonly processors?: number;
};

/**
 The answer of the optional GPU query.
 */
export type GpuProbeAnswer =
  | { readonly kind: 'absent'; }
    | {
      readonly kind: 'failed';
      readonly reason: string
    }
    | {
      readonly kind: 'measured';
      readonly text: string
    };

/**
 The sources one local resource probe reads, injectable for tests.
 */
export type LocalResourceSources = {
  readonly platform?: NodeJS.Platform;
  readonly readText: (path: string,) => Promise<string>;
  readonly statfs: (path: string,) => Promise<{
    readonly bsize: number;
    readonly blocks: number;
    readonly bfree: number;
    readonly bavail: number;
  }>;
  readonly gpu: () => Promise<GpuProbeAnswer>;
  readonly wait: (milliseconds: number,) => Promise<void>;
  readonly dataDir?: string;
  readonly worktreeDir?: string;
  readonly cpuSampleIntervalMs?: number;
  /**
   Names in a folder of `/sys`.
   */
  readonly listDirectory: (path: string,) => Promise<readonly string[]>;
  /**
   A path with every link in it followed.
   */
  readonly resolvePath: (path: string,) => Promise<string>;
  /**
   Milliseconds of a clock that only moves forward.
   */
  readonly now: () => number;
  readonly diskBusySampleIntervalMs?: number;
};

/**
 What one local resource probe answered.
 */
export type LocalResourceProbe = {
  readonly readings: readonly ResourceReading[];
  readonly atOrAboveThreshold: boolean;
  readonly thresholdResource?: ResourceReading;
};

/**
 What the local toolchain check answered.
 */
export type LocalToolchainCheck = {
  readonly usable: boolean;
  readonly platform: NodeJS.Platform;
  readonly kvm: boolean;
  readonly virsh: boolean;
  readonly qemuImg: boolean;
  readonly reason: string;
};

/**
 Sources the local toolchain check reads, injectable for tests.
 */
export type LocalToolchainSources = {
  readonly platform?: NodeJS.Platform;
  readonly kvmUsable: () => Promise<boolean>;
  readonly tools: () => Promise<{
    readonly virsh: ToolCommand;
    readonly qemuImg: ToolCommand;
  }>;
  readonly executableExists: (command: ToolCommand,) => Promise<boolean>;
};

//endregion Types

//region Reading builders

/**
 Builds a measured reading with the `LXO` threshold comparison.

 @param resource - resource name

 @param source - source file or program

 @param used - used amount

 @param total - total amount

 @returns the reading

 @example
 ```ts
 measuredReading({ resource: 'memory', source: '/proc/meminfo', total: 100, used: LXO_THRESHOLD_PERCENT });
 ```
 */
export function measuredReading({
  resource,
  source,
  total,
  used,
}: {
  readonly resource: string;
  readonly source: string;
  readonly total: number;
  readonly used: number;
},): ResourceReading {
  return {
    atOrAboveThreshold: (used * 100) >= (LXO_THRESHOLD_PERCENT * total),
    fraction: used / total,
    resource,
    source,
    status: 'measured',
    total,
    used,
  };
}

/**
 Builds a reading that carries no number.

 @param resource - resource name

 @param source - source file or program

 @param status - why no number was read

 @param detail - sentence naming the reason

 @returns the reading

 @example
 ```ts
 nonMeasuredReading({ detail: 'ENOENT', resource: 'cpu', source: '/proc/stat', status: 'absent' });
 ```
 */
export function nonMeasuredReading({
  detail,
  resource,
  source,
  status,
}: {
  readonly detail: string;
  readonly resource: string;
  readonly source: string;
  readonly status: 'absent' | 'skipped' | 'unknown';
},): ResourceReading {
  return {
    atOrAboveThreshold: false,
    detail,
    resource,
    source,
    status,
  };
}

/**
 Tells an absent file or program apart from one that could not be read.

 @param error - caught value

 @returns `absent` for a missing path, `unknown` otherwise

 @example
 ```ts
 statusOfReadError(error); // 'absent' or 'unknown'
 ```
 */
export function statusOfReadError(error: unknown,): 'absent' | 'unknown' {
  if (Error.isError(error,) && ('code' in error)
    && (error.code === 'ENOENT'))
    return 'absent';
  return 'unknown';
}

/**
 Parses a non-empty decimal integer, or a sentinel when the text is not one.

 @param raw - text to parse

 @returns the number, or the absent sentinel

 @example
 ```ts
 parseNumber('42'); // 42
 ```
 */
export function parseNumber(raw: string,): number | typeof NOT_A_NUMBER {
  /**
   Trimmed text.
   */
  const text = raw.trim();
  if (text === '')
    return NOT_A_NUMBER;
  for (const c of text) {
    if ((c < '0') || (c > '9'))
      return NOT_A_NUMBER;
  }
  /**
   Parsed number.
   */
  const value = Number(text,);
  return Number.isSafeInteger(value,) ? value : NOT_A_NUMBER;
}

/**
 Sentinel returned when a text holds no decimal number.
 */
export const NOT_A_NUMBER: unique symbol = Symbol('returned when text holds no decimal number');

//endregion Reading builders
