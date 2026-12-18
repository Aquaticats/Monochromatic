// sampled record shapes for inspect-idle-cost.
/**
 One sample of the idle IDE over the interval. `rejected` names why the interval cannot be used:
 the IDE logs every safety reread, so a silence longer than one sweep plus a second means the IDE or
 the whole host stood still for part of the interval, and its counts would understate the cost.
 */
export type IdleSample = {
  readonly inotify_watches: number;
  readonly cpu_ms_per_s: number;
  readonly read_calls_per_s: number;
  readonly read_bytes_per_s: number;
  readonly listings_per_s: number;
  readonly directories_listed: number;
  readonly sweeps_started: number;
  readonly sweep_gap_median_s?: number;
  readonly longest_silence_s: number;
  readonly log_lines_per_s: number;
  readonly log_bytes_per_s: number;
  readonly host_load: number;
  readonly pressure_before: Readonly<Record<string, number>>;
  readonly pressure_after: Readonly<Record<string, number>>;
  readonly rejected?: string;
};

/**
 One measured row of the results file: a sample, or the system call counts of the strace run.
 */
export type IdleRow = {
  readonly sweep_s: number;
  readonly folders: number;
  readonly run: number | string;
  readonly attempt?: number;
  readonly forced_close?: boolean;
  readonly calls_per_s?: Readonly<Record<string, number>>;
  readonly inotify_watches?: number;
  readonly cpu_ms_per_s?: number;
  readonly read_calls_per_s?: number;
  readonly read_bytes_per_s?: number;
  readonly listings_per_s?: number;
  readonly directories_listed?: number;
  readonly sweeps_started?: number;
  readonly sweep_gap_median_s?: number;
  readonly longest_silence_s?: number;
  readonly log_lines_per_s?: number;
  readonly log_bytes_per_s?: number;
  readonly host_load?: number;
  readonly pressure_before?: Readonly<Record<string, number>>;
  readonly pressure_after?: Readonly<Record<string, number>>;
  readonly rejected?: string;
};
/**
 The number of measurement attempts per variant.
 */
export const ATTEMPTS = 4;
/**
 The collection of recorded idle-cost rows.
 */
export const results: IdleRow[] = [];
