/**
 Gives Pi's agent the note before heavy work.

 Pi lets an extension refuse a call or change its arguments before it runs, and add nothing for the agent there,
 so the note is made before the call runs and put at the end of the call's result.

 @module
 */

import type {
  ExtensionAPI,
  ToolCallEvent,
  ToolResultEvent,
} from '@earendil-works/pi-coding-agent';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import { resolve, } from 'node:path';

import {
  noteBeforeHeavyWork,
  NO_NOTE,
  type NoteSources,
} from './heavy-work-note.ts';
import { isRecord, } from './value.ts';

//region Commands

/**
 Sentinel for a tool call that starts no shell command.
 */
const NO_COMMAND: unique symbol = Symbol('this tool call starts no shell command',);

/**
 A shell command a tool call starts, and the folder it starts in.
 */
type StartedCommand = {
  readonly command: string;
  readonly cwd: string;
};

/**
 Reads the shell command a call starts: `bash`, or `process` with its `start` action,
 through which long work runs.

 @param event - tool call

 @param cwd - folder of the session

 @returns the command and its folder, or {@link NO_COMMAND}

 @example
 ```ts
 commandStartedBy({ event, cwd: '/repo' });
 ```
 */
function commandStartedBy({
  event,
  cwd,
}: {
  readonly event: ForeignBorrowed<ToolCallEvent>;
  readonly cwd: string;
},): StartedCommand | typeof NO_COMMAND {
  /**
   Arguments of the call, read defensively because they come from a model.
   */
  const input: unknown = event.input;
  if ((!isRecord(input,)) || ((typeof input.command) !== 'string'))
    return NO_COMMAND;
  if ((event.toolName !== 'bash') && ((event.toolName !== 'process') || (input.action !== 'start')))
    return NO_COMMAND;
  return {
    command: input.command,
    // The folder a `process` call names may be relative to the session's.
    cwd: ((typeof input.cwd) === 'string')
      ? resolve(
        cwd,
        input.cwd,
      )
      : cwd,
  };
}

//endregion Commands

//region Registration

/**
 Sets the note up in Pi: registers the handler that puts waiting notes on results,
 and returns what reads a call the guards let through.

 A call another tool makes, such as a script's, has no result the agent reads by itself,
 and changing it would change what the script reads; its note waits for the outer call's result.

 @param pi - pi extension API

 @param sources - what making a note reads, this computer by default

 @returns reader of one tool call, which keeps its note until the result

 @example
 ```ts
 const noteCall = registerHeavyWorkNote({ pi });
 ```
 */
function registerHeavyWorkNote({
  pi,
  sources,
}: {
  readonly pi: ExtensionAPI;
  readonly sources?: NoteSources;
},): (call: {
  readonly event: ForeignBorrowed<ToolCallEvent>;
  readonly cwd: string;
},) => Promise<void> {
  /**
   Notes waiting for the result of a call, by call id.
   */
  const waiting = new Map<string, readonly string[]>();
  /**
   Keeps notes until a call's result comes.

   @param callId - call whose result will carry them

   @param notes - notes to keep
   */
  function keep({
    callId,
    notes,
  }: {
    readonly callId: string;
    readonly notes: readonly string[];
  },): void {
    waiting.set(
      callId,
      [
        ...(waiting.get(callId,) ?? []),
        ...notes,
      ],
    );
  }

  pi.on(
    'tool_result',
    function addNote(event: ForeignBorrowed<ToolResultEvent>,) {
      /**
       Notes of this call and of the calls it made.
       */
      const notes = waiting.get(event.toolCallId,);
      if (notes === undefined)
        return undefined;
      waiting.delete(event.toolCallId,);
      if (event.parentToolCallId !== undefined) {
        keep({
          callId: event.parentToolCallId,
          notes,
        },);
        return undefined;
      }
      return {
        content: [
          ...event.content,
          {
            type: 'text' as const,
            text: notes.join('\n',),
          },
        ],
        // Pi drops the machine-readable result when content is replaced without it.
        ...((event.structuredContent === undefined) ? {} : { structuredContent: event.structuredContent, }),
      };
    },
  );

  return async function noteCall({
    event,
    cwd,
  },): Promise<void> {
    /**
     Command the call starts, if it starts one.
     */
    const started = commandStartedBy({
      event,
      cwd,
    },);
    if (started === NO_COMMAND)
      return;
    /**
     Note of the command, if it is heavy and the computer loaded.
     */
    const note = await noteBeforeHeavyWork({
      ...started,
      ...((sources === undefined) ? {} : { sources, }),
    },);
    // Kept under the call's own id: a nested call's result hands it on to the outer call.
    if (note !== NO_NOTE) {
      keep({
        callId: event.toolCallId,
        notes: [note,],
      },);
    }
  };
}

//endregion Registration

export { registerHeavyWorkNote, };
