/**
 The guardrail's small record of each session thread's previous tool call.

 One file per main thread or subagent, a few hundred bytes, replaced whole by an atomic rename.
 Files untouched for {@link RECORD_MAX_AGE_MS} are removed when a thread's first record is made,
 so the folder never grows past the threads of one day.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  mkdir,
  readdir,
  readFile,
  rename,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

/**
 Module logger for records the pruning cannot read.
 */
const loggerForRecords = tagged({ tag: 'guardrail-poll-record', },);

/**
 What the hook remembers of a thread's previous tool call.
 */
type PreviousCall = {
  /**
   Digest of the previous call's tool and whole input.
   */
  readonly callKey: string;

  /**
   `tool_use_id` of the previous call, which names its own rows in the transcript.
   */
  readonly toolUseId: string;

  /**
   Byte size of the thread's transcript when the previous call's hook ran.
   */
  readonly transcriptBytes: number;
};

/**
 Age after which a record is stale:
 a poll loop touches its record every few seconds at most,
 so a record untouched for a day belongs to a thread that is over (owner's rule `RPQ` bounds loops to five seconds).
 */
const RECORD_MAX_AGE_MS = 86_400_000;

/**
 Folder that holds the records, under the home folder's state area beside the other hooks' state.

 @returns absolute folder path

 @example
 ```ts
 recordFolder(); // => '<home>/.local/state/monochromatic/guardrail-poll'
 ```
 */
function recordFolder(): string {
  return join(homedir(), '.local', 'state', 'monochromatic', 'guardrail-poll',);
}

/**
 Names a thread's record file from its session and subagent ids,
 hashed so that no id can carry a path.

 @param thread - session and subagent ids of the call
 @param thread.sessionId - `session_id` of the hook input
 @param thread.agentId - `agent_id` of the hook input, absent on the main thread

 @returns file name inside {@link recordFolder}

 @example
 ```ts
 recordFileName({ sessionId: 's', agentId: undefined });
 ```
 */
function recordFileName(
  { sessionId, agentId, }: { readonly sessionId: string; readonly agentId: string | undefined; },
): string {
  return `${createHash('sha256',).update(`${sessionId}\n${agentId ?? ''}`,).digest('hex',)}.json`;
}

/**
 Reads a thread's previous call.

 @param path - record file path

 @returns the previous call, or `undefined` when no usable record exists

 @example
 ```ts
 await readPreviousCall('/state/record.json');
 ```
 */
async function readPreviousCall(path: string,): Promise<PreviousCall | undefined> {
  try {
    // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- file written by this module's own writer
    return JSON.parse(await readFile(path, 'utf8',),) as PreviousCall;
  } catch {
    // A missing or half-written record is the thread's first call as far as this check can tell.
    return undefined;
  }
}

/**
 Removes records untouched for {@link RECORD_MAX_AGE_MS}.

 @param folder - record folder

 @example
 ```ts
 await pruneStaleRecords('/state/guardrail-poll');
 ```
 */
async function pruneStaleRecords(folder: string,): Promise<void> {
  for (const name of await readdir(folder,)) {
    // A temporary file belongs to a writer that is renaming it right now.
    if (!name.endsWith('.json',))
      continue;
    const path = join(folder, name,);
    try {
      // eslint-disable-next-line no-await-in-loop -- one small folder, once per new thread
      const { mtimeMs, } = await stat(path,);
      if (Date.now() - mtimeMs > RECORD_MAX_AGE_MS)
        // eslint-disable-next-line no-await-in-loop -- same
        await rm(path, { force: true, },);
    } catch (error) {
      // Another hook replaced or removed the file between the listing and the read: nothing to prune.
      loggerForRecords.debug(`record skipped while pruning: ${String(error,)}`,);
    }
  }
}

/**
 Replaces a thread's record with its newest call.

 @param write - record file path, whether the thread is new, and the call to keep
 @param write.path - record file path
 @param write.isNewThread - true when no record existed, which also prunes stale ones
 @param write.call - the call to keep

 @example
 ```ts
 await writePreviousCall({ path: '/state/guardrail-poll/x.json', isNewThread: true, call });
 ```
 */
async function writePreviousCall(
  { path, isNewThread, call, }: {
    readonly path: string;
    readonly isNewThread: boolean;
    readonly call: PreviousCall;
  },
): Promise<void> {
  const folder = join(path, '..',);
  await mkdir(folder, { recursive: true, },);
  if (isNewThread)
    await pruneStaleRecords(folder,);
  const temporary = `${path}.${process.pid}.tmp`;
  await writeFile(temporary, JSON.stringify(call,),);
  await rename(temporary, path,);
}

export type { PreviousCall, };

export {
  readPreviousCall,
  recordFileName,
  recordFolder,
  RECORD_MAX_AGE_MS,
  writePreviousCall,
};
