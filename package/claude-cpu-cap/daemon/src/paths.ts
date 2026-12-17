import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  ABSENT,
  DEFAULT_BOOST_OFF_MHZ,
  DEFAULT_BURST_STEP_WATTS,
  DEFAULT_THERMAL_TARGET_CELSIUS,
} from './constants.ts';
import type {
  Limits,
  Paths,
  SessionLimits,
} from './types.ts';

/**
 Fallback user id when the platform has no `getuid`; paths then point at the common first user.
 */
export const FALLBACK_UID = 1_000;

/**
 Raised when a `CPU_WATCH_LIMIT_*` override is set to text that is not a finite number.
 */
export class LimitOverrideError extends Error {
  /**
   Creates one invalid limit override error.

   @param variable - environment variable name

   @param value - the text it held

   @example
   ```ts
   new LimitOverrideError('CPU_WATCH_LIMIT_LAG', '25O',);
   ```
   */
  public constructor(
    variable: string,
    value: string,
  ) {
    super(`${variable} is ${JSON.stringify(value,)}: it must be a finite number`,);
    this.name = 'LimitOverrideError';
  }
}

/**
 Reads a numeric `CPU_WATCH_LIMIT_<name>` override from the environment, rejecting text that is not a finite number.

 
 @param env - environment to read
 
 @param name - suffix after `CPU_WATCH_LIMIT_`
 
 @param fallback - value used when the variable is unset

 @returns the override, or the fallback when unset

 @throws LimitOverrideError when the variable is set to blank or non-numeric text

 @example
 ```ts
 limitFromEnv({ env: { CPU_WATCH_LIMIT_LAG: '100', }, name: 'LAG', fallback: 250, },); // 100
 ```
 */
export function limitFromEnv({
  env,
  name,
  fallback,
}: Readonly<{
  env: Readonly<NodeJS.ProcessEnv>;
  name: string;
  fallback: number;
}>,): number {
  /**
   Variable name read from the environment.
   */
  const variable = `CPU_WATCH_LIMIT_${name}`;
  /**
   Raw override text, undefined when the variable is unset.
   */
  const raw = env[variable];
  if (raw === undefined) return fallback;
  /**
   Number parsed from the override text.
   */
  const value = Number(raw,);
  if ((raw.trim() === ABSENT) || (!Number.isFinite(value,))) {
    throw new LimitOverrideError(
      variable,
      raw,
    );
  }
  return value;
}

/**
 Builds the alert limits; each metric is bad at or above its limit.
 The throttle limit of 300 MHz sits above everything seen while the chip regulated at 95 degrees for 8 minutes at 133 W
 (125 samples: shortfall median 83, p99 221, max 255); 100 flapped on that normal regulation (2026-10-13).

 @param env - environment with optional `CPU_WATCH_LIMIT_*` overrides

 @returns limits per metric

 @example
 ```ts
 resolveLimits({},)['scheduler-lag-ms']; // 250
 ```
 */
export function resolveLimits(env: Readonly<NodeJS.ProcessEnv>,): Limits {
  return {
    'cpu-pressure-some-avg10': limitFromEnv({
      env,
      name: 'CPU_SOME',
      fallback: 40,
    },),
    'memory-pressure-some-avg10': limitFromEnv({
      env,
      name: 'MEMORY_SOME',
      fallback: 10,
    },),
    'cpu-thermal-throttle-mhz': limitFromEnv({
      env,
      name: 'THROTTLE_MHZ',
      fallback: 300,
    },),
    'scheduler-lag-ms': limitFromEnv({
      env,
      name: 'LAG',
      fallback: 250,
    },),
  };
}

/**
 Builds the limits of the session watch and of the host's memory, each bad at or above its value.

 Every value stands beside the measurement or the record that set it (rule `LQM` of `AGENTS.md`).

 - `processes` 600: the most descendants one session held in a measurement of four sessions over 464 samples at 1 s
   (2026-12-02T22:59:15-05:00 to 23:08:16-05:00) was 15, and the tool cgroup `claude-code-bash` reported a `pids.peak` of 612
   for every session together since it was made (read 2026-12-03T01:47:51-05:00).
 - `residentMib` 8192: the same measurement's largest summed resident memory of one session's descendants was 253 MiB, and the
   tool cgroup's `memory.peak` read 3,622,117,376 bytes (3.4 GiB) (read 2026-12-03T01:47:51-05:00).
   The pile of 2026-12-02 was about 34 GiB for each of four sessions if every run of 850 MiB had stayed resident, and most of its
   101 GiB was swap, so resident memory under-reads that pile.
 - `hookRunAgeSeconds` 30: no hook run lived longer than the 50 ms poll of a 150 s watch of four sessions
   (2026-12-02T23:01:21-05:00 to 23:03:51-05:00), the slowest run of the incident took 0.65 s on a quiet host, and the pile lived
   minutes (`doc/troubleshooting/claude-code-cost-dismissal-hook-read-its-whole-log-and-filled-host-memory.md`).
 - `memoryTakenPercent` 85: of the 61.7 GiB this host has, the measurement above saw at most 52.9 percent taken (29.7 GiB of room),
   and during the guest stall of 2026-11-30T05:50:15-05:00 `MemAvailable` moved between 4.0 GB and 9.8 GB, which is 84 to 93.5
   percent taken (`doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md`, "After the limit was raised").

 @param env - environment with optional `CPU_WATCH_LIMIT_*` overrides

 @returns limits of the session watch and of the host's memory

 @example
 ```ts
 resolveSessionLimits({},).hookRunAgeSeconds; // 30
 ```
 */
