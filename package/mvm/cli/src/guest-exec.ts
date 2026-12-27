/**
 Runs one shell command in a guest through the QEMU guest agent and returns
 the result that provably belongs to it.

 The agent keeps a finished command's result until someone reads it and finds
 it by process ID alone, so a process ID the guest reuses can first return an
 older command's result. Every command therefore prints a fresh marker line
 first, and only a result carrying that marker is returned. A status request
 that gets no answer while the guest is busy is asked again; it says nothing
 about the command.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  createExecMarker,
  type ExecMarker,
  markedExecArgs,
} from './exec-shell.ts';
import { runMarked, } from './guest-exec-marked-run.ts';
import {
  reactosCommandFileArgs,
  reactosRemovalArgs,
  writeReactosCommandFile,
} from './reactos-command-file.ts';
import type { OsFamily, } from './registry.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Public types and limits

/**
 Result of executing a command inside a VM via guest agent.
 */
export type ExecResult = {
  stdout: string;
  stderr: string;
  exitCode: number;
  /**
   Exact bytes standard output carried, when a backend keeps them apart from
   the UTF-8 text of {@link stdout}.
   */
  stdoutBytes?: Buffer;
  /**
   Exact bytes standard error carried, when a backend keeps them apart from
   the UTF-8 text of {@link stderr}.
   */
  stderrBytes?: Buffer;
  /**
   Whether the backend already passed both streams onward as they arrived, so
   a caller that gave chunk sinks must not write the captured streams again.
   */
  streamed?: boolean;
};

/**
 Time limits of one guest command run.

 @example
 ```ts
 const patient: GuestExecLimits = { ...DEFAULT_GUEST_EXEC_LIMITS, unresponsiveLimitMs: 900_000 };
 ```
 */
export type GuestExecLimits = {
  /**
   Seconds libvirt waits for the agent to answer one request.
   */
  readonly agentCallTimeoutSeconds: number;
  /**
   Milliseconds between status requests while the command runs.
   */
  readonly pollIntervalMs: number;
  /**
   Milliseconds of status requests failing in a row after which the run gives up.
   */
  readonly unresponsiveLimitMs: number;
};

/**
 Default limits: a busy guest gets a minute per request and five minutes of
 unanswered requests before the run gives up. libvirt's own default of five
 seconds per request was observed to lapse while a guest extracted an archive.
 */
export const DEFAULT_GUEST_EXEC_LIMITS: GuestExecLimits = {
  agentCallTimeoutSeconds: 60,
  pollIntervalMs: 250,
  unresponsiveLimitMs: 300_000,
};

//endregion Public types and limits



//region Run

/**
 Runs a shell command in a guest and returns its own output and exit status.

 @param command - Shell command to run; passed to the guest's shell unchanged after a marker statement

 @param domain - Prefixed libvirt domain name

 @param limits - Time limits; defaults to {@link DEFAULT_GUEST_EXEC_LIMITS}

 @param osFamily - Guest OS family, which selects the shell's argument form

 @param shell - Shell executable in the guest

 @returns Captured stdout, stderr, and exit code of this command

 @throws {@link GuestExecLaunchError} when the agent refused the launch or did not confirm it

 @throws {@link GuestExecStatusUnavailableError} when the domain is gone or the agent stays silent past the limit

 @throws {@link GuestExecAttributionError} when no reported result carries this command's marker

 @throws {@link GuestExecOutputTooLargeError} when the finished result is larger than libvirt hands over

 @example
 ```ts
 const result = await runGuestCommand({
   command: 'uname -a',
   domain: 'mvm-dev-01',
   osFamily: 'linux',
   shell: '/bin/bash',
 });
 ```
 */
export async function runGuestCommand({
  command,
  domain,
  limits = DEFAULT_GUEST_EXEC_LIMITS,
  osFamily,
  shell,
}: {
  readonly command: string;
  readonly domain: string;
  readonly limits?: GuestExecLimits;
  readonly osFamily: OsFamily;
  readonly shell: string;
},): Promise<ExecResult> {
  /**
   Logger scoped to this run so log lines carry the function name.
   */
  const rl = tagged({
    tag: runGuestCommand.name,
    l,
  },);
  /**
   Marker only this launch knows; ties a reported result to this command.
   */
  const marker = createExecMarker();
  if (osFamily === 'reactos') {
    return await runReactosCommand({
      command,
      domain,
      limits,
      marker,
    },);
  }
  /**
   Shell-specific `path` and `arg` array that print the marker, then run the command.
   */
  const {
    arg,
    path,
  } = markedExecArgs({
    command,
    marker,
    osFamily,
    shell,
  },);
  rl.debug(`executing command in ${domain} (${osFamily}, ${path}): ${command}`,);
  return await runMarked({
    arg,
    domain,
    limits,
    marker,
    path,
  },);
}

/**
 Runs a command in a ReactOS guest from a command file of its own, then removes
 the file (`reactos-command-file.ts`).

 A removal that fails is logged and leaves the command's result alone: the file
 is a few hundred bytes under `C:\mvm\exec`, and the command already ran.

 @param command - the command line the caller gave

 @param domain - Prefixed libvirt domain name

 @param limits - Time limits of the run

 @param marker - Marker the command file prints first

 @returns Captured stdout, stderr, and exit code of this command

 @throws {@link GuestExecLaunchError} when the agent refused the launch or did not confirm it

 @throws {@link GuestExecStatusUnavailableError} when the domain is gone or the agent stays silent past the limit

 @throws {@link GuestExecAttributionError} when no reported result carries this command's marker

 @example
 ```ts
 const result = await runReactosCommand({ command: 'ver', domain: 'mvm-ros', limits, marker });
 ```
 */
async function runReactosCommand({
  command,
  domain,
  limits,
  marker,
}: {
  readonly command: string;
  readonly domain: string;
  readonly limits: GuestExecLimits;
  readonly marker: ExecMarker;
},): Promise<ExecResult> {
  /**
   Logger scoped to this run so the file's fate is attributable.
   */
  const rl = tagged({
    tag: runReactosCommand.name,
    l,
  },);
  /**
   The command file's path in the guest.
   */
  const file = await writeReactosCommandFile({
    command,
    domain,
    marker,
  },);
  rl.debug(`executing command file ${file} in ${domain}: ${command}`,);
  /**
   The command's own result.
   */
  const result = await runMarked({
    ...reactosCommandFileArgs(file,),
    domain,
    limits,
    marker,
  },);
  /**
   Marker the removal prints first, so its own result is the one read.
   */
  const removalMarker = createExecMarker();
  try {
    await runMarked({
      ...reactosRemovalArgs({
        file,
        marker: removalMarker,
      },),
      domain,
      limits,
      marker: removalMarker,
    },);
  }
  catch (error) {
    rl.warn(`the command file ${file} in ${domain} could not be removed after it ran: ${String(error,)}`,);
  }
  return result;
}

//endregion Run
