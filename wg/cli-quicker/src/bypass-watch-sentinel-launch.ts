import { spawn as spawnChild, } from 'node:child_process';
import { once, } from 'node:events';
import { rm, } from 'node:fs/promises';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  PROCESS_ABSENT,
  readLinuxProcessIdentity,
} from './linux-process-identity.ts';
import {
  readSentinelMarker,
  sentinelMarkerPath,
} from './bypass-watch-sentinel-marker.ts';
import {
  pathBreaksEnv,
  startServiceSentinel,
  stopServiceSentinel,
} from './bypass-watch-sentinel-service.ts';
import {
  sentinelScriptArguments,
  sentinelUnitName,
  systemdRunArguments,
  type SentinelLaunch,
  type SentinelPlacement,
} from './bypass-watch-sentinel-arguments.ts';
import type { SudoEnvironment, } from './notification-user.ts';
import type { WatcherProcessIdentity, } from './tunnel-bypass-watcher-sidecar.ts';
import {
  POLICY_BYPASS_TABLE,
  policyNotInForce,
} from './update-policy-notice.ts';

export {
  sentinelScriptArguments,
  sentinelUnitName,
  systemdRunArguments,
} from './bypass-watch-sentinel-arguments.ts';
export type {
  SentinelLaunch,
  SentinelPlacement,
} from './bypass-watch-sentinel-arguments.ts';

/**
 Module logger for the sentinel launch.
 */
const l = tagged({ tag: 'bypass-watch-sentinel-launch', },);

/**
 Checks of the marker before the sentinel is called unconfirmed.
 */
const CONFIRM_ATTEMPTS = 100;

/**
 Milliseconds between two checks of the marker.
 */
const CONFIRM_DELAY_MS = 20;

/**
 The sudo identity in the environment of this process.

 @returns The values that name the user who started the tunnel through `sudo`,
 for those that are set.

 @example
 ```ts
 currentSudoEnvironment();
 ```
 */
function currentSudoEnvironment(): SudoEnvironment {
  /**
   The values in the environment of this process.
   */
  const {
    SUDO_UID: sudoUid,
    SUDO_GID: sudoGid,
  } = process.env;
  return {
    ...(sudoUid === undefined ? {} : { SUDO_UID: sudoUid, }),
    ...(sudoGid === undefined ? {} : { SUDO_GID: sudoGid, }),
  };
}

/**
 Waits until the sentinel has left its marker and its process runs.

 @param statePath - Persisted bypass state path.

 @param watcherPid - Process identifier of the watcher the sentinel waits for.

 @param launch - Steps,
 replaceable in tests.

 @returns Whether the sentinel confirmed it runs within the bounded wait.

 @example
 ```ts
 await confirmSentinelRunning({ statePath, watcherPid: 4242, launch });
 ```
 */
