/**
 Core libvirt/virsh operations for VM management.
 
 @module
 */

import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { MS_PER_SECOND, } from '@monochromatic-dev/const-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  LIBVIRT_URI,
  VM_PREFIX,
} from './config.ts';
import {
  CANNOT_CONNECT_TEXT,
  LibvirtSessionUnavailableError,
  LibvirtUnresponsiveError,
} from './libvirt-errors.ts';
import {
  libvirtTools,
  type ToolCommand,
  toolNotFoundRemedy,
  VIRSH_COMMAND_ENV,
} from './libvirt-tools.ts';
import { libvirtEnv, } from './session-daemon-fallback.ts';
import { pinGuestListener, } from './session-daemon-placement.ts';
import { ensureSessionDaemon, } from './session-daemon.ts';
import {
  CommandFailedError,
  CommandTimedOutError,
  renderCommandLine,
} from './spawn-errors.ts';
import { spawn, } from './spawn.ts';

/**
 Logger root for mvm after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 Milliseconds a virsh call gets unless its caller knows better.

 mvm starts the session daemon itself before its first call (see
 `session-daemon.ts`), measured at a few seconds on a cold host; no operation
 mvm asks for takes minutes, so a call still running after two is stuck.
 */
export const VIRSH_DEADLINE_MS = 120_000;

/**
 Environment variable overriding {@link VIRSH_DEADLINE_MS}, in milliseconds, for
 a test that cannot wait a real two minutes; invalid or non-positive values keep the
 default.
 */
export const VIRSH_TIMEOUT_ENV = 'MVM_VIRSH_TIMEOUT_MS';

/**
 Reads the deadline of one virsh call from {@link VIRSH_TIMEOUT_ENV} or
 {@link VIRSH_DEADLINE_MS}.

 @returns milliseconds

 @example
 ```ts
 virshDeadlineMs(); // 120_000 without the variable
 ```
 */
export function virshDeadlineMs(): number {
  /**
   Milliseconds the variable holds, or NaN when it holds anything else.
   */
  const configured = Math.trunc(Number(process.env[VIRSH_TIMEOUT_ENV] ?? '',),);
  return ((Number.isFinite(configured,)) && (configured > 0))
    ? configured
    : VIRSH_DEADLINE_MS;
}

/**
 What one `virsh` call answered: the command line it ran, what it wrote, and the
 failure when it exited nonzero.

 @example
 ```ts
 const answer = await virshAnswer({ args: ['list', '--all'] });
 ```
 */
export type VirshAnswer = {
  /**
   The command line the answer came from, with the tool's own leading arguments.
   */
  readonly commandLine: string;
  /**
   The failure that ended the call, absent when the command exited with status 0.
   */
  readonly failure?: CommandFailedError;
  /**
   What the command wrote to standard output, trimmed.
   */
  readonly output: string;
};

/**
 Runs one virsh command against the user session QEMU/KVM connection, through
 the command {@link libvirtTools} chose for this host.

 @param args - Array of command-line arguments for virsh

 @param deadlineMs - Milliseconds after which the call is stopped

 @param tool - Command that runs virsh on this host

 @returns what the command wrote and how it ended; a nonzero exit is reported in
 `failure` rather than thrown, so a caller that must name what a failed step left
 can read the answer instead of losing it

 @throws {@link LibvirtSessionUnavailableError} when virsh cannot connect to libvirt's session daemon

 @throws {@link LibvirtUnresponsiveError} when virsh is still running at its deadline

 @throws {@link ExecutableNotFoundError} when the command's executable does not exist; the message says how to configure another

 @example
 ```ts
 const answer = await runVirsh({ args: ['list', '--all'], deadlineMs: VIRSH_DEADLINE_MS, tool });
 ```
 */
