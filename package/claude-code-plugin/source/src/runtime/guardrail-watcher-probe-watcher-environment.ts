/**
 Environment the guardrail watcher probe starts its own watcher with.

 @module
 */

import { join, } from 'node:path';

/**
 The watcher environment over the probe's stand-in host.

 @param fixtureRoot - root of the stand-in host

 @param home - disposable home folder

 @param runtimeDir - runtime folder both the hook and the watcher derive their
   claims folder from

 @returns the environment variables the probe watcher is started with

 @example
 ```ts
 watcherEnvironment({ fixtureRoot, home, runtimeDir });
 ```
 */
export function watcherEnvironment({
  fixtureRoot,
  home,
  runtimeDir,
}: Readonly<{
  fixtureRoot: string;
  home: string;
  runtimeDir: string;
}>): Record<string, string> {
  /**
   The stand-in cgroup directory.
   */
  const cgroupDir = join(
    fixtureRoot,
    'cgroup',
    'claude-code-bash',
  );
  return {
    HOME: home,
    LANG: 'C.UTF-8',
    PATH: process.env
      .PATH
      ?? '/usr/local/bin:/usr/bin:/bin',
    CPU_WATCH_CAP_FILE: join(
      fixtureRoot,
      'threads',
    ),
    CPU_WATCH_CGROUP_FILE: join(
      cgroupDir,
      'cpu.max',
    ),
    XDG_RUNTIME_DIR: runtimeDir,
    CPU_WATCH_HOOK_RUN_MODE: 'end',
    CPU_WATCH_HWMON_ROOT: join(
      fixtureRoot,
      'hwmon',
    ),
    CPU_WATCH_IO_BFQ_WEIGHT_FILE: join(
      cgroupDir,
      'io.bfq.weight',
    ),
    CPU_WATCH_IO_WEIGHT_FILE: join(
      cgroupDir,
      'io.weight',
    ),
    CPU_WATCH_LIMIT_MEMORY_TAKEN_PERCENT: '100',
    CPU_WATCH_LIMIT_SESSION_HOOK_RUN_AGE_S: '1000',
    CPU_WATCH_LIMIT_SESSION_PROCESSES: '10000',
    CPU_WATCH_LIMIT_SESSION_RESIDENT_MIB: '1000000',
    CPU_WATCH_PROC_ROOT: join(
      fixtureRoot,
      'proc',
    ),
    CPU_WATCH_SAMPLE_DIR: join(
      fixtureRoot,
      'samples',
    ),
  };
}
