/**
 Starting one Google Cloud dev-tools image bake in a transient user unit of its
 own, so it survives the end of the create that started it and never holds that
 create up.

 The unit is started the way the libvirt session daemon is started
 (`package/mvm/cli/src/session-daemon.ts`): `systemd-run --user --unit=...`,
 which puts the bake outside the caller's cgroup, so a caller that is itself
 inside a guarded `systemd-run --scope` does not take the bake down with it. A
 fixed unit name and `--collect` give one bake per backend at a time. The
 command is spawned detached and never awaited: a create pays no wait for it.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';
import { access, } from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import { VM_PREFIX, } from '../../config.ts';
import {
  GCLOUD_BAKE_ROOT_ENV,
  GCLOUD_BAKE_ZONE_ENV,
} from './stored-image-bake.ts';
import { repositoryRootFrom, } from './repository-root.ts';

//region Constants

/**
 Name of the transient user unit one bake runs in, without `.service`.
 */
export const GCLOUD_BAKE_UNIT: string = `${VM_PREFIX}gcloud-stored-image-bake`;

/**
 Environment keys of the create that the bake needs, passed with `--setenv=`
 because a user unit inherits the user manager's environment, not this
 process's own.
 */
const PASSED_ENVIRONMENT_KEYS: readonly string[] = [
  'HOME',
  'PATH',
  'MVM_GCLOUD_COMMAND',
  'MVM_GCLOUD_DATA_DIR',
  'MVM_GCLOUD_NETWORK',
  'MVM_GCLOUD_PROJECT',
  'MVM_GCLOUD_ZONES',
];

/**
 Environment `systemd-run` itself runs under: one language for its error
 messages, as the session daemon start uses.
 */
const SYSTEMD_RUN_ENV = { LC_ALL: 'C', } as const;

//endregion Constants

//region Path lookup

/**
 Finds one executable on this process's `PATH`.

 @param name - executable name to look up

 @returns its absolute path, or empty text when no directory on `PATH` holds it

 @example
 ```ts
 const systemdRun = await executableOnPath('systemd-run');
 ```
 */
async function executableOnPath(name: string,): Promise<string> {
  for (const directory of (process.env
    .PATH
    ?? '').split(delimiter,)) {
    if (directory === '')
      continue;
    /**
     Candidate path in this `PATH` directory.
     */
    const candidate = join(
      directory,
      name,
    );
    try {
      // oxlint-disable-next-line no-await-in-loop -- one PATH entry checked at a time until the executable is found
      await access(candidate,);
      return candidate;
    }
    catch (error: unknown) {
      if (!(Error.isError(error,)))
        throw error;
    }
  }
  return '';
}

//endregion Path lookup

//region Starting

/**
 Starts one dev-tools image bake as a transient user unit and answers at once,
 never waiting for the bake or for `systemd-run`.

 @param zone - zone the bake machine starts in

 @param rl - logger the start reports through

 @returns whether a unit start was spawned; false when `systemd-run` is not on `PATH`

 @example
 ```ts
 await startGcloudDevToolsImageBake({ rl, zone: 'us-central1-a' });
 ```
 */
export async function startGcloudDevToolsImageBake({
  rl,
  zone,
}: {
  readonly rl: {
    readonly debug: (message: string,) => void;
    readonly info: (message: string,) => void;
  };
  readonly zone: string;
},): Promise<boolean> {
  /**
   Script that runs this mvm command, which the unit starts.
   */
  const entry = process.argv[1] ?? '';
  if (entry === '') {
    rl.info('the Google Cloud dev-tools image bake could not start: this mvm command has no script path to run in a unit',);
    return false;
  }
  /**
   Absolute path of `systemd-run` on this process's `PATH`, or empty text.
   */
  const systemdRun = await executableOnPath('systemd-run',);
  if (systemdRun === '') {
    rl.info('the Google Cloud dev-tools image bake could not start: systemd-run is not on PATH, so no unit can outlive this command',);
    return false;
  }
  /**
   Repository root the bake reads its recipe from.
   */
  const root = await repositoryRootFrom(process.cwd(),);
  /**
   Environment settings the unit receives.
   */
  const passedEnvironment: string[] = [];
  for (const key of PASSED_ENVIRONMENT_KEYS) {
    /**
     Value this process holds for the key, when any.
     */
    const value = process.env[key];
    if ((value === undefined) || (value === ''))
      continue;
    passedEnvironment.push(`--setenv=${key}=${value}`,);
  }
  /**
   Complete `systemd-run` arguments.
   */
  const args = [
    '--user',
    `--unit=${GCLOUD_BAKE_UNIT}`,
    '--collect',
    '--expand-environment=no',
    ...passedEnvironment,
    `--setenv=${GCLOUD_BAKE_ROOT_ENV}=${root}`,
    `--setenv=${GCLOUD_BAKE_ZONE_ENV}=${zone}`,
    process.execPath,
    entry,
    '--backend',
    'gcloud',
    'bake-stored-image',
  ];
  /**
   Detached `systemd-run` child, whose streams this command does not hold.
   */
  const child = startProcess(
    systemdRun,
    args,
    {
      detached: true,
      env: {
        ...process.env,
        ...SYSTEMD_RUN_ENV,
      },
      stdio: 'ignore',
    },
  );
  child.on(
    'error',
    function onStartError(error: unknown,): void {
      rl.debug(`the Google Cloud dev-tools image bake unit start failed: ${String(error)}`,);
    },
  );
  child.unref();
  rl.info(`started a dev-tools image bake in the background unit ${GCLOUD_BAKE_UNIT}.service`,);
  return true;
}

//endregion Starting