async function runVirsh({
  args,
  deadlineMs,
  tool,
}: {
  readonly args: readonly string[];
  readonly deadlineMs: number;
  readonly tool: ToolCommand;
},): Promise<VirshAnswer> {
  /**
   Logger scoped to the call so a connection failure is attributable.
   */
  const rl = tagged({
    tag: runVirsh.name,
    l,
  },);
  /**
   Executable and the arguments that precede virsh's own.
   */
  const [command, ...leading] = tool.argv;
  /**
   Pin a fresh listener inside the retry boundary so a new daemon must pass the same checks.
   */
  await using listener = ((args[0] === 'define') || (args[0] === 'start')
    || (args[0] === 'create'))
    ? await pinGuestListener()
    : undefined;
  /**
   What was actually run, which a message quoting the answer names.
   */
  const invoked = [
    ...leading,
    '--connect',
    listener?.uri ?? LIBVIRT_URI,
    ...args,
  ];
  try {
    /**
     What the command wrote to standard output, which the runner trims.
     */
    const wrote = await spawn({
      args: invoked,
      command,
      deadlineMs,
      env: listener === undefined ? libvirtEnv() : {
        LC_ALL: 'C',
        LIBVIRT_AUTOSTART: '0',
      },
      notFoundRemedy: toolNotFoundRemedy({
        command: tool,
        tool: 'virsh',
        variable: VIRSH_COMMAND_ENV,
      },),
    },);
    return {
      commandLine: renderCommandLine({
        args: invoked,
        command,
      },),
      output: wrote,
    };
  }
  catch (error) {
    if (error instanceof CommandTimedOutError) {
      rl.debug(`virsh was stopped at its deadline of ${String(deadlineMs,)} ms`,);
      throw new LibvirtUnresponsiveError({
        cause: error,
        seconds: Math.round(deadlineMs / MS_PER_SECOND,),
        virsh: tool,
      },);
    }
    if ((error instanceof CommandFailedError)
      && error.stderr
        .includes(CANNOT_CONNECT_TEXT,)) {
      rl.debug('virsh could not connect to the session daemon',);
      throw new LibvirtSessionUnavailableError({
        cause: error,
        stderr: error.stderr,
        virsh: tool,
      },);
    }
    if (error instanceof CommandFailedError) {
      /**
       What the command wrote to standard output, which the runner does not trim on a failure.
       */
      const printed = error
        .stdout
        .trim();
      return {
        commandLine: renderCommandLine({
          args: invoked,
          command,
        },),
        failure: error,
        output: printed,
      };
    }
    throw error;
  }
}

/**
 Runs a virsh command against the user session QEMU/KVM connection,
 through the command {@link libvirtTools} chose for this host.

 Makes sure libvirt's session daemon answers first, so that no `virsh` call
 starts one inside this command's cgroup (see `session-daemon.ts`). When a call
 finds the daemon gone anyway, the daemon is started again and the call is
 repeated once.
 
 @param args - Array of command-line arguments for virsh
 
 @param deadlineMs - Milliseconds after which the call is stopped; defaults to {@link VIRSH_DEADLINE_MS}
 
 @returns Trimmed stdout output
 
 @throws {@link LibvirtSessionUnavailableError} when virsh cannot connect to libvirt's session daemon
 
 @throws {@link LibvirtUnresponsiveError} when virsh is still running at its deadline
 
 @throws {@link ExecutableNotFoundError} when the command's executable does not exist; the message says how to configure another
 
 @throws {@link CommandFailedError} when virsh exits with non-zero code for another reason
 
 @example
 ```ts
 const output = await virsh({ args: ['list', '--all'] });
 ```
 */
export async function virsh({
  args,
  deadlineMs = virshDeadlineMs(),
}: {
  readonly args: readonly string[];
  readonly deadlineMs?: number;
},): Promise<string> {
  /**
   Everything the call answered.
   */
  const answer = await virshAnswer({
    args,
    deadlineMs,
  },);
  if (answer.failure !== undefined)
    throw answer.failure;
  return answer.output;
}

/**
 Runs a virsh command the way {@link virsh} does and hands back what it answered,
 including the failure itself when the command exited nonzero.

 A destroy names what a failed step left standing, so it reads the answer rather
 than catching the same failure twice.

 @param args - Array of command-line arguments for virsh

 @param deadlineMs - Milliseconds after which the call is stopped; defaults to {@link VIRSH_DEADLINE_MS}

 @returns what the command wrote and how it ended

 @throws {@link LibvirtSessionUnavailableError} when virsh cannot connect to libvirt's session daemon, even after one restart of it

 @throws {@link LibvirtUnresponsiveError} when virsh is still running at its deadline

 @throws {@link ExecutableNotFoundError} when the command's executable does not exist; the message says how to configure another

 @example
 ```ts
 const answer = await virshAnswer({ args: ['domstate', 'mvm-dev'] });
 if (answer.failure !== undefined) console.error(answer.failure.stderr);
 ```
 */
export async function virshAnswer({
  args,
  deadlineMs = virshDeadlineMs(),
}: {
  readonly args: readonly string[];
  readonly deadlineMs?: number;
},): Promise<VirshAnswer> {
  /**
   Logger scoped to the call so a restart is attributable.
   */
  const rl = tagged({
    tag: virshAnswer.name,
    l,
  },);
  /**
   Command that runs virsh on this host.
   */
  const { virsh: tool, } = await libvirtTools();
  await ensureSessionDaemon();
  try {
    return await runVirsh({
      args,
      deadlineMs,
      tool,
    },);
  }
  catch (error) {
    if (!(error instanceof LibvirtSessionUnavailableError))
      throw error;

    // The daemon exited since mvm asked, as it does after its idle timeout. Starting it again here keeps virsh from
    // starting it inside this command's cgroup.
    rl.debug('the session daemon stopped answering; starting it again',);
    await ensureSessionDaemon({ force: true, },);
    return runVirsh({
      args,
      deadlineMs,
      tool,
    },);
  }
}

