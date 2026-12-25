/**
 Running the `gcloud` command and resolving the project every operation runs in.

 One runner starts the command with a JSON standard output and an optional
 deadline, and answers its status and both streams. The provider's identifiers,
 project id, account names, addresses, UUIDs and links never travel further:
 masking lives in `./masking.ts`, and a project id is reduced to its first two
 characters and an ellipsis, as `bl...`.

 @module
 */

import { AsyncLocalStorage, } from 'node:async_hooks';

import nanoSpawn, { SubprocessError, } from 'nano-spawn';

import {
  ExecutableNotFoundError,
  isMissingExecutable,
} from '../../spawn-errors.ts';
import {
  GCLOUD_PROJECT_ENV,
  GCLOUD_REMEDY,
  gcloudCommand,
  gcloudProjectOverride,
  LIST_TIMEOUT_MS,
} from './config.ts';
import { shortProjectForm, } from './masking.ts';

//region Constants

/**
 Shortest valid Google Cloud project id, in characters.
 */
const PROJECT_ID_MIN_LENGTH = 6;

/**
 Longest valid Google Cloud project id, in characters.
 */
const PROJECT_ID_MAX_LENGTH = 30;

//endregion Constants

//region Signal reach

/**
 Set for the work whose `gcloud` commands stand in a process group of their own.
 */
const signalReach = new AsyncLocalStorage<boolean>();

/**
 Runs work whose `gcloud` commands a signal sent to this process's group does
 not reach: the interrupt a terminal sends to every process of the group would
 otherwise end the command that removes a machine or a disk. A service
 manager's stop signals every process of its unit and still reaches them.

 @param work - work whose commands are kept out of reach

 @returns what the work answers

 @example
 ```ts
 await runGcloudOutOfSignalReach(async () => await deleteGcloudRunCommitDisk({ diskName, project, zone }));
 ```
 */
export async function runGcloudOutOfSignalReach<const Answer,>(
  work: () => Promise<Answer>,
): Promise<Answer> {
  return await signalReach.run(
    true,
    work,
  );
}

//endregion Signal reach

//region Running

/**
 What one run of the `gcloud` command answered.

 @example
 ```ts
 const answer: GcloudAnswer = { status: 0, stderr: '', stdout: '[]', timedOut: false };
 ```
 */
export type GcloudAnswer = {
  /**
   Exit status, or absent when the command did not end by itself (a signal, or
   the deadline stopped it).
   */
  readonly status?: number;
  /**
   Everything the command wrote on standard output.
   */
  readonly stdout: string;
  /**
   Everything the command wrote on standard error.
   */
  readonly stderr: string;
  /**
   Signal that ended the command, absent when it ended by itself.
   */
  readonly signalName?: string;
  /**
   Whether this call's deadline or abort signal ended the command.
   */
  readonly timedOut: boolean;
};

/**
 Turns a nano-spawn failure into a gcloud answer, keeping the exit status and
 both streams, or throws when the executable itself could not be started.

 @param error - rejection from nano-spawn

 @param executable - the configured executable, named when it is missing

 @returns the answer the failed command gave

 @throws {@link ExecutableNotFoundError} when the executable is missing

 @example
 ```ts
 const answer = failureAnswer({ error, executable: 'gcloud' });
 ```
 */
function failureAnswer({
  error,
  executable,
}: {
  readonly error: unknown;
  readonly executable: string;
},): GcloudAnswer {
  if (isMissingExecutable(error,)) {
    throw new ExecutableNotFoundError({
      cause: error,
      executable,
      remedy: GCLOUD_REMEDY,
    },);
  }
  if (error instanceof SubprocessError) {
    return {
      stderr: error.stderr,
      stdout: error.stdout,
      ...(error.exitCode === undefined ? {} : { status: error.exitCode, }),
      ...(error.signalName === undefined ? {} : { signalName: error.signalName, }),
      timedOut: error.isCanceled,
    };
  }
  throw error;
}

/**
 Runs the `gcloud` command, captures both streams, and bounds the wait with a
 deadline and an optional abort signal. A command kept out of a signal's reach
 that a signal ended all the same is run again.

 @param run - words after the executable's own, the deadline, whether
 `--format=json` is added (the default for every compute command), whether this
 process's standard input is read, and the abort signal

 @returns the status and both streams

 @throws {@link ExecutableNotFoundError} when the `gcloud` command cannot be started

 @example
 ```ts
 const answer = await runGcloud({ args: ['compute', 'instances', 'list'], deadlineMs: 60_000 });
 ```
 */
