/**
 What one watched command's state holds between looks, and how a look reads the whole of its process tree for the signs of work
 that reset its silence.

 @module
 */

import {
  NO_WCHAR,
  type ProcessOfACommand,
} from './processes-of-a-command.ts';

//region Types

/**
 What the module holds between looks about one command it is watching.
 */
export type CommandState = {
  /**
   The command's root process number together with its start time, which is the key it is watched under.
   */
  readonly rootKey: string;

  /**
   The process number of the command's shell, or of the program it became.
   */
  readonly rootPid: number;

  /**
   The identifier Pi gave the call, which the extension matches its result on.
   */
  readonly toolCallId: string;

  /**
   The command as the agent wrote it.
   */
  readonly command: string;

  /**
   When the call started, on the clock the run's elapsed time is read on.
   */
  readonly callStartedMilliseconds: number;

  /**
   When the command last showed a sign of work: a new process, a changed byte count, or a unit of its own still running.
   */
  lastActivityAt: number;

  /**
   The byte counts each process of the tree last reported, by process number and start time.
   */
  readonly wcharByKey: Map<string, number>;

  /**
   The process keys the tree held at the last look.
   */
  readonly keys: Set<string>;

  /**
   Whether this command was already announced as ended, so a kill that did not take is tried again without a second line.
   */
  announced: boolean;
};

//endregion Types

//region Reading a look for work

/**
 Says whether two sets of process keys hold the same keys.

 @param left - one set

 @param right - the other set

 @returns whether each holds every key of the other
 */
function keysAreTheSame({
  left,
  right,
}: {
  readonly left: ReadonlySet<string>;
  readonly right: ReadonlySet<string>;
},): boolean {
  if (left.size !== right.size) {
    return false;
  }
  for (const key of left) {
    if (!right.has(key,)) {
      return false;
    }
  }
  return true;
}

/**
 Says whether any process of the tree wrote a number of bytes other than the one it reported at the last look.

 @param state - the command's state

 @param tree - the processes of its tree at this look

 @returns whether a count was added or changed
 */
function aCountChanged({
  state,
  tree,
}: {
  readonly state: CommandState;
  readonly tree: readonly ProcessOfACommand[];
},): boolean {
  /**
   The counts the last look kept.
   */
  /**
   The counts the last look kept.
   */
  /**
   The counts the last look kept.
   */
  const counts = state.wcharByKey;
  for (const process of tree) {
    if (process.wchar === NO_WCHAR) {
      continue;
    }
    /**
     The key this process is counted under.
     */
    const key = `${String(process.pid,)}:${String(process.startedTicks,)}`;
    if (counts.get(key,) !== process.wchar) {
      return true;
    }
  }
  return false;
}

/**
 Notes a look's signs of work in one command's state, resetting its silence on every new process, changed byte count, or process
 that left the tree.

 @param state - the command's state, which this look updates

 @param tree - the processes of its tree at this look

 @param at - the time of this look

 @example
 ```ts
 noteActivityOf({ state, tree, at, });
 ```
 */
export function noteActivityOf({
  state,
  tree,
  at,
}: {
  readonly state: CommandState;
  readonly tree: readonly ProcessOfACommand[];
  readonly at: number;
},): void {
  /**
   The keys of the processes present now.
   */
  const keys = new Set(tree.map(function keyOf(process,) {
    return `${String(process.pid,)}:${String(process.startedTicks,)}`;
  },),);
  /**
   Whether the tree's processes or any count they reported changed since the last look.
   */
  const changed = (!keysAreTheSame({
    left: keys,
    right: state.keys,
  },)) || aCountChanged({
    state,
    tree,
  },);
  /**
   The counts the last look kept, which this look updates.
   */
  const counts = state.wcharByKey;
  for (const process of tree) {
    if (process.wchar === NO_WCHAR) {
      continue;
    }
    counts.set(
      `${String(process.pid,)}:${String(process.startedTicks,)}`,
      process.wchar,
    );
  }
  /**
   The keys the last look kept.
   */
  const heldKeys = state.keys;
  for (const key of heldKeys) {
    if (!keys.has(key,)) {
      counts.delete(key,);
    }
  }
  heldKeys.clear();
  for (const key of keys) {
    heldKeys.add(key,);
  }
  if (changed) {
    state.lastActivityAt = at;
  }
}

//endregion Reading a look for work
