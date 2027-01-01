/**
 What a run counts: the tools it started, the ones that failed, and the dialogs it was asked.

 @module
 */

import { FEED_PREVIEW_CHARACTERS, } from './driver-constants.ts';
import type {
  EventObservation,
  PiRecord,
} from './driver-types.ts';
import {
  PROCESS_TOOL_NAME,
  PROCESSES_RECORD_KIND,
  processesInToolAnswer,
} from './processes-a-tool-answer-names.ts';
import { preview, } from './previews-of-pi-messages.ts';
import {
  isRecord,
  textOf,
} from './read-pi-fields.ts';
import type { OpenToolCall, } from './tool-call-times-of-a-feed.ts';
import { wholePathOfACall, } from './whole-path-of-a-call.ts';

/**
 The dialog methods that wait for an answer; the other interface methods need none.
 */
const DIALOG_METHODS: ReadonlySet<string> = new Set([
  'select',
  'confirm',
  'input',
  'editor',
],);

/**
 What a run counted.
 */
export type RunTallies = {
  readonly toolHistogram: () => Readonly<Record<string, number>>;
  readonly toolErrors: () => readonly PiRecord[];
  readonly dialogs: () => readonly PiRecord[];

  /**
   The calls the run started and has not ended, oldest first, as the feed records them.
   */
  readonly openCalls: () => readonly OpenToolCall[];

  /**
   Counts and notes a tool starting.
   */
  readonly countToolStart: (event: PiRecord,) => void;

  /**
   Notes a tool ending, and keeps its error if it failed.
   */
  readonly noteToolEnd: (event: PiRecord,) => void;

  /**
   Notes a dialog and declines it, so it cannot wait for an answer forever.
   */
  readonly declineDialog: (observation: {
    readonly event: PiRecord;
    readonly declineDialog: (id: unknown,) => void;
  },) => void;
};

/**
 Starts counting what a run does.

 @param note - where a feed line goes

 @param millisecondsSoFar - how long the run has lasted, for the records kept in the summary

 @returns the counts, and where each kind of record goes

 @example
 ```ts
 const tallies = startRunTallies({ note, millisecondsSoFar: () => 0, },);
 ```
 */
export function startRunTallies({
  note,
  millisecondsSoFar,
}: {
  readonly note: (entry: PiRecord,) => void;
  readonly millisecondsSoFar: () => number
},): RunTallies {
  /**
   How many times each tool started.
   */
  const toolHistogram = new Map<string, number>();
  /**
   The tools that failed.
   */
  const toolErrors: PiRecord[] = [];
  /**
   The dialogs declined.
   */
  const dialogs: PiRecord[] = [];
  /**
   The calls each tool started and has not ended, in the order they started. One list per tool, because two calls of one tool can
   overlap and their events still pair in order; `tool-call-times-of-a-feed.ts` pairs the lines of a finished feed the same way.
   */
  const openByTool = new Map<string, OpenToolCall[]>();
  return {
    toolHistogram: function toolHistogramOfRun(): Readonly<Record<string, number>> {
      return Object.fromEntries(toolHistogram,);
    },
    toolErrors: function toolErrorsOfRun(): readonly PiRecord[] {
      return toolErrors;
    },
    dialogs: function dialogsOfRun(): readonly PiRecord[] {
      return dialogs;
    },
    openCalls: function openCallsOfRun(): readonly OpenToolCall[] {
      return [...openByTool.values(),].flat()
        .toSorted(function byStart(
          left,
          right,
        ) {
          return left.startedMilliseconds - right.startedMilliseconds;
        },);
    },
    countToolStart: function countToolStart(event,): void {
      /**
       The tool's name.
       */
      const tool = textOf(event.toolName,);
      toolHistogram.set(
        tool,
        (toolHistogram.get(tool,) ?? 0) + 1,
      );
      /**
       The path this call names, whole, for the one call that changes a file: the args line below keeps only a preview of the
       call's arguments, and a long text written before the path puts the path past what a line keeps.
       */
      const namedPath = wholePathOfACall({
        toolName: tool,
        input: event.args,
      },);
      /**
       The call's arguments as the feed keeps them, kept once so the open call and the line hold the same text.
       */
      const args = preview({
        value: event.args,
        length: FEED_PREVIEW_CHARACTERS.toolArguments,
      },);
      /**
       The calls of this tool that are still open, which this one joins until an end of that tool takes it.
       */
      const open = openByTool.get(tool,) ?? [];
      /**
       The call's identifier in Pi, which is what lets the driver name a call it ends to the extension that rewrites its result.
       */
      const toolCallId = textOf(event.toolCallId,);
      /**
       The command the call named, when its arguments hold one as a string.
       */
      /**
       The call arguments, when they are a record of fields.
       */
      const argsRecord = isRecord(event.args,) ? event.args : undefined;
      /**
       The command the call named, when its arguments hold one as a string.
       */
      const command = ((typeof argsRecord?.command) === 'string')
        ? argsRecord.command
        : undefined;
      open.push({
        tool,
        startedMilliseconds: millisecondsSoFar(),
        argumentsPreview: args,
        ...(toolCallId === '' ? {} : { toolCallId, }),
        ...(command === undefined ? {} : { command, }),
      },);
      openByTool.set(
        tool,
        open,
      );
      note({
        kind: 'tool_start',
        tool,
        args,
        ...('path' in namedPath ? { path: namedPath.path, } : {}),
      },);
    },
    noteToolEnd: function noteToolEnd(event,): void {
      /**
       Whether the tool failed.
       */
      const isError = event.isError === true;
      /**
       The tool's name.
       */
      const tool = textOf(event.toolName,);
      // The call of this tool that this end belongs to, which is the oldest one open, as a reader of the feed pairs the two lines.
      openByTool.get(tool,)
        ?.shift();
      note({
        kind: 'tool_end',
        tool: event.toolName,
        isError,
        result: preview({
          value: event.result,
          length: FEED_PREVIEW_CHARACTERS.toolResult,
        },),
      },);
      // An answer that names processes is kept whole as a record of its own, because the line above holds only a preview of it: text
      // cut inside a JSON string cannot be read back, and the driver asks the feed which of a run's processes still run.
      /**
       What this answer says about the processes, if anything.
       */
      const processes = (isError || (tool !== PROCESS_TOOL_NAME))
        ? []
        : processesInToolAnswer({ answer: event.result, },);
      if (processes.length > 0) {
        note({
          kind: PROCESSES_RECORD_KIND,
          processes,
        },);
      }
      if (isError) {
        toolErrors.push({
          t: millisecondsSoFar(),
          tool: event.toolName,
          result: preview({
            value: event.result,
            length: FEED_PREVIEW_CHARACTERS.toolError,
          },),
        },);
      }
    },
    declineDialog: function declineDialog({
      event,
      declineDialog: decline,
    }: EventObservation,): void {
      /**
       The interface method asked for.
       */
      const method = textOf(event.method,);
      if (!DIALOG_METHODS.has(method,)) {
        return;
      }
      /**
       The dialog's title for the record.
       */
      const title = preview({
        value: event.title,
        length: FEED_PREVIEW_CHARACTERS.dialogTitle,
      },);
      dialogs.push({
        t: millisecondsSoFar(),
        method,
        title,
        message: preview({
          value: event.message,
          length: FEED_PREVIEW_CHARACTERS.dialogMessage,
        },),
      },);
      note({
        kind: 'dialog',
        method,
        title,
      },);
      decline(event.id,);
    },
  };
}