export async function runGcloud(run: GcloudRun,): Promise<GcloudAnswer> {
  /**
   What the command answered last.
   */
  let answer = await runGcloudOnce(run,);
  // A process group of its own is joined only after the process starts, so a signal sent to this group in that
  // moment still ends the command. Such a command is run again: it was never meant to be reached.
  for (let again = 0; again < SIGNALLED_STARTS; again += 1) {
    if ((signalReach.getStore() !== true)
      || (answer.status !== undefined)
      || answer.timedOut)
      break;
    // oxlint-disable-next-line no-await-in-loop -- one run at a time of the same command
    answer = await runGcloudOnce(run,);
  }
  return answer;
}

/**
 Times a command kept out of reach is run again after a signal ended it.
 */
const SIGNALLED_STARTS = 3;

/**
 What one run of the `gcloud` command is asked with.
 */
type GcloudRun = {
  readonly args: readonly string[];
  readonly deadlineMs?: number;
  readonly formatJson?: boolean;
  readonly forwardStdin?: boolean;
  readonly input?: string;
  readonly signal?: AbortSignal;
};

/**
 Runs the command once.

 @param args - words after the executable's own

 @param deadlineMs - milliseconds the command may run, or omitted for no bound

 @param formatJson - whether `--format=json` is added

 @param forwardStdin - whether the command reads this process's standard input

 @param input - text handed to the command's standard input, when any

 @param signal - abort signal that stops the command

 @returns the status and both streams

 @throws {@link ExecutableNotFoundError} when the command cannot be started
 */
async function runGcloudOnce({
  args,
  deadlineMs,
  formatJson = true,
  forwardStdin = false,
  input,
  signal,
}: GcloudRun,): Promise<GcloudAnswer> {
  /**
   Command mvm runs for Google Cloud, read at call time.
   */
  const [executable, ...leading] = gcloudCommand();
  // The deadline is an abort signal of this call's own, not nano-spawn's `timeout`: nano-spawn's `isCanceled` tells of
  // an abort signal alone, so a command that `timeout` ended read as one nothing had stopped.
  /**
   What may end the command before it ends by itself: the caller's signal and the deadline.
   */
  const ends = [
    ...((signal === undefined) ? [] : [signal,]),
    ...((deadlineMs === undefined) ? [] : [AbortSignal.timeout(deadlineMs,),]),
  ];
  try {
    /**
     What the successful command printed.
     */
    const result = await nanoSpawn(
      executable,
      [
        ...leading,
        ...args,
        ...((formatJson) ? ['--format=json',] : []),
      ],
      {
        ...((input === undefined)
          ? { stdin: forwardStdin ? 'inherit' : 'ignore', }
          : { input, }),
        detached: signalReach.getStore() === true,
        ...(deadlineMs === undefined ? {} : { killSignal: 'SIGKILL' as const, }),
        ...((ends.length === 0) ? {} : { signal: AbortSignal.any(ends,), }),
      },
    );
    return {
      stderr: result.stderr,
      status: 0,
      stdout: result.stdout,
      timedOut: false,
    };
  }
  catch (error: unknown) {
    return failureAnswer({
      error,
      executable,
    },);
  }
}

//endregion Running

//region Project

/**
 The project a Google Cloud operation runs in, together with the masked form
 its diagnostics print and the `--project` argument its commands carry.

 @example
 ```ts
 const project = await resolveGcloudProject();
 ```
 */
export type GcloudProject = {
  /**
   Project id, never printed.
   */
  readonly id: string;
  /**
   Masked form every message prints instead of the id, as `bl...`.
   */
  readonly shortForm: string;
  /**
   `--project` argument when the caller named the project through
   {@link GCLOUD_PROJECT_ENV}, empty when `gcloud`'s configured project is used.
   */
  readonly projectArgs: readonly string[];
};

/**
 Whether `value` has the shape of a Google Cloud project id: 6 to 30 lowercase
 letters, digits and hyphens, starting with a lowercase letter and ending with a
 letter or digit.

 @param value - candidate project id

 @returns whether the value has the project id shape

 @example
 ```ts
 looksLikeGcloudProjectId('blue-example-project'); // true
 looksLikeGcloudProjectId('BAD'); // false
 ```
 */
