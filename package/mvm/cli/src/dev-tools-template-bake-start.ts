/**
 Starting one local libvirt dev-tools template bake in a transient user unit of
 its own, so it survives the create that started it and never holds that create
 up. One fixed unit name with `--collect` keeps one bake per backend at a time,
 and the bake stays in the background until the daily update or a later create
 uses the template it publishes.
 */

import { spawn as startProcess, } from 'node:child_process';
import { access, } from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import { VM_PREFIX, } from './config.ts';
import { DEV_TOOLS_LOCK_ROOT_ENV, } from './dev-tools-image.ts';
import { LOWEST_PRIORITY_OF_A_BAKE_UNIT, } from './priority-of-an-image-bake.ts';

//region Constants

/**
 Name of the transient user unit one local dev-tools template bake runs in,
 without `.service`.
 */
export const DEV_TOOLS_TEMPLATE_BAKE_UNIT: string = `${VM_PREFIX}libvirt-dev-tools-template-bake`;

/**
 Environment keys the create passes into the unit's process, because a user
 unit inherits the user manager's environment rather than this process's own.
 */
const PASSED_ENVIRONMENT_KEYS: readonly string[] = [
  'HOME',
  'PATH',
  'XDG_CACHE_HOME',
  'XDG_RUNTIME_DIR',
  'DBUS_SESSION_BUS_ADDRESS',
  'MVM_VIRSH_COMMAND',
  'MVM_QEMU_IMG_COMMAND',
  'MVM_FAKE_VIRSH_DIR',
  'MVM_FAKE_VM_SESSION_ROOT',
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
 One line a create logs when no dev-tools template stands, naming the plain
 template it uses and whether the background bake started.

 @param plainTemplatePath - plain template the create uses

 @param root - folder holding the caller's lock

 @param started - whether the background bake unit started

 @returns one line with no newline

 @example
 ```ts
 devToolsPlainFallbackLine({ plainTemplatePath: '/images/template-ubuntu-2026-12-23T00-00-00.000Z.qcow2', root: '/work', started: true });
 ```
 */
export function devToolsPlainFallbackLine({
  plainTemplatePath,
  root,
  started,
}: {
  readonly plainTemplatePath: string;
  readonly root: string;
  readonly started: boolean;
},): string {
  /**
   What the line says about the plain template.
   */
  const head = `no dev-tools template stands for ${root}, so this create uses the plain template ${plainTemplatePath}`;
  return started
    ? `${head} and started a dev-tools template bake in the background unit ${DEV_TOOLS_TEMPLATE_BAKE_UNIT}.service`
    : `${head}; the dev-tools template bake could not start`;
}

//endregion Lines

//region Starting

/**
 Starts one dev-tools template bake as a transient user unit and answers at
 once, never waiting for the bake or for `systemd-run`.

 @param root - folder holding the caller's lock; the baked template is named for its recipe

 @param rl - logger the start reports failures through at debug level

 @returns whether a unit start was spawned; false when `systemd-run` or the entry path is missing

 @example
 ```ts
 await startDevToolsTemplateBake({ rl, root: '/work/monochromatic' });
 ```
 */
export async function startDevToolsTemplateBake({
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
    rl.debug('the dev-tools template bake could not start: this mvm command has no script path to run in a unit',);
    return false;
  }
  /**
   Absolute path of `systemd-run` on this process's `PATH`, or empty text.
   */
  const systemdRun = await executableOnPath('systemd-run',);
  if (systemdRun === '') {
    rl.debug('the dev-tools template bake could not start: systemd-run is not on PATH, so no unit can outlive this command',);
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
    `--unit=${DEV_TOOLS_TEMPLATE_BAKE_UNIT}`,
    '--collect',
    ...LOWEST_PRIORITY_OF_A_BAKE_UNIT,
    '--expand-environment=no',
    ...passedEnvironment,
    `--setenv=${DEV_TOOLS_LOCK_ROOT_ENV}=${root}`,
    process.execPath,
    entry,
    '--backend',
    'libvirt',
    'bake-dev-tools-template',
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
      rl.debug(`the dev-tools template bake unit start failed: ${String(error)}`,);
    },
  );
  child.unref();
  return true;
}

//endregion Starting
