/**
 One look of the agent watch: which agents the session's keys and the manager's listing show as ended (including twin names), which
 are sent back or left for the coordinator on their turn cap, which have gone silent and which have a program spinning.

 The look reads the session's state folder, the runs folder, the manager's listing and `ps`, and writes the watch's state files
 only once a line is printed for them.

 @module
 */

import {
  ENDED_NOT_MERGED_FILE_NAME,
  HANDLED_FILE_NAME,
  KEYS_FILE_NAME,
  SILENT_TOLD_FILE_NAME,
  SPINNING_TOLD_FILE_NAME,
  type ReadStateFile,
  handledEntriesOf,
  silentToldOf,
  spinningToldOf,
  stateFileIn,
  wordsOfStateFile,
  writeJsonStateWhole,
} from './agent-watch-state-files.ts';
import {
  endedKeysOf,
  handledLeaveOf,
  twinNamesOf,
} from './keys-and-twins-of-a-session.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import {
  silentLinesOf,
  spinningLinesOf,
} from './silent-and-spinning-agents.ts';
import { isoSecondsOf, } from './the-clock-a-reading-carries.ts';
import {
  type SendBackRunner,
  sendBackTurnCappedAgents,
} from './turn-capped-agents-of-a-watch.ts';
import type { AgentWatchLook, } from './wait-for-agent-findings.ts';

//region Constants

/**
 The variable that names the folder holding the machine's process records, `/proc` here.
 */
export const PROCESS_FOLDER_VARIABLE = 'PI_RUNS_PROCESS_FOLDER';

/**
 The folder the process records are read from when the environment names none.
 */
export const DEFAULT_PROCESS_FOLDER = '/proc';

/**
 The words the manager is asked for its active units, as the scratch script asked.
 */
const LISTED_UNITS_WORDS: readonly string[] = [
  '--user',
  '--no-ask-password',
  'list-units',
  '--no-legend',
  '--plain',
  '--state=active,activating,deactivating',
  'pi-*.service',
  'launch-*.service',
];

/**
 The words `ps` is asked for the programs that may be spinning, as the scratch script asked.
 */
const SPINNING_PS_WORDS: readonly string[] = [
  '-eo',
  'pid=,etimes=,cputimes=,comm=',
];

/**
 How long one look's questions of the machine may take, in milliseconds.
 */
const LOOK_COMMAND_TIMEOUT_MILLISECONDS = 30_000;

//endregion Constants

/**
 What one look reads and asks.
 */
export type AgentWatchLookRequest = {
  /**
   The folder holding the session's keys and state files.
   */
  readonly stateFolder: string;

  /**
   The folder the runs live in.
   */
  readonly runsFolder: string;

  /**
   The folder holding the machine's process records.
   */
  readonly processFolder: string;

  /**
   The folder the watch runs in, which the manager and `ps` run in.
   */
  readonly checkoutFolder: string;

  /**
   How one send-back of a turn-capped agent is asked.
   */
  readonly sendBack: SendBackRunner;

  /**
   How one of the watch's own state files is read, which a test replaces with a slow or failing read; the real reader by default.
   */
  readonly readStateFile?: ReadStateFile;
};

/**
 Takes one look at the session's agents.

 @param stateFolder - the folder holding the session's keys and state files

 @param runsFolder - the folder the runs live in

 @param processFolder - the folder holding the machine's process records

 @param checkoutFolder - the folder the watch runs in, which the manager and `ps` run in

 @param sendBack - how one send-back of a turn-capped agent is asked

 @returns the lines to act on and the notices to print now

 @example
 ```ts
 const found = await agentWatchLook({ stateFolder: '/state', runsFolder: '/runs', processFolder: '/proc', checkoutFolder: '/repo', sendBack },);
 ```
 */