function looksLikeGcloudProjectId(value: string,): boolean {
  if ((value.length < PROJECT_ID_MIN_LENGTH) || (value.length > PROJECT_ID_MAX_LENGTH))
    return false;
  /**
   Characters of the value.
   */
  const chars = value.split('',);
  if (!chars.every(function projectChar(c,) {
    return ((c >= 'a') && (c <= 'z'))
      || ((c >= '0') && (c <= '9'))
      || (c === '-');
  },)) {
    return false;
  }
  if ((!((chars.at(0,) ?? '') >= 'a'))
    || (!((chars.at(0,) ?? '') <= 'z'))) {
    return false;
  }
  return !value.endsWith('-',);
}

/**
 Builds the project record for one id.

 @param id - validated project id

 @param namedByCaller - whether {@link GCLOUD_PROJECT_ENV} named it, which
 makes every command carry `--project`

 @returns the project record

 @example
 ```ts
 const project = projectRecord({ id: 'blue-example-project', namedByCaller: false });
 ```
 */
function projectRecord({
  id,
  namedByCaller,
}: {
  readonly id: string;
  readonly namedByCaller: boolean;
},): GcloudProject {
  return {
    id,
    projectArgs: namedByCaller ? [`--project=${id}`,] : [],
    shortForm: shortProjectForm(id,),
  };
}

/**
 The `--project` words every command carries, known without asking `gcloud`:
 the named project's when {@link GCLOUD_PROJECT_ENV} names one, none when
 `gcloud`'s configured project is used.

 @returns the words

 @throws Error when the variable names no valid project id

 @example
 ```ts
 const projectArgs = namedGcloudProjectArgs();
 ```
 */
export function namedGcloudProjectArgs(): readonly string[] {
  /**
   Project id the environment names, empty when it names none.
   */
  const override = gcloudProjectOverride();
  if (override === '')
    return [];
  if (!looksLikeGcloudProjectId(override,)) {
    throw new Error(
      `${GCLOUD_PROJECT_ENV} does not name a Google Cloud project id: a project id is 6 to 30 lowercase letters, digits and hyphens, begins with a letter and ends with a letter or digit`,
    );
  }
  return [`--project=${override}`,];
}

/**
 Resolves the Google Cloud project every operation runs in: the id named by
 {@link GCLOUD_PROJECT_ENV} when the environment names one, otherwise the
 project `gcloud` itself is configured with.

 The project id never appears in a thrown message: the failure names the
 variable and the `gcloud config set project` command instead.

 @returns the project record

 @throws Error when the environment names no valid project id and `gcloud`
 answers no usable one

 @example
 ```ts
 const project = await resolveGcloudProject();
 ```
 */
export async function resolveGcloudProject(): Promise<GcloudProject> {
  /**
   Project id the environment names, empty when it names none.
   */
  const override = gcloudProjectOverride();
  if (override !== '') {
    namedGcloudProjectArgs();
    return projectRecord({
      id: override,
      namedByCaller: true,
    },);
  }
  /**
   What `gcloud config get-value project` answered.
   */
  const answer = await runGcloud({
    args: [
      'config',
      'get-value',
      'project',
    ],
    deadlineMs: LIST_TIMEOUT_MS,
    formatJson: false,
  },);
  if (answer.timedOut) {
    throw new Error(
      `the gcloud command for config get-value project did not finish before its ${String(LIST_TIMEOUT_MS,)}ms deadline`,
    );
  }
  if ((answer.status !== undefined) && (answer.status !== 0)) {
    throw new Error(
      `no Google Cloud project could be read from gcloud: the gcloud command for config get-value project exited ${String(answer.status,)}. Set ${GCLOUD_PROJECT_ENV}, or run \`gcloud config set project <PROJECT_ID>\`, and try again`,
    );
  }
  /**
   Trimmed project id gcloud printed.
   */
  const printed = answer.stdout
    .trim();
  if (!looksLikeGcloudProjectId(printed,)) {
    throw new Error(
      `no Google Cloud project is configured: set ${GCLOUD_PROJECT_ENV} to a project id, or run \`gcloud config set project <PROJECT_ID>\`, and try again`,
    );
  }
  return projectRecord({
    id: printed,
    namedByCaller: false,
  },);
}

//endregion Project
