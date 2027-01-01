// Finding a command, and running one, without a shell in between.
//
// The watcher runs two kinds of command: journalctl, which it needs, and an optional command the unit may
// name for a source this account cannot reach. Neither is run through a shell: the words are already a
// list, so a name with a space or a quote in it is one argument, not two commands.

import { spawn, } from 'node:child_process';
import {
  access,
  constants,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';
import {
  COMMAND_DRAIN_AFTER_DEADLINE_MS,
  MAX_COMMAND_OUTPUT_BYTES,
  MAX_SHOWN_LINE_CHARS,
  MILLISECONDS_PER_SECOND,
} from './constants.ts';
import {
  found,
  NOT_FOUND,
  type Found,
} from './found.ts';

/**
 What a command printed and whether it answered.
 */
export type CommandResult = {
  /**
   Its standard output and standard error, together, cut to the cap.
   */
  readonly text: string;
} & (
  | Readonly<{ ok: true }>
    | Readonly<{
      /**
       Whether the command ran to a successful end.
       */
      ok: false;
      /**
       Why it did not answer: the status it exited with, or the signal or start failure that ended it.
       */
      why: string;
    }>
);

/**
 Says why one command did not answer, with the first line it printed.
 
 @param output - the command's result, which says it did not answer
 
 @returns the reason, with the command's own words when it printed any

 @example
 ```ts
 commandFailureReason({ ok: false, why: 'it exited 1', text: 'read kernel buffer failed: Operation not permitted\n' },);
 ```
 */
export function commandFailureReason(output: Extract<CommandResult, { ok: false }>,): string {
  /**
   What the command printed, without the blank line commands end with.
   */
  const text = output.text
    .trim();
  /**
   The first line it printed, which is the line that says what went wrong.
   */
  const [first] = text.split('\n',);
  /**
   That line, cut to what a log line holds.
   */
  const said = (first ?? '')
    .slice(
    0,
    MAX_SHOWN_LINE_CHARS,
    );
  return said === '' ? output.why : `${output.why}: ${said}`;
}

/**
 Finds a command on a search path, the way `command -v` does.
 
 @param name - the command's file name
 
 @param searchPath - the directories to search, in order; defaults to the account's `PATH`
 
 @returns the absolute path, or the absence when no directory holds it

 @example
 ```ts
 const foundJournalctl = await commandPath({ name: 'journalctl', },);
 foundJournalctl.found; // true
 ```
 */
export async function commandPath({
  name,
  searchPath = process.env
    .PATH
    ?? '',
}: Readonly<{
  name: string;
  searchPath?: string;
}>): Promise<Found<string>> {
  /**
   The directories to search, in order.
   */
  const directories = searchPath.split(delimiter,)
    .filter(function notEmpty(directory,) {
      return directory !== '';
    },);
  /**
   Each directory's answer to whether it holds an executable of this name.
   */
  const answers = await Promise.all(directories.map(async function holds(directory,) {
    /**
     This directory's candidate for the command.
     */
    const candidate = join(
      directory,
      name,
    );
    try {
      await access(
        candidate,
        constants.X_OK,
      );
      return found(candidate,);
    } catch (error) {
      // Not in this directory, or not executable: the caller only needs to know whether some directory
      // held it, and the start's inventory names the source as absent when none did.
      if (Error.isError(error,)) return NOT_FOUND;
      throw error;
    }
  },));
  return answers.find(function foundIt(answer,) {
    return answer.found;
  },) ?? NOT_FOUND;
}

/**
 Runs a command and keeps at most the first megabyte of what it printed.
 
 @param words - the command and its arguments
 
 @param signal - aborts the command; it is killed when the signal fires
 
 @returns what it printed, and either that it answered or why it did not. A command that ended with status 0
 has answered, even when the deadline was reached before its end was read

 @example
 ```ts
 await runCommand({ words: ['dmesg', '--human'], signal, },);
 ```
 */
export async function runCommand({
  words,
  signal,
  deadlineMs,
}: Readonly<{
  words: readonly string[];
  signal: AbortSignal;
  /**
   How long the command may run before it is ended and answered as not answering; absent means no deadline.
   */
  deadlineMs?: number;
}>): Promise<CommandResult> {
  /**
   The program and its arguments, as the list is spelled.
   */
  const [program, ...args] = words;
  if (program === undefined) {
    return {
      ok: false,
      why: 'it has no program to run',
      text: '',
    };
  }
  /**
   The command's process.
   */
  const child = spawn(
    program,
    args,
    { stdio: [
      'ignore',
      'pipe',
      'pipe',
    ], },
  );
  /**
   Kills the child when the watch ends.
   */
  function abortChild(): void {
    child.kill();
  }
  signal.addEventListener(
    'abort',
    abortChild,
    { once: true, },
  );
  /**
   What the child printed, in a property so the two stream handlers share one binding.
   */
  const output = { text: '', };
  /**
   Appends a chunk to the kept output, up to the cap.
   
   @param chunk - the bytes the child wrote
   
   @example
   ```ts
   collect(Buffer.from('mce: [Hardware Error]\n',),);
   ```
   */
  function collect(chunk: Buffer,): void {
    if (output.text
      .length
      >= MAX_COMMAND_OUTPUT_BYTES) return;
    output.text += chunk.toString('utf8',);
  }
  child.stdout
    .on(
    'data',
    collect,
    );
  child.stderr
    .on(
    'data',
    collect,
    );
  /**
   Whether the answer was already settled, the deadline timer or the drain after it while one is armed, and,
   once the deadline has passed, what to say of a command that did not answer by it.
   */
  const state: {
    done: boolean;
    timer?: ReturnType<typeof setTimeout>;
    overdue?: string;
  } = { done: false, };
  // oxlint-disable-next-line promise/avoid-new -- a child process reports its end through an event; this bridge resolves once, which AGENTS.md PP1 allows at a callback-API boundary.
  return await new Promise<CommandResult>(
    function settle(resolve,) {
      /**
       Answers once, clearing the deadline and the abort listener whichever event came first.
       
       @param result - what the command answered
       
       @example
       ```ts
       finish({ ok: true, text: '', },);
       ```
       */
      function finish(result: CommandResult,): void {
        if (state.done) return;
        // The state is a property so the once-only guard and the timer settle without a function-root let.
        state.done = true;
        if (state.timer !== undefined) clearTimeout(state.timer,);
        signal.removeEventListener(
          'abort',
          abortChild,
        );
        resolve(result,);
      }
      child.once(
        'error',
        function unrun(error: Error,) {
          finish({
            ok: false,
            why: `it could not be started: ${String(error,)}`,
            text: output.text,
          },);
        },
      );
      child.once(
        'close',
        function closed(code,) {
          /**
           What it printed, cut to the cap.
           */
          const text = output.text
            .slice(
            0,
            MAX_COMMAND_OUTPUT_BYTES,
            );
          // An answer that is there counts, however late the deadline found this process looking.
          if (code === 0) {
            finish({
              ok: true,
              text,
            },);
            return;
          }
          finish({
            ok: false,
            why: code === null ? state.overdue ?? 'it was ended by a signal before it exited' : `it exited ${String(code,)}`,
            text,
          },);
        },
      );
      if (deadlineMs !== undefined) {
        state.timer = setTimeout(
          function reachDeadline() {
            /**
             What to say of a command that had not answered by now.
             */
            const overdue = `it did not answer within ${String(deadlineMs / MILLISECONDS_PER_SECOND,)} s; it was ended`;
            state.overdue = overdue;
            // Armed before the kill, so a kill that fails and answers at once clears it.
            state.timer = setTimeout(
              function giveUp() {
                finish({
                  ok: false,
                  why: overdue,
                  text: output.text
                    .slice(
                    0,
                    MAX_COMMAND_OUTPUT_BYTES,
                    ),
                },);
              },
              COMMAND_DRAIN_AFTER_DEADLINE_MS,
            );
            // A command that has already ended is not touched by this: its answer is on the way, and `close`
            // hands it over. A busy machine can reach this timer before it has read that end.
            child.kill('SIGKILL',);
          },
          deadlineMs,
        );
      }
    },
  );
}
