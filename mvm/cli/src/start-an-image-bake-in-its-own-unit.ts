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

import {
  type ChildProcessByStdio,
  spawn as startProcess,
} from 'node:child_process';
import { once, } from 'node:events';
import { access, } from 'node:fs/promises';
import { Socket, } from 'node:net';
import {
  delimiter,
  join,
} from 'node:path';
import type { Readable, } from 'node:stream';
import { setTimeout as delay, } from 'node:timers/promises';

import { scriptOfTheMvmCommand, } from './backend/background-process.ts';
import { LOWEST_PRIORITY_OF_A_BAKE_UNIT, } from './priority-of-an-image-bake.ts';
import {
  SYSTEMD_RUN,
  SYSTEMD_RUN_ENV,
} from './session-daemon-command.ts';

//region Shapes

/**
 Why no bake started: nothing could be spawned, or `systemd-run` answered with
 a refusal.
 */
export type ImageBakeUnitRefusal =
  | 'no-script-path'
    | 'no-systemd-run'
    | 'unit-already-loaded'
    | 'unit-not-started';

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
     The unit started, or `systemd-run` had not answered when the caller went on.
     */
    readonly started: true;
  }
    | {
      /**
       Why no bake started, from the shared checks every bake runs.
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
    full: 'no mvm command script path is available here to run in a unit',
    short: 'no mvm command script path is available here to run in a unit',
  },
  'no-systemd-run': {
    full: 'systemd-run is not on PATH, so no unit can outlive this command',
    short: 'systemd-run is not on PATH',
  },
  'unit-already-loaded': {
    full: 'an earlier one is still running in its unit',
    short: 'an earlier one is still running in its unit',
  },
  'unit-not-started': {
    full: 'the user service manager did not start its unit, and "systemd-run --user true" shows why',
    short: 'the user service manager did not start its unit',
  },
};

/**
 Milliseconds a caller waits to hear whether the unit started.

 Basis: measured here, `systemd-run --user` answered in 8 to 29 ms on 2026-11-21
 and in 9 to 17 ms on 2026-12-23 at a load average of 45. Ten times the longest
 of them still holds no create up noticeably.
 */
const ANSWER_WAIT_MS = 300;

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
 imageBakeUnitCouldNotStartLine({ refusal: 'no-script-path', subject: 'the bake' }); // 'the bake could not start: no mvm command script path is available here to run in a unit'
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

//region Answer of systemd-run

/**
 Waits until `systemd-run` ended and says whether it started the unit.

 @param child - running `systemd-run`, whose standard error is read

 @param rl - logger the words of a refusal report through

 @param subject - what this start is, in the sentence a refusal logs

 @returns whether the unit started, or why it did not

 @example
 ```ts
 const outcome = await answerOfSystemdRun({ child, rl, subject: 'the bake' });
 ```
 */
async function answerOfSystemdRun({
  child,
  rl,
  subject,
}: {
  readonly child: ChildProcessByStdio<null, null, Readable>;
  readonly rl: {
    readonly debug: (message: string,) => void;
  };
  readonly subject: string;
},): Promise<ImageBakeUnitStartOutcome> {
  /**
   Pieces of what `systemd-run` wrote on standard error.
   */
  const errorPieces: string[] = [];
  child.stderr
    .setEncoding('utf8',)
    .on(
    'data',
    function keepErrorPiece(piece: string,): void {
      errorPieces.push(piece,);
    },
    );
  try {
    /**
     Exit status and signal `systemd-run` ended with.
     */
    const ended: readonly unknown[] = await once(
      child,
      'close',
    );
    if (ended[0] === 0)
      return { started: true, };
    /**
     Words `systemd-run` gave for its refusal.
     */
    const words = errorPieces.join('',)
      .trim();
    rl.debug(`${subject} unit start was refused: ${words}`,);
    return {
      refusal: words.includes('was already loaded',) ? 'unit-already-loaded' : 'unit-not-started',
      started: false,
    };
  }
  catch (error: unknown) {
    rl.debug(`${subject} unit start failed: ${String(error)}`,);
    return {
      refusal: 'unit-not-started',
      started: false,
    };
  }
}

//endregion Answer of systemd-run

//region Starting

/**
 Starts one image bake as a transient user unit, never waiting for the bake and
 only a moment for `systemd-run`.

 `systemd-run` ends as soon as the unit started or was refused, so the caller
 can say truthfully whether a bake runs. A service manager too slow to answer in
 that moment holds no create up: the start goes on beside the caller and counts
 as started.

 The unit always runs at the lowest priority of a bake unit, so a bake nobody
 waits for gives way to the work beside it. A missing script path, a missing
 `systemd-run` or a refused unit is returned as a refusal rather than thrown,
 because no create fails when its bake could not start.

 @param answerWaitMs - milliseconds to wait for the answer of `systemd-run`

 @param entryArgs - arguments after this mvm script path, such as the hidden bake subcommand

 @param environment - variables the unit receives with `--setenv=`, in argument order

 @param limits - extra unit limits, such as the Windows bake's slice and properties

 @param rl - logger a failed or refused start reports through

 @param subject - what this start is, in the sentence such a start logs

 @param unitName - fixed transient unit name, without `.service`, whose name gives one bake per image

 @returns whether the bake's unit started, or the refusal that stopped it

 @example
 ```ts
 await startImageBakeInItsOwnUnit({ entryArgs: ['--backend', 'beam', 'bake-stored-image'], environment: { HOME: '/home/me' }, rl, subject: 'the Beam dev-tools template bake', unitName: 'mvm-beam-stored-image-bake' });
 ```
 */
export async function startImageBakeInItsOwnUnit({
  answerWaitMs = ANSWER_WAIT_MS,
  entryArgs,
  environment,
  limits,
  rl,
  subject,
  unitName,
}: {
  readonly answerWaitMs?: number;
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
   Script that runs the mvm command, which the unit starts.
   */
  const entry = await scriptOfTheMvmCommand();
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
   Detached `systemd-run` child, whose standard error says why a unit was refused.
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
      stdio: [
        'ignore',
        'ignore',
        'pipe',
      ],
    },
  );
  // A child and a pipe that keep nothing alive let this command end before a slow service manager answers.
  child.unref();
  if (child.stderr instanceof Socket)
    child.stderr
      .unref();
  /**
   Ends the wait once the answer came, so its timer does not hold this command open.
   */
  const waiting = new AbortController();
  /**
   Ends the wait when this function returns.
   */
  using _endOfWait = {
    [Symbol.dispose](): void {
      waiting.abort();
    },
  };
  return await Promise.race([
    answerOfSystemdRun({
      child,
      rl,
      subject,
    },),
    delay(
      answerWaitMs,
      { started: true, } as const,
      { signal: waiting.signal, },
    ),
  ],);
}

//endregion Starting
