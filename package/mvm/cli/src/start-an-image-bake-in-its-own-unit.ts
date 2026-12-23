/**
 Starts one image bake of mvm in a transient user unit of its own, so the bake
 outlives the create that started it and never holds that create up.

 Every bake, the Ubuntu template, the Podman image, the Windows layers, the
 Google Cloud image and the Beam template, calls
 {@link startImageBakeInItsOwnUnit}. The differences between them are its
 arguments: the unit name, the words after the program, the environment the
 unit receives, the Windows unit's limits and the sentence the start reports
 through.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';
import { access, } from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import { LOWEST_PRIORITY_OF_A_BAKE_UNIT, } from './priority-of-an-image-bake.ts';
import {
  SYSTEMD_RUN,
  SYSTEMD_RUN_ENV,
} from './session-daemon-command.ts';

//region Shapes

/**
 Why no unit start could be spawned.
 */
export type ImageBakeUnitRefusal = 'no-script-path' | 'no-systemd-run';

/**
 Limits the Windows bake unit carries beside the lowest-priority properties every
 bake unit gets.

 @example
 ```ts
 const limits = { properties: ['MemoryMax=4G'], slice: 'agent.slice' };
 ```
 */
export type ImageBakeUnitLimits = {
  /**
   `systemd-run` property assignments for the unit, each without `--property=`.
   */
  readonly properties: readonly string[];
  /**
   Slice the unit runs in.
   */
  readonly slice: string;
};

/**
 What one attempt to start a background bake answered.

 @example
 ```ts
 const outcome = await startImageBakeInItsOwnUnit({ entryArgs: ['bake'], environment: {}, rl, subject: 'the bake', unitName: 'mvm-bake' });
 ```
 */
export type ImageBakeUnitStartOutcome =
  | {
    /**
     A unit start was spawned; the bake runs beside the caller.
     */
    readonly started: true;
  }
    | {
      /**
       Why no unit could be spawned, from the shared checks every bake runs.
       */
      readonly refusal: ImageBakeUnitRefusal;
      readonly started: false;
    };

//endregion Shapes

//region Constants

/**
 Reasons a unit start is refused, in the words a create reports.

 `short` drops the explanation from the `systemd-run` reason for the Windows
 layer create line, which already says the bake did not start.
 */
/**
 Wording of one refusal, in the full reason and the short one.
 */
type RefusalReasons = {
  readonly full: string;
  readonly short: string;
};

/**
 Reason words of every refusal a create reports.
 */
const REFUSAL_REASONS: Readonly<Record<ImageBakeUnitRefusal, RefusalReasons>> = {
  'no-script-path': {
    full: 'this mvm command has no script path to run in a unit',
    short: 'this mvm command has no script path to run in a unit',
  },
  'no-systemd-run': {
    full: 'systemd-run is not on PATH, so no unit can outlive this command',
    short: 'systemd-run is not on PATH',
  },
};

//endregion Constants

//region Reasons

/**
 One refusal reason in words a create logs.

 @param refusal - refusal the shared start checks answered

 @param short - whether the sentence already says the bake did not start

 @returns reason with no leading colon

 @example
 ```ts
 imageBakeUnitRefusalReason({ refusal: 'no-systemd-run' }); // 'systemd-run is not on PATH, so no unit can outlive this command'
 ```
 */
export function imageBakeUnitRefusalReason({
  refusal,
  short = false,
}: {
  readonly refusal: ImageBakeUnitRefusal;
  readonly short?: boolean;
},): string {
  /**
   Reason words for the refusal.
   */
  const reasons = REFUSAL_REASONS[refusal];
  return short ? reasons.short : reasons.full;
}

/**
 The sentence a create logs when a bake could not start.

 @param subject - what could not start, such as `the Podman dev-tools image build`

 @param refusal - refusal the shared start checks answered

 @returns one sentence with no leading colon

 @example
 ```ts
 imageBakeUnitCouldNotStartLine({ refusal: 'no-script-path', subject: 'the bake' }); // 'the bake could not start: this mvm command has no script path to run in a unit'
 ```
 */
export function imageBakeUnitCouldNotStartLine({
  refusal,
  subject,
}: {
  readonly refusal: ImageBakeUnitRefusal;
  readonly subject: string;
},): string {
  return `${subject} could not start: ${imageBakeUnitRefusalReason({ refusal, },)}`;
}

//endregion Reasons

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

//region Starting

/**
 Starts one image bake as a transient user unit and answers at once, never
 waiting for the bake or for `systemd-run`.

 The unit always runs at the lowest priority of a bake unit, so a bake nobody
 waits for gives way to the work beside it. A missing script path or a missing
 `systemd-run` is returned as a refusal rather than thrown, because no create
 fails when its bake could not start.

 @param entryArgs - arguments after this mvm script path, such as the hidden bake subcommand

 @param environment - variables the unit receives with `--setenv=`, in argument order

 @param limits - extra unit limits, such as the Windows bake's slice and properties

 @param rl - logger a failed spawn reports through

 @param subject - what this start is, in the sentence a spawn error logs

 @param unitName - fixed transient unit name, without `.service`, whose name gives one bake per image

 @returns whether a unit start was spawned, or the refusal that stopped it

 @example
 ```ts
 await startImageBakeInItsOwnUnit({ entryArgs: ['--backend', 'beam', 'bake-stored-image'], environment: { HOME: '/home/me' }, rl, subject: 'the Beam dev-tools template bake', unitName: 'mvm-beam-stored-image-bake' });
 ```
 */
export async function startImageBakeInItsOwnUnit({
  entryArgs,
  environment,
  limits,
  rl,
  subject,
  unitName,
}: {
  readonly entryArgs: readonly string[];
  readonly environment: Readonly<Record<string, string>>;
  readonly limits?: ImageBakeUnitLimits;
  readonly rl: {
    readonly debug: (message: string,) => void;
  };
  readonly subject: string;
  readonly unitName: string;
},): Promise<ImageBakeUnitStartOutcome> {
  /**
   Script that runs this mvm command, which the unit starts.
   */
  const entry = process.argv[1] ?? '';
  if (entry === '')
    return {
      refusal: 'no-script-path',
      started: false,
    };
  /**
   Absolute path of `systemd-run` on this process's `PATH`, or empty text.
   */
  const systemdRun = await executableOnPath(SYSTEMD_RUN,);
  if (systemdRun === '')
    return {
      refusal: 'no-systemd-run',
      started: false,
    };
  /**
   Environment settings the unit receives, in the order the caller built them.
   */
  const passedEnvironment = Object.keys(environment,)
    .map(function setenv(key,) {
      return `--setenv=${key}=${environment[key] ?? ''}`;
    },);
  /**
   Property arguments carrying the limits the caller gave.
   */
  const limitProperties: string[] = [];
  if (limits !== undefined) {
    for (const name of limits.properties)
      limitProperties.push(`--property=${name}`,);
  }
  /**
   Complete `systemd-run` arguments.
   */
  const args = [
    '--user',
    ...((limits === undefined) ? [] : [`--slice=${limits.slice}`,]),
    `--unit=${unitName}`,
    '--collect',
    ...LOWEST_PRIORITY_OF_A_BAKE_UNIT,
    '--expand-environment=no',
    ...limitProperties,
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
      rl.debug(`${subject} unit start failed: ${String(error)}`,);
    },
  );
  child.unref();
  return { started: true, };
}

//endregion Starting
