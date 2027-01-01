import { join, } from 'node:path';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  validateName,
  VM_PREFIX,
  VMS_DIR,
} from './config.ts';
import { shellLineFromWords, } from './exec-shell.ts';
import {
  commandInRunCommitMachineOf,
  runCommitCommandContextOfName,
} from './backend/run-commit/exec-context.ts';
import {
  type ExecResult,
  runGuestCommand,
} from './guest-exec.ts';
import { readVmMeta, } from './meta.ts';

export type { ExecResult, } from './guest-exec.ts';
/**
 The line a guest's shell reads, built from the words a caller gave, exposed for
 built-artifact verification: a test of the quoting needs no machine to read it.

 @internal
 */
export { shellLineFromWords, } from './exec-shell.ts';
/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 Executes a command inside a running VM via the QEMU guest agent.
 Reads VM metadata to determine the correct shell for the guest OS:
 Linux VMs use bash/ash, Windows VMs use PowerShell.
 The result is the one that belongs to this command; see {@link runGuestCommand}.

 The caller's words become the line the guest's shell reads: one word is the
 whole line, several are words of their own.

 The guest agent has no way to hand a command its standard input: it starts the
 program with the agent's own input, so a command that reads its input at once
 reads the end of it. `standardInput: 'forward'` is therefore refused here
 rather than ignored, and the refusal runs nothing.

 @param name - VM name without the mvm- prefix

 @param standardInput - `end`, which is the only input the guest agent can give
 a command

 @param words - words the caller gave, which become the line the guest's shell reads

 @returns Captured stdout, stderr, and exit code

 @throws Error when the caller asks the guest agent to hand input in, which it cannot

 @throws {@link GuestExecLaunchError} when the guest agent refused the launch or did not confirm it

 @throws {@link GuestExecStatusUnavailableError} when the VM is gone or its agent stays silent past the limit

 @throws {@link GuestExecAttributionError} when no result the agent reports belongs to this command

 @throws {@link GuestExecOutputTooLargeError} when the command's output is larger than libvirt hands over

 @example
 ```ts
 // Linux VM
 const result = await exec({ name: 'dev-01', words: ['uname -a'] });

 // Windows VM
 const winResult = await exec({ name: 'win-01', words: ['Get-ComputerInfo'] });
 ```
 */
export async function exec(
  {
    name,
    standardInput = 'end',
    words,
  }: {
    readonly name: string;
    readonly standardInput?: 'end' | 'forward';
    readonly words: readonly string[];
  },
): Promise<ExecResult> {
  validateName(name,);
  if (standardInput === 'forward') {
    throw new Error(
      `mvm cannot hand a libvirt guest's command its standard input: this package starts every guest command through the QEMU guest agent, which passes the command no input this host could write to, so the command reads the end of one; write what the command reads into the guest with \`mvm push\` (or into its shared folder), or run it on a backend that reaches the guest over ssh`,
    );
  }
  /**
   Logger scoped to this exec call so log lines carry the function name.
   */
  const rl = tagged({
    tag: exec.name,
    l,
  },);
  /**
   Stored VM metadata; the osFamily and shell drive the guest-exec invocation shape.
   */
  const meta = await readVmMeta(join(
    VMS_DIR,
    name,
  ),);
  /**
   Line the guest's shell reads, built from the caller's words for this guest's shell.
   */
  const rawCommand = shellLineFromWords({
    osFamily: meta.osFamily,
    words,
  },);
  /**
   Account and checkout of a run-commit machine, when this one is one.
   */
  const context = await runCommitCommandContextOfName({ name, },);
  /**
   Line the guest's shell reads, starting as a run-commit machine's command did.
   */
  const command = commandInRunCommitMachineOf({
    command: rawCommand,
    context,
  },);
  rl.debug(`executing command in VM ${name} (${meta.osFamily}, ${meta.shell})`,);
  return await runGuestCommand({
    command,
    // libvirt namespaces VMs under the prefix.
    domain: `${VM_PREFIX}${name}`,
    osFamily: meta.osFamily,
    shell: meta.shell,
  },);
}
