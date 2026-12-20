/**
 Executing a Google Cloud Run job and opening its answer.

 A Cloud Run job has no running container between calls: each `exec` starts one
 execution with the shell line as the job's one argument, waits for it to end,
 and reads its logs when the execution succeeded.

 @module
 */

import type { ExecResult, } from '../../exec.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import {
  NO_CONTAINER_ROUTE_RECORD,
  readContainerRouteRecord,
} from '../container-routes/route-store.ts';
import { runGcloud, } from '../gcloud/runner.ts';
import { isRecord, } from '../gcloud/record-fields.ts';
import { maskGcloudText, } from '../gcloud/masking.ts';
import {
  gcloudRunJobName,
  validateGcloudRunName,
} from './config.ts';
import { EXEC_TIMEOUT_MS, } from './create.ts';

//region Constants

/**
 Milliseconds one `gcloud beta run jobs logs read` may take.
 */
const LOG_READ_TIMEOUT_MS: number = 60_000;

/**
 Log entries read for one execution.
 */
const LOG_ENTRY_LIMIT: string = '1000';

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

//region Logs

/**
 Reads the text a successful job execution wrote from Cloud Run's logs.

 @param name - machine name without mvm's prefix

 @param region - region the job stands in

 @returns joined log text, or empty text when no log read answered

 @example
 ```ts
 const text = await gcloudRunLogsOf('dev-01', 'us-central1');
 ```
 */
async function gcloudRunLogsOf({
  name,
  region,
}: {
  readonly name: string;
  readonly region: string;
},): Promise<string> {
  /**
   What `gcloud beta run jobs logs read` answered.
   */
  const answer = await runGcloud({
    args: [
      'beta',
      'run',
      'jobs',
      'logs',
      'read',
      gcloudRunJobName(name,),
      `--region=${region}`,
      '--freshness=1m',
      '--order=asc',
      `--limit=${LOG_ENTRY_LIMIT}`,
    ],
    deadlineMs: LOG_READ_TIMEOUT_MS,
  },);
  if (answer.timedOut || (answer.status !== 0))
    return '';
  try {
    /**
     Parsed log entries.
     */
    const parsed: unknown = JSON.parse(answer.stdout,);
    if (!Array.isArray(parsed,))
      return '';
    /**
     Text lines read from the entries.
     */
    const lines: string[] = [];
    for (const entry of parsed) {
      if (!isRecord(entry,))
        continue;
      /**
       Plain text payload of one entry.
       */
      const payload = entry.textPayload;
      if ((typeof payload) === 'string')
        lines.push(payload,);
    }
    return lines.join('',);
  }
  catch (error: unknown) {
    return '';
  }
}

//endregion Logs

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
  words,
}: {
  readonly name: string;
  readonly standardInput?: 'end' | 'forward';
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
  const line = shellLineFromWords({
    osFamily: 'linux',
    words,
  },);
  if (line.includes(',',)) {
    throw new Error(
      'a Cloud Run job execution passes its command as one comma-separated flag value, so a shell line holding a comma cannot be passed through gcloud; run the work with a comma-free line or put it in a script inside the image',
    );
  }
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
  if ((executed.status !== undefined) && (executed.status !== 0)) {
    return {
      exitCode: executed.status,
      stderr: maskGcloudText({
        text: `${executed.stderr}${executed.stdout}`.trim(),
      },),
      stdout: '',
    };
  }
  return {
    exitCode: 0,
    stderr: '',
    stdout: await gcloudRunLogsOf({
      name,
      region,
    },),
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
