// Every location the watcher reads or writes, each overridable by an environment variable, so a test can
// point the watcher at a recorded host and a person can move the state folder without editing code.

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  BOOT_ID_FILE,
  BTRFS_SYSFS_ROOT,
  INTERRUPTS_FILE,
  JOURNALCTL,
  MACHINE_CHECK_ROOT,
  MATCHES_LOG_FILE,
  PCI_DEVICES_ROOT,
  PROC_STAT_FILE,
  STATE_APP_NAME,
  STATE_FILE,
  UPTIME_FILE,
  ZPOOL_STATUS_COMMAND,
} from './constants.ts';
import { WHITESPACE, } from './classify-patterns.ts';
import {
  found,
  NOT_FOUND,
  type Found,
} from './found.ts';
import type {
  OptionalCommands,
  Paths,
} from './types.ts';

/**
 Prefix of every override.
 */
const ENV_PREFIX = 'HARDWARE_ERROR_WATCH_';

/**
 Splits a command override into words.
 
 @param text - the variable's text, when the unit named one
 
 @returns the words, or the absence when the variable is unset or empty

 @example
 ```ts
 commandWords('dmesg --human',); // { found: true, value: ['dmesg', '--human'] }
 ```
 */
export function commandWords(text?: string,): Found<readonly string[]> {
  if (text === undefined) return NOT_FOUND;
  /**
   The command's words, with empty runs dropped.
   */
  const words = text.split(WHITESPACE,)
    .filter(function notEmpty(word,) {
      return word !== '';
    },);
  return words.length === 0 ? NOT_FOUND : found(words,);
}

/**
 Resolves every path the watcher uses.
 
 @param env - environment with optional `HARDWARE_ERROR_WATCH_*` overrides
 
 @param home - home folder, used when `XDG_STATE_HOME` is unset
 
 @returns the paths and the optional commands

 @example
 ```ts
 resolvePaths({ env: {}, home: '/home/user', },).stateDir; // '/home/user/.local/state/hardware-error-watch'
 ```
 */
export function resolvePaths({
  env,
  home = homedir(),
}: Readonly<{
  env: Readonly<NodeJS.ProcessEnv>;
  home?: string;
}>): Paths {
  /**
   The folder XDG state files live under.
   */
  const stateHome = env.XDG_STATE_HOME ?? join(
    home,
    '.local',
    'state',
  );
  /**
   The watcher's own folder, which holds every file it writes.
   */
  const stateDir = env[`${ENV_PREFIX}STATE_DIR`]
    ?? join(
      stateHome,
      STATE_APP_NAME,
    );
  return {
    interrupts: env[`${ENV_PREFIX}INTERRUPTS_FILE`] ?? INTERRUPTS_FILE,
    machineCheckRoot: env[`${ENV_PREFIX}MACHINE_CHECK_ROOT`] ?? MACHINE_CHECK_ROOT,
    pciRoot: env[`${ENV_PREFIX}PCI_ROOT`] ?? PCI_DEVICES_ROOT,
    btrfsRoot: env[`${ENV_PREFIX}BTRFS_ROOT`] ?? BTRFS_SYSFS_ROOT,
    zpoolStatus: zpoolStatusCommand(env,),
    edacRoot: env[`${ENV_PREFIX}EDAC_ROOT`] ?? '/sys/devices/system/edac/mc',
    pstoreRoot: env[`${ENV_PREFIX}PSTORE_ROOT`] ?? '/sys/fs/pstore',
    acpiTablesRoot: env[`${ENV_PREFIX}ACPI_TABLES_ROOT`] ?? '/sys/firmware/acpi/tables',
    bootId: env[`${ENV_PREFIX}BOOT_ID_FILE`] ?? BOOT_ID_FILE,
    stat: env[`${ENV_PREFIX}PROC_STAT_FILE`] ?? PROC_STAT_FILE,
    uptime: env[`${ENV_PREFIX}UPTIME_FILE`] ?? UPTIME_FILE,
    dmesgRestrict: env[`${ENV_PREFIX}DMESG_RESTRICT_FILE`] ?? '/proc/sys/kernel/dmesg_restrict',
    stateDir,
    matchesLog: join(
      stateDir,
      MATCHES_LOG_FILE,
    ),
    stateFile: join(
      stateDir,
      STATE_FILE,
    ),
    heartbeat: join(
      stateDir,
      'heartbeat.json',
    ),
    journalProgram: env[`${ENV_PREFIX}JOURNALCTL`] ?? JOURNALCTL,
    optional: optionalCommands(env,),
  };
}

/**
 The zpool status command, which a test may stand in for and which defaults to `zpool status -x`.
 
 @param env - environment with an optional `HARDWARE_ERROR_WATCH_ZPOOL_STATUS_COMMAND` override
 
 @returns the command's words

 @example
 ```ts
 zpoolStatusCommand({},); // ['zpool', 'status', '-x']
 ```
 */
function zpoolStatusCommand(env: Readonly<NodeJS.ProcessEnv>,): readonly string[] {
  /**
   The command the environment named, when it named one.
   */
  const named = commandWords(env[`${ENV_PREFIX}ZPOOL_STATUS_COMMAND`],);
  return named.found ? named.value : ZPOOL_STATUS_COMMAND;
}

/**
 Collects the optional commands a unit named.
 
 @param env - environment with optional `HARDWARE_ERROR_WATCH_*` overrides
 
 @returns the commands that were named, each absent until it is

 @example
 ```ts
 optionalCommands({},); // {}
 ```
 */
function optionalCommands(env: Readonly<NodeJS.ProcessEnv>,): OptionalCommands {
  /**
   The kernel-buffer command, when the unit named one.
   */
  const kernelBuffer = commandWords(env[`${ENV_PREFIX}KERNEL_BUFFER_COMMAND`],);
  /**
   The drive-error-log command, when the unit named one.
   */
  const driveErrorLog = commandWords(env[`${ENV_PREFIX}DRIVE_ERROR_LOG_COMMAND`],);
  /**
   The pool-counter command, when the unit named one.
   */
  const poolErrorCounters = commandWords(env[`${ENV_PREFIX}POOL_ERROR_COUNTERS_COMMAND`],);
  return {
    ...(kernelBuffer.found ? { kernelBuffer: kernelBuffer.value, } : {}),
    ...(driveErrorLog.found ? { driveErrorLog: driveErrorLog.value, } : {}),
    ...(poolErrorCounters.found ? { poolErrorCounters: poolErrorCounters.value, } : {}),
  };
}
