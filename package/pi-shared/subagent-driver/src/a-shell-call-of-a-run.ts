/**
 Matching a shell process Pi's bash tool started to the open call that named the command it runs, and the state one watched call
 holds between looks.

 Pi spawns a bash call as a detached shell, so the shell's process number is its process group's number and its command line is the
 shell with the command after `-c`; a shell that replaced itself with a simple command leaves that program's own words instead.
 Both shapes are read here, and when one root and one open shell call are left unmatched they are each other's.

 @module
 */

import type { OpenToolCall, } from './tool-call-times-of-a-feed.ts';
import type { CommandState, } from './activity-of-a-command.ts';
import type { ProcessOfACommand, } from './processes-of-a-command.ts';

//region Constants

/**
 The shell program names a bash call may leave as the command's root, when the shell replaces itself with the command it runs.
 */
const SHELL_PROGRAMS: ReadonlySet<string> = new Set<string>([
  'bash',
  'sh',
  'dash',
  'zsh',
],);

/**
 The flag a shell takes before the command it runs.
 */
const COMMAND_FLAG = '-c';

/**
 The command tool's name in Pi's tools, which is the only tool the idle watch ends.
 */
export const SHELL_COMMAND_TOOL = 'bash';

//endregion Constants

//region Types

/**
 A shell call of a run with both the command it named and the identifier Pi gave it, which are the calls the idle watch reads.
 */
export type ShellCallOfARun = OpenToolCall & {
  /**
   The identifier Pi gave the call.
   */
  readonly toolCallId: string;

  /**
   The command the agent wrote, whole.
   */
  readonly command: string;
};

//endregion Types

//region Reading the shell calls of a run

/**
 Reads the open shell calls with both the command they named and the identifier Pi gave them.

 @param calls - every open call of the run

 @returns the shell calls the watch can match to a process and answer

 @example
 ```ts
 const shells = shellCallsOf(record.openCalls());
 ```
 */
export function shellCallsOf(calls: readonly OpenToolCall[],): readonly ShellCallOfARun[] {
  /**
   Every call that carries its command and its identifier.
   */
  const shells: ShellCallOfARun[] = [];
  for (const call of calls) {
    if (
      (call.tool === SHELL_COMMAND_TOOL)
        && (call.toolCallId !== undefined)
        && (call.command !== undefined)
    ) {
      shells.push({
        ...call,
        toolCallId: call.toolCallId,
        command: call.command,
      },);
    }
  }
  return shells;
}

//endregion Reading the shell calls of a run

//region Mentions of a process

/**
 Says whether a process sits in a unit or scope other than the run's own, which is a unit of its own and not a command the driver
 may end for silence.

 @param process - the process, of any process of the command's tree

 @param ownUnit - the unit of the run's own Pi

 @returns whether it is in another unit, both names being read

 @example
 ```ts
 const own = inItsOwnUnit({ process, ownUnit });
 ```
 */
export function inItsOwnUnit({
  process,
  ownUnit,
}: {
  readonly process: ProcessOfACommand;
  readonly ownUnit: string;
}): boolean {
  return (
    (process.cgroupUnit !== '')
      && (ownUnit !== '')
      && (process.cgroupUnit !== ownUnit)
  );
}

/**
 Says whether a root process runs the command an open call names.

 @param root - the detached child of Pi

 @param call - one open call, with the command it was given

 @returns whether the root's command line is the shell running that command, or the program the shell became

 @example
 ```ts
 const matches = rootRunsCall({ root, call });
 ```
 */
export function rootRunsCall({
  root,
  call,
}: {
  readonly root: ProcessOfACommand;
  readonly call: ShellCallOfARun;
}): boolean {
  /**
   The program the root runs, as the last component of the first word of its command line.
   */
  const program = (root.argv[0] ?? '').split('/')
    .at(-1,)
    ?? '';
  if (
    SHELL_PROGRAMS.has(program,)
      && (root.argv[1] === COMMAND_FLAG)
      && (root.argv[2] === call.command)
  ) {
    return true;
  }
  if (root.commandLine === '') {
    return false;
  }
  // A shell that replaced itself with a simple command leaves that command's own words as its command line, which is the whole of
  // the call for `sleep 30`, or the words before a redirect for `sleep 30 > out`.
  return (
    (root.commandLine === call.command)
      || call.command
        .startsWith(root.commandLine,)
  );
}

/**
 Finds the open call a root process runs, among the calls not bound to a state yet.

 @param root - the detached child of Pi

 @param unboundCalls - the open calls not yet bound to a command state

 @returns the call the root runs, or no call when no call's command matches

 @example
 ```ts
 const { call } = callOfRoot({ root, unboundCalls });
 ```
 */
export function callOfRoot({
  root,
  unboundCalls,
}: {
  readonly root: ProcessOfACommand;
  readonly unboundCalls: readonly ShellCallOfARun[];
},): { readonly call?: ShellCallOfARun } {
  for (const call of unboundCalls) {
    if (rootRunsCall({
      root,
      call,
    },)) {
      return { call, };
    }
  }
  return {};
}

//endregion Mentions of a process

//region The state of one watched call

/**
 Builds the state one watched call holds at the look that first found its root.

 @param root - the detached shell process

 @param call - the call it runs

 @param at - the time of this look

 @returns the state

 @example
 ```ts
 const state = stateOfRoot({ root, call, at: Date.now(), });
 ```
 */
export function stateOfRoot({
  root,
  call,
  at,
}: {
  readonly root: ProcessOfACommand;
  readonly call: ShellCallOfARun;
  readonly at: number;
},): CommandState {
  return {
    rootKey: `${String(root.pid,)}:${String(root.startedTicks,)}`,
    rootPid: root.pid,
    toolCallId: call.toolCallId,
    command: call.command,
    callStartedMilliseconds: call.startedMilliseconds,
    lastActivityAt: at,
    wcharByKey: new Map(),
    keys: new Set(),
    announced: false,
  };
}

//endregion The state of one watched call