export async function agentWatchLook({
  stateFolder,
  runsFolder,
  processFolder,
  checkoutFolder,
  sendBack,
  readStateFile,
}: AgentWatchLookRequest,): Promise<AgentWatchLook> {
  /**
   The clock reading this look is taken at.
   */
  const nowMs = Date.now();
  /**
   The clock reading as a date the lines print.
   */
  const now = new Date(nowMs,);
  /**
   What the manager printed for the active units.
   */
  const listed = await runCommandWithChildProcess({
    command: 'systemctl',
    words: LISTED_UNITS_WORDS,
    folder: checkoutFolder,
    timeoutMilliseconds: LOOK_COMMAND_TIMEOUT_MILLISECONDS,
  },);
  /**
   Whether the manager answered, which decides whether ended and silent agents are judged at all.
   */
  const hasListing = listed.status === 0;
  /**
   What the manager printed, or empty text when it did not answer.
   */
  const unitsText = hasListing ? listed.stdout : '';
  /**
   The keys file, the handled file and the not-yet-merged file.
   */
  const [keys, handled, leftForMerge,] = await Promise.all([
    wordsOfStateFile(
      stateFileIn({
        folder: stateFolder,
        name: KEYS_FILE_NAME,
      },),
      readStateFile,
    ),
    handledEntriesOf(
      stateFileIn({
        folder: stateFolder,
        name: HANDLED_FILE_NAME,
      },),
      readStateFile,
    ),
    wordsOfStateFile(
      stateFileIn({
        folder: stateFolder,
        name: ENDED_NOT_MERGED_FILE_NAME,
      },),
      readStateFile,
    ),
  ],);
  /**
   The handled keys and names that still name the newest run of their name.
   */
  const handledLeave = await handledLeaveOf({
    handled,
    runsFolder,
  },);
  /**
   The keys the session leaves alone.
   */
  const leave = new Set([
    ...handledLeave,
    ...leftForMerge,
  ],);
  /**
   The ended keys and twin names the manager's listing shows.
   */
  const ended = hasListing
    ? [
      ...endedKeysOf({
        keys,
        leave,
        unitsText,
      },),
      ...await twinNamesOf({
        runsFolder,
        keys,
        leave,
        unitsText,
        now: nowMs,
      },),
    ]
    : [];
  /**
   What the turn-cap rule made of the ended agents.
   */
  const turnCapped = (ended.length === 0)
    ? {
      left: ended,
      notices: [],
    }
    : await sendBackTurnCappedAgents({
      ended,
      runsFolder,
      stateFolder,
      now,
      sendBack,
      readStateFile,
    },);
  if (turnCapped.left
    .length
    > 0) {
    return {
      lines: [[
        'ENDED',
        ...turnCapped.left,
        isoSecondsOf(now,),
      ].join(' ',),],
      notices: turnCapped.notices,
    };
  }
  /**
   The silent agents the manager's listing shows, when it answered.
   */
  const silent = hasListing
    ? await silentLinesOf({
      unitsText,
      runsFolder,
      told: await silentToldOf(
        stateFileIn({
          folder: stateFolder,
          name: SILENT_TOLD_FILE_NAME,
        },),
        readStateFile,
      ),
      now,
    },)
    : {
      lines: [],
      told: {},
    };
  if (silent.lines
    .length
    > 0) {
    await writeJsonStateWhole({
      file: stateFileIn({
        folder: stateFolder,
        name: SILENT_TOLD_FILE_NAME,
      },),
      value: silent.told,
    },);
  }
  /**
   What `ps` printed for the spinning check.
   */
  const ps = await runCommandWithChildProcess({
    command: 'ps',
    words: SPINNING_PS_WORDS,
    folder: checkoutFolder,
    timeoutMilliseconds: LOOK_COMMAND_TIMEOUT_MILLISECONDS,
  },);
  /**
   The programs that have kept spinning.
   */
  const spinning = await spinningLinesOf({
    psOutput: ps.stdout,
    processFolder,
    told: await spinningToldOf(
      stateFileIn({
        folder: stateFolder,
        name: SPINNING_TOLD_FILE_NAME,
      },),
      readStateFile,
    ),
  },);
  if (spinning.lines
    .length
    > 0) {
    await writeJsonStateWhole({
      file: stateFileIn({
        folder: stateFolder,
        name: SPINNING_TOLD_FILE_NAME,
      },),
      value: spinning.told,
    },);
  }
  return {
    lines: [
      ...silent.lines,
      ...spinning.lines,
    ],
    notices: turnCapped.notices,
  };
}

/**
 Reads the folder holding the machine's process records from the environment, or the default.

 @param environment - the command's own environment

 @returns the folder

 @example
 ```ts
 const folder = processFolderOf({ environment: process.env },);
 ```
 */
export function processFolderOf({
  environment,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): string {
  return environment[PROCESS_FOLDER_VARIABLE] ?? DEFAULT_PROCESS_FOLDER;
}