export async function confirmSentinelRunning(
  {
    statePath,
    watcherPid,
    launch,
  }: {
    readonly statePath: string;
    readonly watcherPid: number;
    readonly launch: SentinelLaunch;
  },
): Promise<boolean> {
  /**
   Bounded wait cursor.
   */
  const cursor = { attempt: 0, };
  while (cursor.attempt < CONFIRM_ATTEMPTS) {
    /**
     Marker the sentinel left.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- The marker is the sentinel's asynchronous readiness signal.
    const marker = await launch.readMarker({ statePath, },);
    if (marker.found && (marker.marker
      .watcherPid
      === watcherPid)
      // oxlint-disable-next-line eslint/no-await-in-loop -- Liveness is checked only once a marker names this watcher.
      && (await launch.isAlive({
        pid: marker.marker
          .pid,
        startTime: marker.marker
          .startTime,
      },)))
      return true;
    // oxlint-disable-next-line eslint/no-await-in-loop -- Bounded wait avoids a busy spin.
    await launch.pause(CONFIRM_DELAY_MS,);
    cursor.attempt += 1;
  }
  return false;
}

/**
 Starts the sentinel detached beside the caller.

 @param args - Script path and its arguments.

 @throws When the process cannot start.

 @example
 ```ts
 await startDetachedSentinel({ args: [SENTINEL_PATH] });
 ```
 */
async function startDetachedSentinel({ args, }: { readonly args: readonly string[]; },): Promise<void> {
  /**
   Detached sentinel inheriting the environment that names the sudo caller.
   */
  const sentinel = spawnChild(
    process.execPath,
    [...args,],
    {
      detached: true,
      stdio: 'ignore',
    },
  );
  sentinel.unref();
  await once(
    sentinel,
    'spawn',
  );
}

/**
 The real steps of starting a sentinel.
 */
const PRODUCTION_LAUNCH: SentinelLaunch = {
  startAsService: startServiceSentinel,
  stopService: stopServiceSentinel,
  startDetached: startDetachedSentinel,
  readMarker: readSentinelMarker,
  removeMarker: async function removeMarker({ statePath, }: { readonly statePath: string; },): Promise<void> {
    await rm(
      sentinelMarkerPath({ statePath, },),
      { force: true, },
    );
  },
  isAlive: async function isAlive({
    pid,
    startTime,
  }: {
    readonly pid: number;
    readonly startTime: string
  },): Promise<boolean> {
    /**
     Procfs identity of the pid now.
     */
    const live = await readLinuxProcessIdentity({ pid, },);
    return (live !== PROCESS_ABSENT) && (live.startTime === startTime);
  },
  pause: wait,
  report: function report(message: string,): void {
    l.error(message,);
  },
};

/**
 Starts the sentinel beside the watcher and confirms it,
 adding the loud reports for what did not go as intended.

 @param statePath - Persisted bypass state path.

 @param identity - Registered watcher identity.

 @param scriptArguments - Script path and its arguments.

 @param launch - Steps,
 replaceable in tests.

 @returns Where the sentinel was started,
 and whether it confirmed that it runs.

 @example
 ```ts
 await startBesideTheWatcher({ statePath, identity, scriptArguments, launch });
 ```
 */
async function startBesideTheWatcher(
  {
    statePath,
    identity,
    scriptArguments,
    launch,
  }: {
    readonly statePath: string;
    readonly identity: WatcherProcessIdentity;
    readonly scriptArguments: readonly string[];
    readonly launch: SentinelLaunch;
  },
): Promise<{
  readonly placement?: SentinelPlacement;
  readonly confirmed: boolean
}> {
  await launch.removeMarker({ statePath, },);
  try {
    await launch.startDetached({ args: scriptArguments, },);
  }
  catch (detachedError) {
    launch.report(policyNotInForce({
      policy: POLICY_BYPASS_TABLE,
      detail: `the sentinel that reports the route watcher's own death could not start at all (${String(detachedError,)}), `
        + 'so if the watcher is killed or runs out of memory nothing will say so',
    },),);
    return { confirmed: false, };
  }
  /**
   Whether the sentinel left its marker and runs.
   */
  const confirmed = await confirmSentinelRunning({
    statePath,
    watcherPid: identity.pid,
    launch,
  },);
  if (!confirmed)
    launch.report(policyNotInForce({
      policy: POLICY_BYPASS_TABLE,
      detail: 'the sentinel that reports the route watcher\'s own death was started beside the watcher '
        + `but did not confirm that it runs within ${String(CONFIRM_ATTEMPTS * CONFIRM_DELAY_MS,)} ms, `
        + 'so if the watcher is killed or runs out of memory nothing may say so',
    },),);
  return {
    placement: 'beside the watcher',
    confirmed,
  };
}

/**
 Starts the sentinel outside the cgroup of the watcher,
 confirms that it runs,
 and says loudly when it cannot or did not,
 without failing the tunnel start,
 because the watcher itself is running.
 When the manager refuses the service,
 or accepts it and the sentinel never confirms
 (its program can fail to execute after the start was accepted),
 the unit is stopped and the sentinel runs beside the watcher instead,
 and the report says that a kill of the watcher's whole cgroup then ends both.

 @param statePath - Persisted bypass state path.

 @param identity - Registered watcher identity.

 @param environment - Environment of the caller that holds the sudo identity.

 @param launch - Steps,
 replaceable in tests.

 @returns Where the sentinel was started and whether it confirmed it runs.

 @example
 ```ts
 await startSentinelOrReport({ statePath, identity });
 ```
 */
export async function startSentinelOrReport(
  {
    statePath,
    identity,
    environment = currentSudoEnvironment(),
    launch = PRODUCTION_LAUNCH,
    programPath = process.execPath,
  }: {
    readonly statePath: string;
    readonly identity: WatcherProcessIdentity;
    readonly environment?: SudoEnvironment;
    readonly launch?: SentinelLaunch;
    readonly programPath?: string;
  },
): Promise<{
  readonly placement?: SentinelPlacement;
  readonly confirmed: boolean
}> {
  await launch.removeMarker({ statePath, },);
  /**
   Script path and arguments.
   */
  const scriptArguments = sentinelScriptArguments({
    statePath,
    identity,
  },);
  /**
   Name of the unit that holds the sentinel.
   */
  const unit = sentinelUnitName({ identity, },);
  if (pathBreaksEnv({ path: programPath, },)) {
    launch.report(policyNotInForce({
      policy: POLICY_BYPASS_TABLE,
      detail: 'the sentinel that reports the route watcher\'s own death could not start as its own service '
        + `(the program path ${programPath} contains '=', which /usr/bin/env would read as a variable assignment and not as a program), `
        + 'so it starts beside the watcher: a kill of the watcher\'s whole cgroup, for example by systemd-oomd, then ends both without a report',
    },),);
    return startBesideTheWatcher({
      statePath,
      identity,
      scriptArguments,
      launch,
    },);
  }
  try {
    await launch.startAsService({
      args: systemdRunArguments({
        identity,
        scriptArguments,
        environment,
        programPath,
      },),
    },);
  }
  catch (serviceError) {
    launch.report(policyNotInForce({
      policy: POLICY_BYPASS_TABLE,
      detail: `the sentinel that reports the route watcher's own death could not start as its own service (${String(serviceError,)}), `
        + 'so it starts beside the watcher: a kill of the watcher\'s whole cgroup, for example by systemd-oomd, then ends both without a report',
    },),);
    return startBesideTheWatcher({
      statePath,
      identity,
      scriptArguments,
      launch,
    },);
  }
  if (await confirmSentinelRunning({
    statePath,
    watcherPid: identity.pid,
    launch,
  },))
    return {
      placement: 'service',
      confirmed: true,
    };
  launch.report(policyNotInForce({
    policy: POLICY_BYPASS_TABLE,
    detail: 'the sentinel that reports the route watcher\'s own death was accepted as a service '
      + `but did not confirm that it runs within ${String(CONFIRM_ATTEMPTS * CONFIRM_DELAY_MS,)} ms `
      + `(its program may have failed to execute; look at \`journalctl --unit=${unit}\`), `
      + 'so it starts beside the watcher: a kill of the watcher\'s whole cgroup, for example by systemd-oomd, then ends both without a report',
  },),);
  try {
    await launch.stopService({ unit, },);
  }
  catch (stopError) {
    launch.report(policyNotInForce({
      policy: POLICY_BYPASS_TABLE,
      detail: `the unit ${unit} could not be shown to be stopped (${String(stopError,)}), `
        + 'so it may still run next to the sentinel that starts beside the watcher: '
        + 'two sentinels may run, and one death of the watcher may be reported twice',
    },),);
  }
  return startBesideTheWatcher({
    statePath,
    identity,
    scriptArguments,
    launch,
  },);
}
