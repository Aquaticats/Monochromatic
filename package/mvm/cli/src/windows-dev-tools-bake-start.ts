/**
 Starts one local dev-tools template bake in a transient user unit of its own,
 so it outlives the create that started it and never holds that create up.

 The unit is started with `systemd-run --user --unit=... --collect`, the same
 way the Google Cloud backend starts a stored-image bake and the libvirt session
 daemon is started. A fixed unit name per image gives one bake at a time for
 that image, also when several creates start together; `--collect` unloads the
 unit once it ends so a later failed bake can be tried again.

 The Ubuntu template and the Podman image start theirs in
 `dev-tools-template-bake-start.ts` and
 `backend/podman/dev-tools-image-bake-start.ts`.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';
import { access, } from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import { LOWEST_PRIORITY_OF_A_BAKE_UNIT, } from './priority-of-an-image-bake.ts';

//region Constants

/**
 Environment `systemd-run` itself runs under: one language for its error
 messages, as the session daemon start uses.
 */
const SYSTEMD_RUN_ENV = { LC_ALL: 'C', } as const;

/**
 Slice the transient bake unit runs in: the user slice this machine's agent
 automation allows transient units to enter.
 */
const BAKE_UNIT_SLICE = 'agent.slice';

/**
 Processor share the bake unit gets: the bake guest itself has 4 vCPUs, and
 the 443-second Server Core bake ran in this share.
 */
const BAKE_UNIT_CPU_QUOTA = '400%';

/**
 Memory the bake unit gets: the host work is Node and `qemu-img convert`, while
 the bake guest has its own 6 GiB allocation, as the measured bakes showed.
 */
const BAKE_UNIT_MEMORY_MAX = '4G';

/**
 Task limit of the bake unit: Node and its `qemu-img convert` child need far
 fewer, as the measured bakes showed.
 */
const BAKE_UNIT_TASKS_MAX = '1024';

/**
 Whole-unit deadline in seconds: the install script has a thirty-minute
 timeout, and the measured bakes finished in 443 and 345 seconds.
 */
const BAKE_UNIT_RUNTIME_MAX_SEC = '1800';

//endregion Constants

//region Shapes

/**
 What one attempt to start a background bake answered.

 @example
 ```ts
 const outcome = await startWindowsDevToolsBakeUnit({ entryArgs: ['bake-windows-dev-tools'], environment: {}, rl, unitName: 'mvm-windows-dev-tools-bake-windows' });
 ```
 */
export type WindowsDevToolsBakeStartOutcome =
  | {
    /**
     A unit start was spawned; the bake runs beside the caller.
     */
    readonly started: true;
  }
    | {
      /**
       No unit could be started, with the reason a person can act on.
       */
      readonly reason: string;
      readonly started: false;
    };

//endregion Shapes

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
  /**
   This process's `PATH`, absent when unset.
   */
  const { PATH: pathText, } = process.env;
  if (pathText === undefined)
    return '';
  /**
   Directories named by this process's `PATH`.
   */
  const directories = pathText.split(delimiter,);
  for (const directory of directories) {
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

//region Starting

/**
 Starts one dev-tools template bake as a transient user unit and answers at
 once, never waiting for the bake.

 @param entryArgs - arguments after this mvm script path, such as the hidden bake subcommand

 @param environment - variables the unit receives with `--setenv=`, because a user unit inherits the user manager's environment and not this process's own

 @param rl - logger the start reports failures through

 @param unitName - fixed transient unit name, without `.service`, whose name gives one bake per image

 @returns whether a unit start was spawned, or why none could be started

 @example
 ```ts
 await startWindowsDevToolsBakeUnit({ entryArgs: ['bake-windows-dev-tools'], environment: { HOME: '/home/me' }, rl, unitName: 'mvm-windows-dev-tools-bake-windows' });
 ```
 */
export async function startWindowsDevToolsBakeUnit({
  entryArgs,
  environment,
  rl,
  unitName,
}: {
  readonly entryArgs: readonly string[];
  readonly environment: Readonly<Record<string, string>>;
  readonly rl: { readonly debug: (message: string,) => void; };
  readonly unitName: string;
},): Promise<WindowsDevToolsBakeStartOutcome> {
  /**
   Script that runs this mvm command, which the unit starts.
   */
  const entry = process.argv[1] ?? '';
  if (entry === '') {
    return {
      reason: 'this mvm command has no script path to run in a unit',
      started: false,
    };
  }
  /**
   Absolute path of `systemd-run` on this process's `PATH`, or empty text.
   */
  const systemdRun = await executableOnPath('systemd-run',);
  if (systemdRun === '') {
    return {
      reason: 'systemd-run is not on PATH',
      started: false,
    };
  }
  /**
   Environment settings the unit receives.
   */
  const passedEnvironment: string[] = [];
  for (const [key, value,] of Object.entries(environment,)) {
    if (value === '')
      continue;
    passedEnvironment.push(`--setenv=${key}=${value}`,);
  }
  /**
   Complete `systemd-run` arguments.
   */
  const args = [
    '--user',
    `--slice=${BAKE_UNIT_SLICE}`,
    `--unit=${unitName}`,
    '--collect',
    ...LOWEST_PRIORITY_OF_A_BAKE_UNIT,
    '--expand-environment=no',
    `--property=CPUQuota=${BAKE_UNIT_CPU_QUOTA}`,
    `--property=MemoryMax=${BAKE_UNIT_MEMORY_MAX}`,
    `--property=TasksMax=${BAKE_UNIT_TASKS_MAX}`,
    `--property=RuntimeMaxSec=${BAKE_UNIT_RUNTIME_MAX_SEC}`,
    ...passedEnvironment,
    process.execPath,
    entry,
    ...entryArgs,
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
  return { started: true, };
}

//endregion Starting
