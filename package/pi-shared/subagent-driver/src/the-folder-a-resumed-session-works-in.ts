/**
 The folder a resumed session works in, which has to be the folder of the run that resumes it.

 Pi works in the folder the first line of a session file names, and not in the folder it was started in
 (`@earendil-works/pi-coding-agent` 1.12.0, `dist/main.js:643` reads `sessionManager.getCwd()`, which
 `dist/core/session-manager.js:1378` takes from that line). A session of a run whose worktree is gone therefore ended the start with
 "Stored session working directory does not exist", and one whose worktree still stands made the new run work in the old run's
 worktree without a word.

 The driver hands Pi a copy of the session anyway, so the copy is where the folder is set right.

 @module
 */

import { resolve, } from 'node:path';
import { isRecord, } from './read-pi-fields.ts';

/**
 A session's text whose first line names the folder the resuming run works in.
 */
export type SessionTextForAFolder = {
  readonly text: string;

  /**
   The folder the session named before, absent when it named the run's own folder already or named none.
   */
  readonly movedFrom?: string;
};

/**
 What the first line of a session holds, or nothing when it is no JSON.

 @param line - first line of a session file

 @returns what the line holds, which is nothing for a line that is no JSON

 @throws the error a read of JSON gives that is no `SyntaxError`, which is a fault of this module's own reading
 */
function headerOf({ line, }: { readonly line: string },): unknown {
  try {
    return JSON.parse(line,);
  }
  catch (error) {
    if (!(error instanceof SyntaxError)) {
      throw error;
    }
    return undefined;
  }
}

/**
 Names the run's own folder in the first line of a session, and leaves every other line as it is.

 A text whose first line is no session header, or whose header names no folder, is answered unchanged: Pi then works in the folder it
 was started in, which is the run's own.

 @param text - session's text, whose lines are whole

 @param workingFolder - folder the resuming run works in

 @returns the text Pi is to read, with the folder the session named before when that was another one

 @example
 ```ts
 const { text, movedFrom, } = sessionTextForTheFolder({ text: session, workingFolder: '/repo/.claude/worktrees/pi-b', },);
 ```
 */
export function sessionTextForTheFolder({
  text,
  workingFolder,
}: {
  readonly text: string;
  readonly workingFolder: string;
},): SessionTextForAFolder {
  /**
   Where the first line ends, which is the whole text when no line ending follows it.
   */
  const lineEnd = text.indexOf('\n',);
  /**
   Characters the first line has.
   */
  const lineLength = (lineEnd === (-1)) ? text.length : lineEnd;
  /**
   What the first line holds.
   */
  const header = headerOf({ line: text.slice(
    0,
    lineLength,
  ), },);
  if ((!isRecord(header,)) || (header.type !== 'session')
    || ((typeof header.cwd) !== 'string')) {
    return { text, };
  }
  /**
   The folder the session names.
   */
  const stored = header.cwd;
  /**
   The run's own folder, whole, so two spellings of one folder are not taken for two.
   */
  const folder = resolve(workingFolder,);
  if (resolve(stored,) === folder) {
    return { text, };
  }
  return {
    text: `${JSON.stringify({
      ...header,
      cwd: folder,
    },)}${text.slice(lineLength,)}`,
    movedFrom: stored,
  };
}
