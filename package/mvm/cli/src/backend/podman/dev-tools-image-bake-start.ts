/**
 Starting one local Podman dev-tools image build in a transient user unit of its
 own, so it survives the create that started it and never holds that create up.
 One fixed unit name with `--collect` keeps one build per backend at a time.
 */

import { spawn as startProcess, } from 'node:child_process';
import { access, } from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import { VM_PREFIX, } from '../../config.ts';
import { DEV_TOOLS_LOCK_ROOT_ENV, } from '../../dev-tools-image.ts';
import { LOWEST_PRIORITY_OF_A_BAKE_UNIT, } from '../../priority-of-an-image-bake.ts';
import { PODMAN_BASE_IMAGE, } from './config.ts';

//region Constants

/**
 Name of the transient user unit one local Podman dev-tools image build runs in,
 without `.service`.
 */
export const PODMAN_DEV_TOOLS_BAKE_UNIT: string = `${VM_PREFIX}podman-dev-tools-image-bake`;

/**
 Environment keys the create passes into the unit's process, because a user unit
 inherits the user manager's environment rather than this process's own.
 */
const PASSED_ENVIRONMENT_KEYS: readonly string[] = [
  'HOME',
  'PATH',
  'XDG_CACHE_HOME',
  'XDG_RUNTIME_DIR',
  'DBUS_SESSION_BUS_ADDRESS',
  'MVM_PODMAN_COMMAND',
  'MVM_FAKE_PODMAN_DIR',
];

/**
 Environment `systemd-run` itself runs under, with one language for its error
 messages.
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
      if (!Error.isError(error,))
        throw error;
    }
  }
  return '';
}

//endregion Path lookup

//region Lines

/**
 One line a create logs when no dev-tools Podman image stands, naming the plain
 image it uses and whether the background build started.

 @param root - folder holding the caller's lock

 @param started - whether the background build unit started

 @returns one line with no newline

 @example
 ```ts
 podmanImagePlainFallbackLine({ root: '/work', started: true });
 ```
 */
export function podmanImagePlainFallbackLine({
  root,
  started,
}: {
  readonly root: string;
  readonly started: boolean;
},): string {
  /**
   What the line says about the plain image.
   */
  const head = `no dev-tools Podman image stands for ${root}, so this create uses the plain image ${PODMAN_BASE_IMAGE}`;
  return started
    ? `${head} and started a dev-tools image build in the background unit ${PODMAN_DEV_TOOLS_BAKE_UNIT}.service`
    : `${head}; the dev-tools image build could not start`;
}

//endregion Lines

//region Starting

/**
 Starts one Podman dev-tools image build as a transient user unit and answers at
 once, never waiting for the build or for `systemd-run`.

 @param root - folder holding the caller's lock; the built image is named for its recipe

 @param rl - logger the start reports failures through at debug level

 @returns whether a unit start was spawned; false when `systemd-run` or the entry path is missing

 @example
 ```ts
 await startPodmanDevToolsImageBake({ rl, root: '/work/monochromatic' });
 ```
 */
export async function startPodmanDevToolsImageBake({
  rl,
  root,
}: {
  readonly rl: {
    readonly debug: (message: string,) => void;
  };
  readonly root: string;
},): Promise<boolean> {
  /**
   Script that runs this mvm command, which the unit starts.
   */
  const entry = process.argv[1] ?? '';
  if (entry === '') {
    rl.debug('the Podman dev-tools image build could not start: this mvm command has no script path to run in a unit',);
    return false;
  }
  /**
   Absolute path of `systemd-run` on this process's `PATH`, or empty text.
   */
  const systemdRun = await executableOnPath('systemd-run',);
  if (systemdRun === '') {
    rl.debug('the Podman dev-tools image build could not start: systemd-run is not on PATH, so no unit can outlive this command',);
    return false;
  }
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
    `--unit=${PODMAN_DEV_TOOLS_BAKE_UNIT}`,
    '--collect',
    ...LOWEST_PRIORITY_OF_A_BAKE_UNIT,
    '--expand-environment=no',
    ...passedEnvironment,
    `--setenv=${DEV_TOOLS_LOCK_ROOT_ENV}=${root}`,
    process.execPath,
    entry,
    '--backend',
    'podman',
    'bake-dev-tools-image',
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
      rl.debug(`the Podman dev-tools image build unit start failed: ${String(error)}`,);
    },
  );
  child.unref();
  return true;
}

//endregion Starting
