/**
 The idle-command watch of one start of a run: what the watch asks on every tick to end a shell command that wrote no byte past the
 idle limit, wired to this start's Pi, its record, its run folder and its masking.

 Kept in a file of its own so the whole of a run's start reads one line of it and neither list outgrows the line budget a file is
 allowed.

 @module
 */

import { appendFile, } from 'node:fs/promises';
import type { ConnectionToPi, } from './connection-to-pi.ts';
import type {
  DriverOptions,
  RecordOfPiRun,
} from './driver-types.ts';
import {
  endedCommandsFileIn,
  lineOfEndedCommand,
} from './ended-commands-file-of-a-run.ts';
import { idleCommandMillisecondsOf, } from './idle-command-constants.ts';
import {
  type IdleCommandEnding,
  startEndingIdleCommands,
} from './idle-commands-of-a-run.ts';
import type { TextMasking, } from './secret-value-masking.ts';

/**
 Builds the idle-command watch of one start, when the operating system gave its Pi a process number.

 @param connection - the channel to this start's Pi

 @param record - the run's feed and counts

 @param options - options of this run

 @param mask - the masking every file of this run is written through

 @returns the watch, or no watch when Pi has no process number

 @example
 ```ts
 const { idleCommands } = idleCommandsOfAStart({ connection, record, options, mask });
 ```
 */
export function idleCommandsOfAStart({
  connection,
  record,
  options,
  mask,
}: {
  readonly connection: ConnectionToPi;
  readonly record: RecordOfPiRun;
  readonly options: DriverOptions;
  readonly mask: TextMasking;
},): { readonly idleCommands?: IdleCommandEnding } {
  if (connection.pid === undefined) {
    return {};
  }
  return {
    idleCommands: startEndingIdleCommands({
      piPid: connection.pid,
      limitMilliseconds: idleCommandMillisecondsOf({ environment: process.env, },),
      openCalls: record.openCalls,
      elapsedMilliseconds: record.millisecondsSoFar,
      announceEnded: async function announceEnded(ended,) {
        record.noteEndedCommand(ended,);
        await appendFile(
          endedCommandsFileIn({ runFolder: options.runFolder, },),
          mask.maskText(lineOfEndedCommand({ ended, },),),
        );
      },
      noteProblem: function noteProblem(problem: string,) {
        record.note({
          kind: 'problem',
          problem,
        },);
      },
    },),
  };
}
