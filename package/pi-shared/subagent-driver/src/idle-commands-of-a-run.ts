/**
 Ending a command that holds a run's place without doing anything any more: a shell command of which no process wrote a single byte
 for the idle limit, and which is not running in a unit of its own.

 The driver looks at every tick of its watch at the detached shell processes Pi's own bash tool starts (`detached: true` in
 `dist/core/tools/bash.js` of `@earendil-works/pi-coding-agent`), matches each to the open shell call whose command it runs, and sums
 what `/proc/<pid>/io` counts as `wchar` over the command's whole process tree. Any new process, any change of a count, and any
 process of the command in a unit or scope other than the run's own resets the silence; a command waiting with `systemd-run --unit`
 on a unit that still has processes also resets it, because its work runs in that unit's cgroup and not in its own tree. When the
 silence reaches the limit the driver notes the ended command, writes the line the extension reads, and sends SIGKILL to the
 command's group and every process in its tree: never Pi, and never a process the command did not start.

 A process that writes a byte every few minutes is never ended, however long the call runs: the rule is silence, not duration, and
 a build, a test writing to a file, or a remote machine answering all write.

 @module
 */

import {
  callOfRoot,
  inItsOwnUnit,
  SHELL_COMMAND_TOOL,
  shellCallsOf,
  type ShellCallOfARun,
  stateOfRoot,
} from './a-shell-call-of-a-run.ts';
import {
  noteActivityOf,
  type CommandState,
} from './activity-of-a-command.ts';
import type { EndedCommand, } from './driver-types.ts';
import { IDLE_COMMAND_MILLISECONDS, } from './idle-command-constants.ts';
import {
  processesOfACommand,
  type ProcessOfACommand,
} from './processes-of-a-command.ts';
import {
  type ReadsOfAProcessFolder,
  READS_OF_A_PROCESS_FOLDER,
} from './reads-of-a-process-folder.ts';
import type { OpenToolCall, } from './tool-call-times-of-a-feed.ts';
import {
  detachedRootsOfPi,
  killProcessTreeOfACommand,
  processFolderOfTheMachine,
  unitOfTheRun,
  type KillOfACommand,
} from './watched-processes-of-a-run.ts';
import {
  aUnitHasAProcess,
  unitsACommandWaitsOn,
} from './units-a-command-waits-on.ts';

//region Types


/**
 What the watch asks a look of this module for.
 */
export type IdleCommandEnding = {
  /**
   Looks once at the open shell calls and their processes, ends any command silent past the limit, and writes nothing when every
   call is working or waiting on a unit of its own.
   */
  readonly look: () => Promise<void>;
};

/**
 What ending idle commands needs.
 */
export type IdleCommandEndingRequest = {
  /**
   The process number of the run's Pi, whose detached children are the commands its bash tool started.
   */
  readonly piPid: number;

  /**
   The folder holding one entry per process, `/proc` here, which a test replaces.
   */
  readonly processFolder?: string;

  /**
   The idle limit in milliseconds, which a caller that names none gets from the shipped constant.
   */
  readonly limitMilliseconds?: number;

  /**
   The shell calls Pi has started and not ended, oldest first, as the run's record keeps them.
   */
  readonly openCalls: () => readonly OpenToolCall[];

  /**
   How long this run has lasted, on the clock the calls' starts are read on.
   */
  readonly elapsedMilliseconds: () => number;

  /**
   Notes the ended command and writes the line the extension reads, before the command is killed.
   */
  readonly announceEnded: (ended: EndedCommand) => Promise<void>;

  /**
   Kills the command and what it started, which a test replaces so no test process is signalled.
   */
  readonly killCommand?: (request: KillOfACommand) => void;

  /**
   Where a problem of this module's reads or kills goes: the feed of the run.
   */
  readonly noteProblem: (problem: string) => void;

  /**
   Where a look reads the time, which a test replaces so no look waits for a clock.
   */
  readonly now?: () => number;

  /**
   How one record of a process reads, which a test replaces.
   */
  readonly reads?: ReadsOfAProcessFolder;
};

//endregion Types

//region Reading processes the watch needs

//endregion Reading processes the watch needs

//region Watching the commands