export function resolveSessionLimits(env: Readonly<NodeJS.ProcessEnv>,): SessionLimits {
  return {
    processes: limitFromEnv({
      env,
      name: 'SESSION_PROCESSES',
      fallback: 600,
    },),
    residentMib: limitFromEnv({
      env,
      name: 'SESSION_RESIDENT_MIB',
      fallback: 8_192,
    },),
    hookRunAgeSeconds: limitFromEnv({
      env,
      name: 'SESSION_HOOK_RUN_AGE_S',
      fallback: 30,
    },),
    memoryTakenPercent: limitFromEnv({
      env,
      name: 'MEMORY_TAKEN_PERCENT',
      fallback: 85,
    },),
  };
}

/**
 Reads the thermal target, the boost-off clock and the burst step from the environment.

 @param env - environment with optional `CPU_WATCH_LIMIT_*` overrides

 @returns the three tuning values

 @example
 ```ts
 resolveThermalTuning({},).thermalTargetCelsius; // 95
 ```
 */
export function resolveThermalTuning(env: Readonly<NodeJS.ProcessEnv>,): Readonly<{
  thermalTargetCelsius: number;
  boostOffMhz: number;
  burstStepWatts: number;
}> {
  return {
    thermalTargetCelsius: limitFromEnv({
      env,
      name: 'TEMP',
      fallback: DEFAULT_THERMAL_TARGET_CELSIUS,
    },),
    boostOffMhz: limitFromEnv({
      env,
      name: 'BOOST_OFF_MHZ',
      fallback: DEFAULT_BOOST_OFF_MHZ,
    },),
    burstStepWatts: limitFromEnv({
      env,
      name: 'BURST_STEP_W',
      fallback: DEFAULT_BURST_STEP_WATTS,
    },),
  };
}

/**
 Resolves every path the watcher touches; each `CPU_WATCH_*_FILE`, `_DIR` or `_ROOT` variable overrides one,
 which is how tests point the watcher at fixtures instead of the real cgroup and sample log.

 
 @param env - environment with optional path overrides
 
 @param uid - numeric user id, used in the cgroup path
 
 @param home - home directory, used for the config and sample locations

 The claims folder sits under `XDG_RUNTIME_DIR` when that variable names a
 folder, which keeps it in memory and empty after a restart, and falls back to
 `~/.local/state/monochromatic/hook-run-claims` only when the variable is unset
 or empty, matching the hook runtime that writes the claims.

 @returns all paths

 @example
 ```ts
 resolvePaths({ env: {}, uid: 1000, home: '/home/user', },).capFile; // '/home/user/.config/claude-cpu-cap/threads'
 ```
 */
export function resolvePaths({
  env,
  uid,
  home = homedir(),
}: Readonly<{
  env: Readonly<NodeJS.ProcessEnv>;
  uid: number;
  home?: string;
}>,): Paths {
  return {
    capFile: env.CPU_WATCH_CAP_FILE ?? join(
      home,
      '.config',
      'claude-cpu-cap',
      'threads',
    ),
    cgroupFile: env.CPU_WATCH_CGROUP_FILE
      ?? `/sys/fs/cgroup/user.slice/user-${uid}.slice/user@${uid}.service/app.slice/claude-code-bash/cpu.max`,
    ioWeightFile: env.CPU_WATCH_IO_WEIGHT_FILE
      ?? `/sys/fs/cgroup/user.slice/user-${uid}.slice/user@${uid}.service/app.slice/claude-code-bash/io.weight`,
    ioBfqWeightFile: env.CPU_WATCH_IO_BFQ_WEIGHT_FILE
      ?? `/sys/fs/cgroup/user.slice/user-${uid}.slice/user@${uid}.service/app.slice/claude-code-bash/io.bfq.weight`,
    hwmonRoot: env.CPU_WATCH_HWMON_ROOT ?? '/sys/class/hwmon',
    procRoot: env.CPU_WATCH_PROC_ROOT ?? '/proc',
    sampleDir: env.CPU_WATCH_SAMPLE_DIR ?? join(
      home,
      '.local',
      'share',
      'claude-cpu-cap',
      'samples',
    ),
    hookClaimsDir: env.CPU_WATCH_HOOK_CLAIMS_DIR ?? (
      ((env.XDG_RUNTIME_DIR !== undefined) && (env.XDG_RUNTIME_DIR !== ''))
        ? join(
          env.XDG_RUNTIME_DIR,
          'monochromatic',
          'hook-run-claims',
        )
        : join(
          home,
          '.local',
          'state',
          'monochromatic',
          'hook-run-claims',
        )
    ),
  };
}
