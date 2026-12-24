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

import { MS_PER_SECOND, } from '@monochromatic-dev/const-core/ts';

import {
  imageBakeUnitRefusalReason,
  type ImageBakeUnitLimits,
  startImageBakeInItsOwnUnit,
} from './start-an-image-bake-in-its-own-unit.ts';
import { SHUTDOWN_LEAST_WAIT_MS, } from './wait-for-a-guest-to-shut-down.ts';
import { WINDOWS_DEV_TOOLS_INSTALL_TIMEOUT_MS, } from './windows-dev-tools-template-bake.ts';

//region Constants

/**
 What could not start, in the sentence a start failure logs.
 */
const SUBJECT = 'the dev-tools template bake';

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
 Seconds the longer of the two measured bakes took from its start to its end:
 the time the starts, the copying and the conversion of the disk get.
 */
const MEASURED_BAKE_SECONDS = 443;

/**
 Shutdowns one bake may wait for: the first one, and the one after the second
 boot a hanging guest gets.
 */
const SHUTDOWNS_OF_A_BAKE = 2;

/**
 Whole-unit deadline in seconds: as long as everything a bake itself allows,
 so the unit ends only a bake that its own limits did not.
 */
export const WINDOWS_BAKE_UNIT_RUNTIME_MAX_SEC: number = MEASURED_BAKE_SECONDS
  + ((WINDOWS_DEV_TOOLS_INSTALL_TIMEOUT_MS + (SHUTDOWNS_OF_A_BAKE * SHUTDOWN_LEAST_WAIT_MS)) / MS_PER_SECOND);

/**
 Limits one Windows bake unit carries.
 */
const BAKE_UNIT_LIMITS: ImageBakeUnitLimits = {
  properties: [
    `CPUQuota=${BAKE_UNIT_CPU_QUOTA}`,
    `MemoryMax=${BAKE_UNIT_MEMORY_MAX}`,
    `TasksMax=${BAKE_UNIT_TASKS_MAX}`,
    `RuntimeMaxSec=${String(WINDOWS_BAKE_UNIT_RUNTIME_MAX_SEC,)}`,
  ],
  slice: BAKE_UNIT_SLICE,
};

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
   Environment settings the unit receives, skipping keys with empty values.
   */
  const unitEnvironment: Record<string, string> = {};
  for (const [key, value,] of Object.entries(environment,)) {
    if (value === '')
      continue;
    unitEnvironment[key] = value;
  }
  /**
   What starting the background bake answered.
   */
  const outcome = await startImageBakeInItsOwnUnit({
    entryArgs,
    environment: unitEnvironment,
    limits: BAKE_UNIT_LIMITS,
    rl,
    subject: SUBJECT,
    unitName,
  },);
  if (outcome.started)
    return { started: true, };
  return {
    reason: imageBakeUnitRefusalReason({
      refusal: outcome.refusal,
      short: true,
    },),
    started: false,
  };
}

//endregion Starting
