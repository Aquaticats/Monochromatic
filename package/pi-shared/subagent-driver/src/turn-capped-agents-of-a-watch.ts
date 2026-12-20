/**
 The newest rule of the agent watch: an agent whose newest attempt ended on its turn cap is sent back once by itself, and the
 attempts it was sent from are remembered so a second cap in a row is reported for the coordinator instead.

 The state is `sent-back-on-turn-cap.json`: one run name to the attempt number a send-back was sent from. A newest attempt of that
 name at that number or the one after it is left for the coordinator, as `wait-leaving-out-the-ended.py` did.

 @module
 */

import {
  readdir,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  errorCodeOf,
} from './error-code-of.ts';
import {
  SENT_BACK_ON_TURN_CAP_FILE_NAME,
  type ReadStateFile,
  sentBackOnTurnCapOf,
  stateFileIn,
  writeJsonStateWhole,
} from './agent-watch-state-files.ts';
import { runFoldersOfKey, } from './keys-and-twins-of-a-session.ts';
import {
  NotAnOrdinaryFileError,
  readOrdinaryFile,
} from './read-ordinary-file.ts';
import {
  fieldsOf,
  isRecord,
} from './read-pi-fields.ts';
import type { CommandOutput, } from './run-command.ts';
import { SUMMARY_FILE_NAME, } from './newest-finished-run-of-a-name.ts';
import { isoSecondsOf, } from './the-clock-a-reading-carries.ts';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The end reason a run writes when its turn cap ended it.
 */
const TURN_CAP_END_REASON = 'turn-cap';

/**
 How much of a failed send-back's output a line keeps, from its end.
 */
export const FAILURE_TEXT_CHARACTERS = 200;

/**
 A folder that has no summary, as a symbol so no folder can be mistaken for one.
 */
const NO_SUMMARY: unique symbol = Symbol('folder that has no summary');

/**
 One run folder that shares an ended key, with the timestamp of its summary.
 */
export type EndedFolder = {
  /**
   The folder's name.
   */
  readonly folder: string;

  /**
   The run's full name.
   */
  readonly name: string;

  /**
   The attempt's number.
   */
  readonly number: number;

  /**
   When the summary was last written, in milliseconds since the epoch.
   */
  readonly summaryMtimeMs: number;
};

/**
 Reads the newest finished attempt among the folders that share one ended key.

 @param folders - the entries of the runs folder

 @param key - the ended key or twin name

 @param runsFolder - the folder the driver writes one run folder per run into

 @returns the newest folder with a summary, or nothing when none has one

 @example
 ```ts
 const newest = await newestSummaryOfKey({ folders: ['a-1'], key: 'a', runsFolder: '/runs' },);
 ```
 */
export async function newestSummaryOfKey({
  folders,
  key,
  runsFolder,
}: {
  readonly folders: readonly string[];
  readonly key: string;
  readonly runsFolder: string;
},): Promise<{ readonly newest?: EndedFolder }> {
  /**
   The folders sharing this key.
   */
  const sharing = runFoldersOfKey({
    folders,
    key,
  },);
  /**
   Each sharing folder's summary timestamp, or {@link NO_SUMMARY} when no summary is there.
   */
  const timed = await Promise.all(sharing.map(async function summaryTime(folder,): Promise<EndedFolder | typeof NO_SUMMARY> {
    try {
      /**
       The summary's metadata.
       */
      const metadata = await stat(join(
        runsFolder,
        folder.folder,
        SUMMARY_FILE_NAME,
      ),);
      return {
        ...folder,
        summaryMtimeMs: metadata.mtimeMs,
      };
    }
    catch (error) {
      // A folder with no summary is a run that has not ended, which is no newest ended attempt.
      if (errorCodeOf(error,) === MISSING_PATH_CODE) {
        return NO_SUMMARY;
      }
      throw error;
    }
  },));
  /**
   The ending folders that have a summary.
   */
  const ended = timed.filter(function isFinished(folder: EndedFolder | typeof NO_SUMMARY,): folder is EndedFolder {
    return folder !== NO_SUMMARY;
  },);
  /**
   The one that finished last.
   */
  const newest = ended.reduce<{ readonly newest?: EndedFolder }>(
    function newestOf(
      latest,
      one,
    ) {
      if ((latest.newest === undefined) || (one.summaryMtimeMs
        > latest.newest
          .summaryMtimeMs)) {
        return { newest: one, };
      }
      return latest;
    },
    {},
  );
  return newest;
}

/**
 Reads one run summary's text, or empty text for a summary that is not there or is not an ordinary file.

 @param runsFolder - the folder the driver writes one run folder per run into

 @param folder - the run folder's name

 @returns the summary's text, or empty text

 @example
 ```ts
 const shown = await summaryTextOrEmpty({ runsFolder: '/runs', folder: 'a-1' },);
 ```
 */
async function summaryTextOrEmpty({
  runsFolder,
  folder,
}: {
  readonly runsFolder: string;
  readonly folder: string;
},): Promise<string> {
  try {
    return await readOrdinaryFile(join(
      runsFolder,
      folder,
      SUMMARY_FILE_NAME,
    ),);
  }
  catch (error) {
    // A summary that is not there or not an ordinary file names no end reason, as the scratch script's OSError answer did.
    if ((errorCodeOf(error,) === MISSING_PATH_CODE) || (error instanceof NotAnOrdinaryFileError)) {
      return '';
    }
    throw error;
  }
}

/**
 Reads the end reason a summary's JSON names, or empty text for text that is not whole JSON or names none.

 @param text - the summary's text

 @returns the end reason, or empty text

 @example
 ```ts
 const reason = endReasonInSummary('{"endReason":"turn-cap"}');
 ```
 */
