/**
 Start a detached terminal and publish the spawn ID only after Node has
 confirmed that the terminal launcher started. The CLI owns its output.
 A successful launch cannot say when a GUI or its agent will be ready.
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { SpawnRecord, } from './child-record.ts';
import {
  discardUnclaimedChild,
  writeInitialChild,
} from './child-updates.ts';

//region Terminal launch

/**
 A launcher failure belongs on the CLI's diagnostic channel.
 */
export class TerminalLaunchError extends Error {
  /**
   User-facing classification for a failure before the launch event.
   */
  override readonly name = 'TerminalLaunchError';
}

/**
 The host can start an unlinked session without a pending result.
 */
type PendingChild = {
  readonly directory: string;
  readonly record: SpawnRecord;
};

/**
 Try to retract a record from a failed launch without erasing a successful claim.

 @param pending - initial state reserved by this attempt

 @returns description of what happened to the pending state
 */
async function retract(pending: PendingChild,): Promise<string> {
  /**
   The host has already picked the state directory.
   */
  const {
    directory,
    record,
  } = pending;
  try {
    /**
     A later claim belongs to another process.
     */
    const discarded = await discardUnclaimedChild({
      directory,
      spawnId: record.spawnId,
    },);
    return discarded
      ? 'The unclaimed spawn state file was removed.'
      : 'The state was already claimed or absent. No state file was removed.';
  } catch (error) {
    tagged({ tag: retract.name, },)
      .warn(String(error,),);
    return `Check the record for ${record.spawnId} in ${directory}. Cleanup failed (${String(error,)}).`;
  }
}

/**
 Launch one terminal for either host, without passing the prompt to a shell.

 @param product - command to name in an error message

 @param command - terminal launcher selected by the caller

 @param args - unmodified argument vector including the prompt

 @param cwd - requested child working directory

 @param env - parent environment with the child's own counters

 @param pending - record to create for a parent expecting a result

 @throws TerminalLaunchError when Node cannot start the terminal
 
 @throws when a linked child's initial state cannot be reserved

 @example
 ```ts
 await launchTerminal({ product: 'pi', command, args, cwd, env, pending });
 ```
 */
export async function launchTerminal({
  product,
  command,
  args,
  cwd,
  env,
  pending,
}: {
  readonly product: 'claude' | 'pi';
  readonly command: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly env: Readonly<NodeJS.ProcessEnv>;
  readonly pending?: PendingChild;
},): Promise<void> {
  if (pending !== undefined) await writeInitialChild(pending,);
  try {
    /**
     Creation failure can be a synchronous exception or an asynchronous error.
     */
    const child = spawn(
      command,
      args,
      {
        cwd,
        env: { ...env, },
        detached: true,
        stdio: 'ignore',
      },
    );
    await once(
      child,
      'spawn',
    );
    // A later error cannot prove that the child never started. Keep its state.
    child.on(
      'error',
      function reportLateError(error,) {
        tagged({ tag: launchTerminal.name, },)
          .warn(`The ${command} launcher reported an error after starting (${String(error,)}). Check the child terminal.`,);
      },
    );
    child.unref();
  } catch (error) {
    /**
     The diagnostic states whether the pending file was actually removed.
     */
    const cleanup = pending === undefined ? 'No spawn record was created.' : await retract(pending,);
    throw new TerminalLaunchError(
      `spawn-${product}: could not start ${command} in ${cwd} (${String(error,)}). Check the working directory, the launcher on PATH and its execute permission. ${cleanup}`,
      { cause: error, },
    );
  }
}

//endregion Terminal launch
