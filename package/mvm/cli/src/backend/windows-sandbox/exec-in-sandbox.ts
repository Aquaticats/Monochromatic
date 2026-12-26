/**
 Runs one command in a named Windows Sandbox through the temporary task in the
 signed-in session.

 @module
 */

import type { ExecResult, } from '../../exec.ts';
import {
  sandboxHostOf,
  readySandboxNote,
} from './sandbox-host-context.ts';
import { sandboxTaskName, } from './power-shell.ts';
import { runSandboxTask, } from './sandbox-task.ts';

//region Exec

/**
 Runs one command in a named Windows Sandbox and returns both streams and its
 status.

 @param name - machine name without mvm's prefix

 @param words - command words for the guest

 @returns captured stdout, stderr and exit code

 @throws Error when the machine is unknown or the task fails

 @example
 ```ts
 const result = await execWindowsSandbox({ name: 'sb-1', words: ['cmd.exe', '/c', 'exit', '7'] });
 ```
 */
export async function execWindowsSandbox({
  name,
  words,
}: {
  readonly name: string;
  readonly words: readonly string[];
},): Promise<ExecResult> {
  /**
   The host this call reaches.
   */
  const context = await sandboxHostOf();
  /**
   Ready note naming the sandbox.
   */
  const note = await readySandboxNote({
    alias: context.alias,
    name,
  },);
  /**
   What the exec task answered.
   */
  const result = await runSandboxTask({
    alias: context.alias,
    folder: note.folder,
    operation: {
      command: words,
      kind: 'exec',
      sandboxId: note.machineId,
    },
    taskName: sandboxTaskName(note.attempt,),
    winapp: context.winapp,
  },);
  if (result.timedOut) {
    throw new Error(`running the command in Windows Sandbox ${name} on host ${context.alias} timed out`,);
  }
  if (result.status === undefined) {
    throw new Error(`running the command in Windows Sandbox ${name} on host ${context.alias} answered no exit status: ${result.stderr
      .trim()}`,);
  }
  return {
    exitCode: result.status,
    stderr: result.stderr,
    stderrBytes: result.stderrBytes,
    stdout: result.stdout,
    stdoutBytes: result.stdoutBytes,
  };
}

//endregion Exec
