/**
 The guardrail's small record of each session thread's previous tool call.

 One file per main thread or subagent, 184 bytes, replaced whole by an atomic rename.
 It also carries the answer this check gave for that call, which a second ask about the same call reads,
 and the transcript row kinds the thread has already been warned about,
 which make it longer by the kind's own name and keep one warning for each kind.
 A record is read only to judge the call that follows it,
 so one untouched for {@link RECORD_MAX_AGE_MS} is ignored and removed when a thread's first record is made;
 the folder never grows past the threads of one day.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import {
  createHash,
  randomUUID,
} from 'node:crypto';
import {
  mkdir,
  readdir,
  readFile,
  rename,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import { isReadonlyRecord, } from './guardrail-file-change.ts';

//region Constants

/**
 Module logger, so a record that cannot be pruned leaves one line on standard error.
 */
const loggerForRecords = tagged({ tag: 'guardrail-poll-record', },);

/**
 Age after which a record is neither read nor kept.

 Set by what the folder costs at that age,
 measured on this machine at 2026-12-02T23:28:19-05:00:
 50 threads (main-thread and subagent transcripts together) were written to in the day before,
 and a record is 184 bytes for a call whose `tool_use_id` has the shape a live session writes,
 measured on this machine on 2026-12-03 off the records one pipe test wrote,
 so a day of them is about 9 KB.
 A longer retention would hold files nothing reads:
 a record this old is treated as absent,
 because a thread that made no call for a day is not judged on a call it made a day ago.
 */
const RECORD_MAX_AGE_MS = 86_400_000;

/**
 Sentinel returned when a thread holds no record this check may use.
 */
const NO_RECORD: unique symbol = Symbol('guardrail poll record absent or too old to use',);

/**
 Sentinel returned when a record holds no answer this check can read.
 */
const NO_ANSWER: unique symbol = Symbol('guardrail poll record holds no answer',);

/**
 Suffix of a record file, which also marks a finished write.
 */
const RECORD_SUFFIX = '.json';

//endregion Constants

//region Types

/**
 The answer this check gave for one tool call.
 */
type PollAnswer = 'allowed' | 'denied';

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

  /**
   Kinds of transcript rows this thread has already been warned about,
   so one warning stands for each kind in a record's life.
   */
  readonly warnedKinds: readonly string[];

  /**
   What this check answered for that call, which a hook input naming the same `tool_use_id` is answered with.

   Absent in a record written before this answer was kept,
   and such a record answers no second ask: its call is judged again, as it was before.
   */
  readonly answered?: PollAnswer;
};

//endregion Types

//region Paths

/**
 Folder that holds the records, in the home folder's state area beside the other hooks' state.

 @returns absolute folder path

 @example
 ```ts
 recordFolder(); // => '<home>/.local/state/monochromatic/guardrail-poll'
 ```
 */
function recordFolder(): string {
  return join(
    homedir(),
    '.local',
    'state',
    'monochromatic',
    'guardrail-poll',
  );
}

/**
 Names a thread's record file from its session and subagent ids,
 hashed so that no id can carry a path.

 @param sessionId - `session_id` of the hook input

 @param agentId - `agent_id` of the hook input, absent on the main thread

 @returns file name inside {@link recordFolder}

 @example
 ```ts
 recordFileName({ sessionId: 's', agentId: undefined });
 ```
 */
function recordFileName({
  sessionId,
  agentId,
}: {
  readonly sessionId: string;
  readonly agentId: string | typeof NO_RECORD;
},): string {
  /**
   Text naming the thread, with an empty agent part for the main thread.
   */
  const threadKey = `${sessionId}\n${(agentId === NO_RECORD) ? '' : agentId}`;
  return `${createHash('sha256',)
    .update(threadKey,)
    .digest('hex',)}${RECORD_SUFFIX}`;
}

//endregion Paths

//region Reading

/**
 Reads one record's fields from parsed JSON.

 @param value - parsed record file content

 @returns the previous call, or {@link NO_RECORD} when the value is not one

 @example
 ```ts
 previousCallOf({ callKey: 'a', toolUseId: 'toolu_1', transcriptBytes: 12 });
 ```
 */
function previousCallOf(value: unknown,): PreviousCall | typeof NO_RECORD {
  if (!isReadonlyRecord(value,))
    return NO_RECORD;
  /**
   Digest of the previous call.
   */
  const {callKey} = value;
  /**
   `tool_use_id` of the previous call.
   */
  const {toolUseId} = value;
  /**
   Transcript size at the previous call's hook run.
   */
  const {transcriptBytes} = value;
  if (((typeof callKey) !== 'string') || ((typeof toolUseId) !== 'string'))
    return NO_RECORD;
  if (((typeof transcriptBytes) !== 'number') || (!Number.isSafeInteger(transcriptBytes,)))
    return NO_RECORD;
  /**
   The answer this check gave for that call, when the record holds one it can read.
   */
  const answered = answeredOf(value,);
  if (answered === NO_ANSWER)
    return {
      callKey,
      toolUseId,
      transcriptBytes,
      warnedKinds: warnedKindsOf(value,),
    };
  return {
    callKey,
    toolUseId,
    transcriptBytes,
    warnedKinds: warnedKindsOf(value,),
    answered,
  };
}

