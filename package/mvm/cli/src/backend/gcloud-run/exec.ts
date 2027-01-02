/**
 Executing a Google Cloud Run job and opening its answer.

 A Cloud Run job has no running container between calls: each `exec` starts one
 execution with the shell line as the job's one argument, waits for it to end,
 and reads what the command printed and its exit code from Cloud Logging.

 @module
 */

import type { ExecResult, } from '../../exec.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import { lineOnRunCommitMachine, } from '../../run-commit-machine-file.ts';
import {
  NO_CONTAINER_ROUTE_RECORD,
  readContainerRouteRecord,
} from '../container-routes/route-store.ts';
import { runGcloud, } from '../gcloud-command-runner.ts';
import { maskGcloudText, } from '../gcloud-command-masking.ts';
import {
  gcloudRunJobName,
  validateGcloudRunName,
} from './config.ts';
import { EXEC_TIMEOUT_MS, } from './create.ts';
import { readExecutionOutput, } from './what-an-execution-printed.ts';

//region Constants

/**
 Words `gcloud run jobs execute --wait` prints when the execution started and ended badly. Without them the execution
 never started, so no log holds its output.
 */
const EXECUTION_FAILED_WORDS: string = 'The execution failed';

//endregion Constants

//region Record

/**
 Reads the recorded region of one Cloud Run job.

 @param name - machine name without mvm's prefix

 @returns region the job was deployed in

 @throws Error when no record stands for the name

 @example
 ```ts
 const region = await gcloudRunRegionOf('dev-01');
 ```
 */
export async function gcloudRunRegionOf(name: string,): Promise<string> {
  validateGcloudRunName(name,);
  /**
   Record the route wrote at create.
   */
  const record = await readContainerRouteRecord({
    name,
    route: 'gcloud-run',
  },);
  if ((record === NO_CONTAINER_ROUTE_RECORD) || (record.region === undefined)) {
    throw new Error(
      `no Cloud Run job record stands for ${name} on this host; create one with mvm --backend gcloud-run create ${name}`,
    );
  }
  return record.region;
}

//endregion Record

//region Exec

/**
 Runs one shell line as one execution of a Cloud Run job.

 @param name - machine name without mvm's prefix

 @param words - words the caller gave, one a shell line or several an argv

 @param standardInput - whether the command may read this process's input

 @returns captured output and exit status

 @throws Error when no record routes the job or the line holds a comma Cloud Run's list flag cannot carry

 @example
 ```ts
 await gcloudRunExec({ name: 'dev-01', words: ['true'] });
 ```
 */
export async function gcloudRunExec({
  name,
  standardInput = 'end',
  startWhereRunWorked,
  words,
}: {
  readonly name: string;
  readonly standardInput?: 'end' | 'forward';
  readonly startWhereRunWorked?: boolean;
  readonly words: readonly string[];
},): Promise<ExecResult> {
  if (standardInput === 'forward') {
    throw new Error(
      'a Cloud Run job execution takes no input from this process, so mvm cannot forward standard input to it',
    );
  }
  /**
   Region the job stands in.
   */
  const region = await gcloudRunRegionOf(name,);
  /**
   Shell line this execution runs.
   */
  const callerLine = shellLineFromWords({
    osFamily: 'linux',
    words,
  },);
  /**
   Line the job's shell reads: the caller's line, or one starting where a
   `run-commit` machine's command worked.
   */
  const line = (startWhereRunWorked === true) ? lineOnRunCommitMachine(callerLine,) : callerLine;
  if (line.includes(',',)) {
    throw new Error(
      'a Cloud Run job execution passes its command as one comma-separated flag value, so a shell line holding a comma cannot be passed through gcloud; run the work with a comma-free line or put it in a script inside the image',
    );
  }
  /**
   Moment just before the execution was asked for, which its log entries follow.
   */
  const since = new Date();
  /**
   What `gcloud run jobs execute --wait` answered.
   */
  const executed = await runGcloud({
    args: [
      'run',
      'jobs',
      'execute',
      gcloudRunJobName(name,),
      `--region=${region}`,
      `--args=${line}`,
      '--wait',
      '--quiet',
    ],
    deadlineMs: EXEC_TIMEOUT_MS,
  },);
  if (executed.timedOut) {
    throw new Error(
      `gcloud run jobs execute ${name} did not finish before its deadline`,
    );
  }
  /**
   What gcloud itself said, without the account's identifiers.
   */
  const gcloudSaid = maskGcloudText({
    text: `${executed.stderr}${executed.stdout}`.trim(),
  },);
  /**
   gcloud's own status and error output.
   */
  const {
    status,
    stderr: gcloudError,
  } = executed;
  /**
   Whether the command ran and ended badly, which is when a log holds what it printed.
   */
  const ranAndFailed = gcloudError.includes(EXECUTION_FAILED_WORDS,);
  if ((status !== 0) && (!ranAndFailed)) {
    return {
      exitCode: status ?? 1,
      stderr: gcloudSaid,
      stdout: '',
    };
  }
  /**
   What the command printed.
   */
  const output = await readExecutionOutput({
    name,
    region,
    since,
  },);
  if (status === 0) {
    return {
      exitCode: 0,
      stderr: output.stderr,
      stdout: output.stdout,
    };
  }
  return {
    exitCode: output
      .exitCode
      ?? status
      ?? 1,
    // Cloud Run names no exit code when it stopped the container itself, and gcloud's words are then the only answer.
    stderr: (output.exitCode === undefined) ? `${output.stderr}${gcloudSaid}` : output.stderr,
    stdout: output.stdout,
  };
}

/**
 Opens an interactive shell in a Cloud Run job, which has none.

 @param name - machine name without mvm's prefix

 @throws Error naming the reason and the command that runs one execution

 @example
 ```ts
 await gcloudRunShell({ name: 'dev-01' });
 ```
 */
export function gcloudRunShell({ name, }: { readonly name: string; },): Promise<void> {
  throw new Error(
    `a Google Cloud Run job runs one execution at a time and has no shell to attach to; run a command with \`mvm --backend gcloud-run exec ${name} -- <command>\``,
  );
}

/**
 Refuses file transfer to a Cloud Run job, which has no running filesystem to
 push into or pull from.

 @param name - machine name without mvm's prefix

 @returns never returns, because it always throws

 @throws Error always, naming the reason

 @example
 ```ts
 await gcloudRunPush({ name: 'dev-01' });
 ```
 */
export function gcloudRunPush({ name, }: { readonly name: string; },): Promise<string> {
  throw new Error(
    `a Google Cloud Run job has no running filesystem between executions, so mvm cannot push a file to ${name}; bake the file into the image or have the job read it from a bucket`,
  );
}

/**
 Refuses file transfer out of a Cloud Run job, which has no running filesystem
 to pull from.

 @param guestPath - path the caller named

 @returns never returns, because it always throws

 @throws Error always, naming the reason

 @example
 ```ts
 await gcloudRunPull({ guestPath: '/tmp/a' });
 ```
 */
export function gcloudRunPull({ guestPath, }: { readonly guestPath: string; },): Promise<Buffer> {
  throw new Error(
    `a Google Cloud Run job has no running filesystem between executions, so mvm cannot pull ${guestPath}; have the job write it to a bucket`,
  );
}