function endReasonInSummary(text: string,): string {
  try {
    /**
     What the summary holds.
     */
    const parsed: unknown = JSON.parse(text,);
    if (!isRecord(parsed,)) {
      return '';
    }
    /**
     The summary's endReason field.
     */
    const { endReason, } = fieldsOf(parsed,);
    return ((typeof endReason) === 'string') ? endReason : '';
  }
  catch (_error: unknown) {
    // A summary cut halfway names no end reason, as the scratch script's ValueError answer did.
    return '';
  }
}

/**
 Reads the end reason one finished run's summary names.

 @param runsFolder - the folder the driver writes one run folder per run into

 @param folder - the run folder's name

 @returns the end reason, or empty text when the summary cannot be read or names none

 @example
 ```ts
 const reason = await endReasonOfSummary({ runsFolder: '/runs', folder: 'a-1' },);
 ```
 */
export async function endReasonOfSummary({
  runsFolder,
  folder,
}: {
  readonly runsFolder: string;
  readonly folder: string;
},): Promise<string> {
  /**
   The summary's text.
   */
  const shown = await summaryTextOrEmpty({
    runsFolder,
    folder,
  },);
  if (shown === '') {
    return '';
  }
  return endReasonInSummary(shown,);
}

/**
 What asking one send-back of a turn-capped agent answered.

 @param request - the run's full name and the new attempt's number

 @returns what the send-back command printed and how it ended

 @example
 ```ts
 const answer = await sendBack({ name: 'a', newRunNumber: 2 },);
 ```
 */
export type SendBackRunner = (request: {
  readonly name: string;
  readonly newRunNumber: number;
}) => Promise<CommandOutput>;

/**
 Sends back each ended key whose newest attempt stopped on its turn cap once, and returns the keys left for the coordinator.

 @param ended - the ended keys and twin names

 @param runsFolder - the folder the driver writes one run folder per run into

 @param stateFolder - the folder holding the session's state files

 @param now - the clock reading the sent-back line names

 @param sendBack - how one send-back is asked

 @returns the keys left for the coordinator and the notices to print

 @example
 ```ts
 const outcome = await sendBackTurnCappedAgents({ ended: ['a'], runsFolder: '/runs', stateFolder: '/state', now: new Date(), sendBack },);
 ```
 */
export async function sendBackTurnCappedAgents({
  ended,
  runsFolder,
  stateFolder,
  now,
  sendBack,
  readStateFile,
}: {
  readonly ended: readonly string[];
  readonly runsFolder: string;
  readonly stateFolder: string;
  readonly now: Date;
  readonly sendBack: SendBackRunner;
  readonly readStateFile?: ReadStateFile;
},): Promise<{
  readonly left: readonly string[];
  readonly notices: readonly string[];
}> {
  /**
   The entries of the runs folder, or none for a folder that is not there yet.
   */
  const folders = await entriesOrNothingIn(runsFolder,);
  /**
   The send-backs sent from so far, by run name.
   */
  const sentPath = stateFileIn({
    folder: stateFolder,
    name: SENT_BACK_ON_TURN_CAP_FILE_NAME,
  },);
  /**
   The attempt numbers this watch has already sent from.
   */
  const sent: Record<string, number> = { ...await sentBackOnTurnCapOf(sentPath, readStateFile,), };
  /**
   The keys left for the coordinator.
   */
  const left: string[] = [];
  /**
   The lines to print as they happen.
   */
  const notices: string[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- one ended key is judged and sent back before the next, and its state is written
     before the next key is read; see doc/lint/sequential-awaits.md. */
  for (const key of ended) {
    /**
     The newest finished attempt sharing this key.
     */
    const { newest, } = await newestSummaryOfKey({
      folders,
      key,
      runsFolder,
    },);
    if (newest === undefined) {
      left.push(key,);
      continue;
    }
    /**
     How that attempt ended.
     */
    const reason = await endReasonOfSummary({
      runsFolder,
      folder: newest.folder,
    },);
    /**
     The attempt this name was last sent from, when it was sent from once before.
     */
    const sentFrom = sent[newest.name];
    if ((reason !== TURN_CAP_END_REASON) || ((sentFrom !== undefined) && (newest.number <= (sentFrom + 1)))) {
      left.push(key,);
      continue;
    }
    /**
     What the send-back answered.
     */
    const answer = await sendBack({
      name: newest.name,
      newRunNumber: newest.number + 1,
    },);
    if ((answer.status !== 0) || (!answer.stdout
      .includes('exit 0',))) {
      left.push(key,);
      /**
       The output the failure notice keeps, from the end of it.
       */
      const said = `${answer.stdout}${answer.stderr}`.trim()
        .slice(-FAILURE_TEXT_CHARACTERS,);
      notices.push(`TURN-CAP SEND-BACK FAILED ${newest.name} ${said}`,);
      continue;
    }
    sent[newest.name] = newest.number;
    await writeJsonStateWhole({
      file: sentPath,
      value: sent,
    },);
    notices.push(`SENT BACK ON TURN CAP ${newest.name} as run ${String(newest.number + 1,)} ${isoSecondsOf(now,)}`,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return {
    left,
    notices,
  };
}

/**
 Reads the entries of a runs folder, or none for a folder that is not there.

 @param runsFolder - the folder to list

 @returns its entries, or none

 @example
 ```ts
 const entries = await entriesOrNothingIn('/runs',);
 ```
 */
async function entriesOrNothingIn(runsFolder: string,): Promise<readonly string[]> {
  try {
    return await readdir(runsFolder,);
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return [];
    }
    throw error;
  }
}