/**
 Reads the answer a record says this check gave for its call.

 @param value - parsed record file content

 @returns the answer the record holds, or {@link NO_ANSWER} when it holds none this check can read

 @example
 ```ts
 answeredOf({ answered: 'denied' }); // 'denied'
 ```
 */
function answeredOf(value: Readonly<Record<string, unknown>>,): PollAnswer | typeof NO_ANSWER {
  /**
   The record's own answer field.
   */
  const { answered } = value;
  if ((answered === 'allowed') || (answered === 'denied'))
    return answered;
  return NO_ANSWER;
}

/**
 Reads the row kinds a record says were already warned about.

 A record written before these kinds were kept holds none, and one whose field is not a list of strings
 keeps nothing from it: a warning given once per record is worth less than a record that is read.

 @param value - parsed record file content

 @returns the kinds the record holds, empty when it holds none this check can read

 @example
 ```ts
 warnedKindsOf({ warnedKinds: ['data-flow-records'] }); // ['data-flow-records']
 ```
 */
function warnedKindsOf(value: Readonly<Record<string, unknown>>,): readonly string[] {
  /**
   The record's own list of kinds.
   */
  const {warnedKinds} = value;
  if (!Array.isArray(warnedKinds,))
    return [];
  /**
   Kinds read from that list.
   */
  const kinds: string[] = [];
  for (const kind of warnedKinds) {
    if ((typeof kind) === 'string')
      kinds.push(kind,);
  }
  return kinds;
}

/**
 Reads a thread's previous call.

 @param path - record file path

 @returns the previous call, or {@link NO_RECORD} when there is none this check may use

 @example
 ```ts
 await readPreviousCall('/state/guardrail-poll/record.json');
 ```
 */
async function readPreviousCall(path: string,): Promise<PreviousCall | typeof NO_RECORD> {
  try {
    /**
     Record file's own metadata, whose write time tells whether it is still current.
     */
    const info = await stat(path,);
    if ((Date.now() - info.mtimeMs) > RECORD_MAX_AGE_MS)
      return NO_RECORD;
    return previousCallOf(
      JSON.parse(await readFile(
        path,
        'utf8',
      ),),
    );
  } catch (error) {
    // A missing, stale or half-written record is the thread's first call as far as this check can tell.
    loggerForRecords.debug(`no record read from ${path}: ${String(error,)}`,);
    return NO_RECORD;
  }
}

//endregion Reading

//region Writing

/**
 Removes one record when it is older than {@link RECORD_MAX_AGE_MS}.

 @param folder - folder holding the record

 @param name - file name inside that folder

 @example
 ```ts
 await removeStaleRecord({ folder: '/state/guardrail-poll', name: 'a.json' });
 ```
 */
async function removeStaleRecord({
  folder,
  name,
}: {
  readonly folder: string;
  readonly name: string;
},): Promise<void> {
  /**
   The record's own path.
   */
  const path = join(
    folder,
    name,
  );
  try {
    /**
     Record file's own metadata, whose write time tells whether it is stale.
     */
    const { mtimeMs, } = await stat(path,);
    if ((Date.now() - mtimeMs) <= RECORD_MAX_AGE_MS)
      return;
    await rm(
      path,
      { force: true, },
    );
  } catch (error) {
    // Another hook replaced, removed or renamed the file between the listing and this read: nothing to prune.
    loggerForRecords.debug(`record skipped while pruning: ${String(error,)}`,);
  }
}

/**
 Removes every record older than {@link RECORD_MAX_AGE_MS}.

 @param folder - record folder

 @example
 ```ts
 await pruneStaleRecords('/state/guardrail-poll');
 ```
 */
async function pruneStaleRecords(folder: string,): Promise<void> {
  /**
   Names listed in the record folder.
   */
  const names = await readdir(folder,);
  /**
   Record files among them, one work item per file.
   */
  const removals: Promise<void>[] = [];
  for (const name of names) {
    // A temporary file belongs to a writer that is renaming it right now.
    if (name.endsWith(RECORD_SUFFIX,))
      removals.push(removeStaleRecord({
        folder,
        name,
      },),);
  }
  await Promise.all(removals,);
}

/**
 Replaces a thread's record with its newest call.

 @param path - record file path

 @param isNewThread - whether no record existed, which also prunes stale ones

 @param call - the call to keep

 @example
 ```ts
 await writePreviousCall({ path: '/state/guardrail-poll/x.json', isNewThread: true, call });
 ```
 */
async function writePreviousCall({
  path,
  isNewThread,
  call,
}: {
  readonly path: string;
  readonly isNewThread: boolean;
  readonly call: PreviousCall;
},): Promise<void> {
  /**
   Folder the record lives in.
   */
  const folder = join(
    path,
    '..',
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  if (isNewThread)
    await pruneStaleRecords(folder,);
  /**
   Temporary file this writer fills before the rename that publishes it.
   */
  // A standing service judges two calls of one thread in different workers, so the process id alone can name one temporary file twice.
  const temporary = `${path}.${process.pid}.${randomUUID()}.tmp`;
  await writeFile(
    temporary,
    JSON.stringify(call,),
  );
  await rename(
    temporary,
    path,
  );
}

//endregion Writing

export type { PollAnswer, };
export type { PreviousCall, };

export {
  NO_RECORD,
  readPreviousCall,
  recordFileName,
  recordFolder,
  RECORD_MAX_AGE_MS,
  writePreviousCall,
};