/**
 Starts watching the shell calls of one run for silence past the limit and ending any that stays silent.

 @param piPid - the process number of the run's Pi

 @param processFolder - the folder holding one entry per process

 @param limitMilliseconds - the idle limit

 @param openCalls - the calls Pi has started and not ended

 @param elapsedMilliseconds - how long this run has lasted

 @param announceEnded - notes the ended command and writes the line the extension reads

 @param killCommand - kills a command and what it started

 @param noteProblem - where a problem goes

 @param now - where a look reads the time

 @param reads - how one record of a process reads

 @returns what the run's watch asks for on every tick

 @example
 ```ts
 const ending = startEndingIdleCommands({ piPid, processFolder: '/proc', limitMilliseconds, openCalls: record.openCalls, elapsedMilliseconds: record.millisecondsSoFar, announceEnded, killCommand, noteProblem });
 ```
 */
export function startEndingIdleCommands({
  piPid,
  processFolder: givenProcessFolder,
  limitMilliseconds = IDLE_COMMAND_MILLISECONDS,
  openCalls,
  elapsedMilliseconds,
  announceEnded,
  killCommand = killProcessTreeOfACommand,
  noteProblem,
  now = Date.now,
  reads = READS_OF_A_PROCESS_FOLDER,
}: IdleCommandEndingRequest,): IdleCommandEnding {
  /**
   The folder this look reads processes from.
   */
  const processFolder = givenProcessFolder ?? processFolderOfTheMachine({ environment: process.env, },);
  /**
   What the module holds between looks: the commands it watches and the last problem it noted, so one failing read is noted once
   rather than on every tick.
   */
  const held: {
    readonly commands: Map<string, CommandState>;
    lastProblem?: string;
  } = { commands: new Map(), };

  /**
   Notes a problem once, so a failing read on every tick does not fill the feed.

   @param problem - what failed
   */
  function noteOnce(problem: string,): void {
    if (held.lastProblem === problem) {
      return;
    }
    held.lastProblem = problem;
    noteProblem(problem,);
  }

  /**
   Binds the roots that are not watched yet to open calls, adding each to the watched commands.

   @param roots - Pi's detached roots at this look

   @param calls - the open shell calls

   @param ownUnit - the unit of the run's own Pi

   @param at - the time of this look
   */
  function bindRootsToCalls({
    roots,
    calls,
    ownUnit,
    at,
  }: {
    readonly roots: readonly ProcessOfACommand[];
    readonly calls: readonly ShellCallOfARun[];
    readonly ownUnit: string;
    readonly at: number;
  },): void {
    /**
     The calls already bound to a command state, which no other root may take.
     */
    const boundCallIds = new Set([...held.commands
      .values(),].map(function idOfState(state,) {
        return state.toolCallId;
      },),);
    /**
     The roots no open call matched, for the one case where the command line does not name the call.
     */
    const unmatchedRoots: ProcessOfACommand[] = [];
    for (const root of roots) {
      if (inItsOwnUnit({
        process: root,
        ownUnit,
      },)) {
        continue;
      }
      /**
       The command's key, which is its root's number with the start time.
       */
      const rootKey = `${String(root.pid,)}:${String(root.startedTicks,)}`;
      if (held.commands
        .has(rootKey,)) {
        continue;
      }
      /**
       The open calls not yet bound to a state, oldest first.
       */
      const unboundCalls = calls
        .filter(function isUnbound(call,) {
          return !boundCallIds.has(call.toolCallId,);
        },)
        .toSorted(function startOrder(
          left,
          right,
        ) {
          return left.startedMilliseconds - right.startedMilliseconds;
        },);
      /**
       The call this root runs, when its command line names one.
       */
      const { call, } = callOfRoot({
        root,
        unboundCalls,
      },);
      if (call === undefined) {
        unmatchedRoots.push(root,);
        continue;
      }
      boundCallIds.add(call.toolCallId,);
      held.commands
        .set(
        rootKey,
        stateOfRoot({
          root,
          call,
          at,
        },),
        );
    }
    /**
     The shell calls still unbound after the exact matches.
     */
    const unboundShellCalls = calls
      .filter(function isUnbound(call,) {
        return !boundCallIds.has(call.toolCallId,);
      },)
      .toSorted(function startOrder(
        left,
        right,
      ) {
        return left.startedMilliseconds - right.startedMilliseconds;
      },);
    /**
     The one root nothing matched and the one call still unbound.
     */
    const root = unmatchedRoots.length === 1 ? unmatchedRoots[0] : undefined;
    /**
     The one call the unmatched root belongs to.
     */
    const call = unboundShellCalls.length === 1 ? unboundShellCalls[0] : undefined;
    if ((root !== undefined) && (call !== undefined)) {
      held.commands
        .set(
        `${String(root.pid,)}:${String(root.startedTicks,)}`,
        stateOfRoot({
          root,
          call,
          at,
        },),
        );
    }
  }

  /**
   Ends one command silent past the limit: announces it once, then kills it and what it started.

   @param state - the command's state

   @param tree - its processes at this look

   @param at - the time of this look
   */
  async function endSilentCommand({
    state,
    tree,
    at,
  }: {
    readonly state: CommandState;
    readonly tree: readonly ProcessOfACommand[];
    readonly at: number;
  },): Promise<void> {
    if (!state.announced) {
      /**
       What the driver measured and names about this command.
       */
      const ended: EndedCommand = {
        tool: SHELL_COMMAND_TOOL,
        toolCallId: state.toolCallId,
        command: state.command,
        rootPid: state.rootPid,
        openMilliseconds: Math.max(
          0,
          elapsedMilliseconds() - state.callStartedMilliseconds,
        ),
        idleMilliseconds: at - state.lastActivityAt,
        limitMilliseconds,
      };
      try {
        await announceEnded(ended,);
      }
      catch (error) {
        noteOnce(`a command the driver ended could not be announced: ${String(error,)}`,);
      }
      state.announced = true;
    }
    try {
      killCommand({
        rootPid: state.rootPid,
        pids: tree.map(function pidOf(process,) {
          return process.pid;
        },),
      },);
    }
    catch (error) {
      noteOnce(`a command the driver ended could not be killed: ${String(error,)}`,);
    }
  }

  /**
   Looks once: reads Pi's detached children, binds them to open calls, and ends any command silent past the limit.

   @param at - the time of this look
   */
  async function lookOnce(at: number,): Promise<void> {
    /**
     The open shell calls, which are the only calls this module may end and whose commands it knows whole.
     */
    const calls = shellCallsOf(openCalls(),);
    /**
     The calls still open by the identifier Pi gave them, which is how a state whose call ended is told.
     */
    const callsById = new Set(calls.map(function idOf(call,) {
      return call.toolCallId;
    },),);
    for (const [key, state,] of held.commands) {
      if ((!state.announced) && (!callsById.has(state.toolCallId,))) {
        held.commands
          .delete(key,);
      }
    }
    if ((calls.length === 0) && (held.commands
      .size
      === 0)) {
      return;
    }
    /**
     The unit the run's own Pi is in.
     */
    const ownUnit = await unitOfTheRun({
      processFolder,
      piPid,
      reads,
    },);
    bindRootsToCalls({
      roots: await detachedRootsOfPi({
        processFolder,
        piPid,
        reads,
      },),
      calls,
      ownUnit,
      at,
    },);
    for (const state of held.commands
      .values()) {
      /**
       The processes of this command's tree now.
       */
      // oxlint-disable-next-line eslint/no-await-in-loop -- one command after another, each read and decided before the next; a handful at most.
      const tree = await processesOfACommand({
        rootPid: state.rootPid,
        processFolder,
        reads,
      },);
      if (tree.length === 0) {
        held.commands
          .delete(state.rootKey,);
        continue;
      }
      if (tree.some(function isInItsOwnUnit(process,) {
        return inItsOwnUnit({
          process,
          ownUnit,
        },);
      },)) {
        held.commands
          .delete(state.rootKey,);
        continue;
      }
      if (state.announced) {
        // oxlint-disable-next-line eslint/no-await-in-loop -- the retry of a kill that has not taken yet.
        await endSilentCommand({
          state,
          tree,
          at,
        },);
        continue;
      }
      noteActivityOf({
        state,
        tree,
        at,
      },);
      /**
       The units the command's own `systemd-run` processes asked for.
       */
      const units = unitsACommandWaitsOn({ processes: tree, },);
      if (units.length > 0) {
        /**
         Whether each unit still has a process of its own.
         */
        // oxlint-disable-next-line eslint/no-await-in-loop -- the units of one command are read before its silence is decided.
        const running = await Promise.all(units.map(function unitHasProcesses(unit,) {
          return aUnitHasAProcess({
            processFolder,
            unit,
            reads,
          },);
        },));
        if (running.some(Boolean,)) {
          state.lastActivityAt = at;
          continue;
        }
      }
      if ((at - state.lastActivityAt) < limitMilliseconds) {
        continue;
      }
      // oxlint-disable-next-line eslint/no-await-in-loop -- each command is announced and killed before the next is looked at.
      await endSilentCommand({
        state,
        tree,
        at,
      },);
    }
  }

  return {
    look: async function look(): Promise<void> {
      try {
        await lookOnce(now(),);
      }
      catch (error) {
        noteOnce(`the commands of the run could not be read: ${String(error,)}`,);
      }
    },
  };
}

//endregion Watching the commands