/**
 Defines a VM in libvirt from an XML string.
 Writes the XML to a file in the VM directory, then calls `virsh define`.
 
 @param vmDir - Directory to write the XML file into
 
 @param xml - XML content for the domain definition
 
 @example
 ```ts
 await defineVm({ vmDir: '/vms/myvm', xml: domainXmlString });
 ```
 */
export async function defineVm(
  {
    vmDir,
    xml,
  }: {
    readonly vmDir: string;
    readonly xml: string;
  },
): Promise<void> {
  /**
   XML written to disk because virsh define expects a file path, not stdin.
   */
  const xmlPath = join(
    vmDir,
    'domain.xml',
  );
  await writeFile(
    xmlPath,
    xml,
  );
  await virsh({ args: [
    'define',
    xmlPath,
  ], },);
}

/**
 Starts a defined VM.
 
 @param name - VM name without the mvm- prefix
 
 @example
 ```ts
 await startVm({ name: 'win11' });
 ```
 */
export async function startVm({ name, }: { readonly name: string; },): Promise<void> {
  await virsh({ args: [
    'start',
    `${VM_PREFIX}${name}`,
  ], },);
}

/**
 Force-stops a running VM (equivalent to pulling the power cord).
 
 @param name - VM name without the mvm- prefix
 
 @example
 ```ts
 await destroyVm({ name: 'win11' });
 ```
 */
export async function destroyVm({ name, }: { readonly name: string; },): Promise<void> {
  await destroyVmAnswer({ name, },);
}

/**
 Force-stops a running VM and hands back what the command answered, including the
 failure, so a destroy can name what a failed stop left running.

 @param name - VM name without the mvm- prefix

 @returns what the command wrote and how it ended

 @example
 ```ts
 const answer = await destroyVmAnswer({ name: 'win11' });
 ```
 */
export function destroyVmAnswer({ name, }: { readonly name: string; },): Promise<VirshAnswer> {
  return virshAnswer({ args: [
    'destroy',
    `${VM_PREFIX}${name}`,
  ], },);
}

/**
 Removes a VM definition and deletes all associated storage volumes.
 
 @param name - VM name without the mvm- prefix
 
 @example
 ```ts
 await undefineVm({ name: 'win11' });
 ```
 */
export async function undefineVm({ name, }: { readonly name: string; },): Promise<void> {
  await undefineVmAnswer({ name, },);
}

/**
 Removes a VM definition, with the storage volumes the definition names, and hands
 back what the command answered, including the failure, so a destroy can name what
 a failed undefine left standing.

 @param name - VM name without the mvm- prefix

 @returns what the command wrote and how it ended

 @example
 ```ts
 const answer = await undefineVmAnswer({ name: 'win11' });
 ```
 */
export function undefineVmAnswer({ name, }: { readonly name: string; },): Promise<VirshAnswer> {
  return virshAnswer({ args: [
    'undefine',
    `${VM_PREFIX}${name}`,
    '--remove-all-storage',
  ], },);
}

/**
 Domain states in which nothing of the machine is still running, so nothing holds
 its disk open and nothing will run from it again.

 `shut off` is a domain that stopped, and `crashed` one whose process ended
 without a clean shutdown; libvirt's other states (`running`, `blocked`, `paused`,
 `pmsuspended`, `shutdown`) all name a domain that still holds its disk.
 */
export const DOMAIN_STOPPED_STATES: ReadonlySet<string> = new Set([
  'crashed',
  'shut off',
],);

/**
 Reads the state libvirt reports for a machine, which says whether anything of it
 is still running.

 @param name - VM name without the mvm- prefix

 @returns the state name virsh printed, such as `running` or `shut off`

 @throws {@link CommandFailedError} when libvirt cannot report the state, which a domain it does not define does

 @example
 ```ts
 const state = await domainState({ name: 'dev-01' }); // 'shut off'
 ```
 */
export function domainState({ name, }: { readonly name: string; },): Promise<string> {
  return virsh({ args: [
    'domstate',
    `${VM_PREFIX}${name}`,
  ], },);
}

/**
 Lists all VMs managed by this tool (those with the `mvm-` prefix).
 
 @returns Array of VM names without the prefix
 
 @example
 ```ts
 const vms = await listVms(); // e.g. ['win11', 'fedora']
 ```
 */
export async function listVms(): Promise<readonly string[]> {
  /**
   Raw virsh list output filtered for the mvm- prefix on subsequent lines.
   */
  const output = await virsh({ args: [
    'list',
    '--all',
    '--name',
  ], },);
  return output
    .split('\n',)
    .filter(function startsWithPrefix(line,) {
      return line.startsWith(VM_PREFIX,);
    },)
    .map(function stripPrefix(line,) {
      return line.slice(VM_PREFIX.length,);
    },);
}
