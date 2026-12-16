/**
 Arguments and unit naming for the bypass watcher sentinel.

 @module
 */

import { fileURLToPath, } from 'node:url';

import type { SudoEnvironment, } from './notification-user.ts';
import { SERVICE_TRAMPOLINE, } from './bypass-watch-sentinel-service.ts';
import type { WatcherProcessIdentity, } from './tunnel-bypass-watcher-sidecar.ts';
import type { readSentinelMarker, } from './bypass-watch-sentinel-marker.ts';

/**
 Source or built sentinel filename adjacent to current artifact.
 */
const SENTINEL_FILENAME = import.meta.url
  .endsWith('.ts',)
  ? 'bypass-watch-sentinel.ts'
  : 'bypass-watch-sentinel.mjs';

/**
 Absolute sentinel entry path.
 */
const SENTINEL_PATH = fileURLToPath(new URL(
  SENTINEL_FILENAME,
  import.meta.url,
),);

/**
 How the sentinel was started.
 */
export type SentinelPlacement = 'service' | 'beside the watcher';

/**
 The steps of starting a sentinel,
 replaceable in tests.
 */
export type SentinelLaunch = {
  /**
   Starts the sentinel as its own transient service of the system manager.
   */
  readonly startAsService: (call: { readonly args: readonly string[]; },) => Promise<void>;

  /**
   Stops the transient service with this unit name and checks that no process of it is left.
   Rejects with the reason when the unit cannot be shown to be gone.
   */
  readonly stopService: (call: { readonly unit: string; },) => Promise<void>;

  /**
   Starts the sentinel as a detached process of the caller.
   */
  readonly startDetached: (call: { readonly args: readonly string[]; },) => Promise<void>;

  /**
   Reads the marker the running sentinel leaves.
   */
  readonly readMarker: typeof readSentinelMarker;

  /**
   Removes a marker an earlier sentinel left.
   */
  readonly removeMarker: (call: { readonly statePath: string; },) => Promise<void>;

  /**
   Tells whether the process with this pid and start time runs.
   */
  readonly isAlive: (call: {
    readonly pid: number;
    readonly startTime: string
  },) => Promise<boolean>;

  /**
   Waits between two checks.
   */
  readonly pause: (milliseconds: number,) => Promise<unknown>;

  /**
   Says a loud report.
   */
  readonly report: (message: string,) => void;
};

/**
 Name of the transient service that holds the sentinel of one watcher.

 @param identity - Registered watcher identity.

 @returns A unit name unique to this watcher process.

 @example
 ```ts
 sentinelUnitName({ identity: { ownerId: 'o', pid: 4242, startTime: '9001' } });
 ```
 */
export function sentinelUnitName({ identity, }: { readonly identity: WatcherProcessIdentity; },): string {
  return `wg-quicker-sentinel-${String(identity.pid,)}-${identity.startTime}`;
}

/**
 Arguments of the sentinel script.

 @param statePath - Persisted bypass state path.

 @param identity - Registered watcher identity.

 @returns Script path followed by its arguments.

 @example
 ```ts
 sentinelScriptArguments({ statePath, identity });
 ```
 */
export function sentinelScriptArguments(
  {
    statePath,
    identity,
  }: {
    readonly statePath: string;
    readonly identity: WatcherProcessIdentity;
  },
): readonly string[] {
  return [
    SENTINEL_PATH,
    statePath,
    identity.ownerId,
    String(identity.pid,),
    identity.startTime,
  ];
}

/**
 Arguments of `systemd-run` that start the sentinel as a service of the system manager,
 outside the cgroup of the watcher.
 A kill of the whole cgroup of the watcher,
 for example by `systemd-oomd`,
 then leaves the sentinel able to report,
 and `ManagedOOMPreference=omit` asks `systemd-oomd` not to pick the service itself.
 The program starts behind `/usr/bin/env` so a host that confines the system manager still runs it.
 The sudo identity travels in the environment because the service does not inherit it.
 `--expand-environment=no` keeps the manager from reading a `${NAME}`, a whole `$NAME` or a `$$` in the script path or
 in any of its arguments (`doc/troubleshooting/systemd-run-expands-dollar-brace-in-the-command-it-is-given.md`).

 @param identity - Registered watcher identity.

 @param scriptArguments - Script path and its arguments.

 @param environment - Environment of the caller that holds the sudo identity.

 @returns Arguments after `systemd-run`.

 @example
 ```ts
 systemdRunArguments({ identity, scriptArguments, environment: { SUDO_UID: '1000' } });
 ```
 */
export function systemdRunArguments(
  {
    identity,
    scriptArguments,
    environment,
    programPath = process.execPath,
  }: {
    readonly identity: WatcherProcessIdentity;
    readonly scriptArguments: readonly string[];
    readonly environment: SudoEnvironment;
    readonly programPath?: string;
  },
): readonly string[] {
  /**
   Sudo identity variables the sentinel needs,
   as `--setenv` arguments.
   */
  const setenv: string[] = [];
  if (environment.SUDO_UID !== undefined)
    setenv.push(`--setenv=SUDO_UID=${environment.SUDO_UID}`,);
  if (environment.SUDO_GID !== undefined)
    setenv.push(`--setenv=SUDO_GID=${environment.SUDO_GID}`,);
  return [
    '--quiet',
    '--collect',
    '--expand-environment=no',
    '--no-ask-password',
    `--unit=${sentinelUnitName({ identity, },)}`,
    '--description=wg-quicker route watcher sentinel',
    '--property=ManagedOOMPreference=omit',
    ...setenv,
    '--',
    SERVICE_TRAMPOLINE,
    programPath,
    ...scriptArguments,
  ];
}
