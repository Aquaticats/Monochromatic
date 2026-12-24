/**
 The wait for a Linux template bake: it ends when the guest says its setup
 finished, when the guest says it failed, when its machine is off, or when the
 guest has stopped working. No fixed time ends a bake that is still working,
 because how long a setup takes depends on a package mirror and on how busy
 this computer is.

 What the guest says comes from two places. The marker file the bake's own
 commands write last says the setup finished. `cloud-init status --format=json`,
 run by the guest agent, says cloud-init's run is over; a run that is over with
 no marker failed. A guest whose agent cannot answer (not installed yet, or
 confined by SELinux) says nothing, and only the disk rule bounds it.

 "Working" is read from outside the guest, from the bytes libvirt says it has
 written to its disks. A guest that writes fewer than
 {@link LINUX_BAKE_PROGRESS_BYTES} in {@link LINUX_BAKE_STALL_MS} is hanging.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  MS_PER_MINUTE,
  MS_PER_SECOND,
} from '@monochromatic-dev/const-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import {
  agentCommand,
  GuestAgentReplyError,
  GuestAgentUnreachableError,
} from './agent-command.ts';
import { GUEST_BAKE_READY_MARKER_PATH, } from './cloud-init-init-systems.ts';
import { VM_PREFIX, } from './config.ts';
import {
  GuestExecAttributionError,
  GuestExecLaunchError,
  GuestExecStatusUnavailableError,
} from './guest-exec-errors.ts';
import {
  DEFAULT_GUEST_EXEC_LIMITS,
  runGuestCommand,
} from './guest-exec.ts';
import { FILE_COMMAND_TIMEOUT_SECONDS, } from './guest-file.ts';
import { virsh, } from './virsh.ts';

/**
 Logger root of this module.
 */
const l = tagged({ tag: 'mvm', },);

//region Limits

/**
 Minutes of {@link LINUX_BAKE_STALL_MS}.
 */
const STALL_MINUTES = 20;

/**
 Mebibytes of {@link LINUX_BAKE_PROGRESS_BYTES}.
 */
const PROGRESS_MEBIBYTES = 16;

/**
 Bytes in one kibibyte, and kibibytes in one mebibyte.
 */
const BYTES_PER_KIBIBYTE = 1_024;

/**
 Seconds between two looks at the guest.
 */
const POLL_SECONDS = 5;

/**
 Longest a bake may go without writing {@link LINUX_BAKE_PROGRESS_BYTES} before
 its guest counts as hanging. Twenty minutes: measured on 2026-12-23 on this
 computer, idle guests booted from the Ubuntu and Fedora templates wrote 1.1 MiB
 and 3.8 MiB in eight minutes, so an idle guest writes about 10 MiB in this
 window, less than the bytes that count as progress.
 */
export const LINUX_BAKE_STALL_MS: number = STALL_MINUTES * MS_PER_MINUTE;

/**
 Bytes a guest must write within {@link LINUX_BAKE_STALL_MS} to count as
 working: 16 MiB, above what the measured idle guests write in that time.
 A download slower than this asks for, about 14 KB each second for twenty
 minutes on end with nothing else written, is read as a hang.
 */
export const LINUX_BAKE_PROGRESS_BYTES: number = PROGRESS_MEBIBYTES
  * BYTES_PER_KIBIBYTE
  * BYTES_PER_KIBIBYTE;

/**
 Milliseconds between two looks at the guest. Each look runs `cloud-init status`
 in the guest, so it is not made every second.
 */
const LINUX_BAKE_POLL_INTERVAL_MS = POLL_SECONDS * MS_PER_SECOND;

/**
 Limits of one wait for a bake.

 @example
 ```ts
 const limits: LinuxBakeWaitLimits = { ...DEFAULT_LINUX_BAKE_WAIT_LIMITS, stallMs: 60_000 };
 ```
 */
export type LinuxBakeWaitLimits = {
  /**
   Milliseconds between two looks at the guest.
   */
  readonly pollIntervalMs: number;
  /**
   Bytes written within {@link LinuxBakeWaitLimits.stallMs} that count as working.
   */
  readonly progressBytes: number;
  /**
   Milliseconds without that many bytes written after which the guest is hanging.
   */
  readonly stallMs: number;
};

/**
 Limits a bake waits with.
 */
export const DEFAULT_LINUX_BAKE_WAIT_LIMITS: LinuxBakeWaitLimits = {
  pollIntervalMs: LINUX_BAKE_POLL_INTERVAL_MS,
  progressBytes: LINUX_BAKE_PROGRESS_BYTES,
  stallMs: LINUX_BAKE_STALL_MS,
};

//endregion Limits

//region What cloud-init says

/**
 What `cloud-init status` said about a run that is over.
 */
type FinishedCloudInit = {
  /**
   `extended_status`, or `status` when cloud-init gives no extended one.
   */
  readonly status: string;
  /**
   Errors and recoverable errors cloud-init recorded, as JSON.
   */
  readonly recorded: string;
};

/**
 Sentinel for a guest that has not said its cloud-init run is over.
 */
const NOT_SAID_OVER: unique symbol = Symbol('the guest has not said that cloud-init is over',);

/**
 Reads the answer of `cloud-init status --format=json`.

 The command exits 1 for errors and 2 for recoverable errors while still
 printing the answer (`cloudinit/cmd/status.py`), so the text is read and the
 exit status is not. A run is over when `status` is `done` or `disabled`, or
 when it is `error` with `extended_status` `error - done`; `error - running`
 is a run still going.

 @param text - standard output of the command

 @returns what a finished run recorded, or {@link NOT_SAID_OVER}
 */
function finishedCloudInit(text: string,): FinishedCloudInit | typeof NOT_SAID_OVER {
  if (!text.trimStart()
    .startsWith('{',)) {
    return NOT_SAID_OVER;
  }
  /**
   Parsed answer, unknown until narrowed.
   */
  const answer: unknown = JSON.parse(text,);
  if (!isRecord(answer,)) {
    return NOT_SAID_OVER;
  }
  /**
   The two status words; `extended_status` is absent before cloud-init 23.4.
   */
  const {
    extended_status: extendedStatus,
    status,
  } = answer;
  if ((status !== 'done')
    && (status !== 'disabled')
    && (extendedStatus !== 'error - done')) {
    return NOT_SAID_OVER;
  }
  return {
    recorded: JSON.stringify({
      errors: answer.errors,
      recoverable_errors: answer.recoverable_errors,
    },),
    status: String(extendedStatus ?? status,),
  };
}

/**
 Asks the guest whether its cloud-init run is over.

 @param domain - prefixed libvirt domain name

 @returns what a finished run recorded, or {@link NOT_SAID_OVER} when the run
 goes on or the guest cannot be asked
 */
async function askCloudInit(domain: string,): Promise<FinishedCloudInit | typeof NOT_SAID_OVER> {
  /**
   Logger of this question.
   */
  const rl = tagged({
    tag: askCloudInit.name,
    l,
  },);
  try {
    /**
     What the status command printed.
     */
    const result = await runGuestCommand({
      command: 'cloud-init status --format=json',
      domain,
      limits: {
        ...DEFAULT_GUEST_EXEC_LIMITS,
        // One unanswered minute hands the wait back to the disk rule.
        unresponsiveLimitMs: MS_PER_MINUTE,
      },
      osFamily: 'linux',
      shell: '/bin/sh',
    },);
    return finishedCloudInit(result.stdout,);
  }
  catch (error) {
    if ((error instanceof GuestExecLaunchError)
      || (error instanceof GuestExecStatusUnavailableError)
      || (error instanceof GuestExecAttributionError)) {
      rl.debug(`${domain} could not be asked about cloud-init: ${error.message}`,);
      return NOT_SAID_OVER;
    }
    throw error;
  }
}

//endregion What cloud-init says

//region What the guest shows from outside

/**
 Whether the marker the bake's commands write last stands in the guest.

 @param domain - prefixed libvirt domain name

 @returns `false` when it is missing or the agent cannot be asked
 */
async function bakeReadyMarkerStands(domain: string,): Promise<boolean> {
  /**
   Logger of this look.
   */
  const rl = tagged({
    tag: bakeReadyMarkerStands.name,
    l,
  },);
  try {
    /**
     Agent handle of the marker file.
     */
    const handle = await agentCommand({
      domain,
      execute: 'guest-file-open',
      parameters: {
        mode: 'rb',
        path: GUEST_BAKE_READY_MARKER_PATH,
      },
      timeoutSeconds: FILE_COMMAND_TIMEOUT_SECONDS,
    },);
    try {
      await agentCommand({
        domain,
        execute: 'guest-file-close',
        parameters: { handle, },
        timeoutSeconds: FILE_COMMAND_TIMEOUT_SECONDS,
      },);
    }
    catch (error) {
      // The marker's existence proves the bake finished even when closing its handle did not answer.
      rl.debug(`closing the bake-ready marker in ${domain} failed: ${String(error,)}`,);
    }
    return true;
  }
  catch (error) {
    if ((error instanceof GuestAgentReplyError) || (error instanceof GuestAgentUnreachableError)) {
      rl.debug(`no bake-ready marker in ${domain} yet: ${error.message}`,);
      return false;
    }
    throw error;
  }
}

/**
 Bytes the machine has written to all its disks since it started, as
 `virsh domstats --block` prints them: lines such as `  block.0.wr.bytes=4096`.

 @param domain - prefixed libvirt domain name

 @returns the sum over every disk
 */
async function writtenBytes(domain: string,): Promise<number> {
  /**
   What libvirt printed.
   */
  const stats = await virsh({ args: [
    'domstats',
    '--block',
    domain,
  ], },);
  /**
   One statistic a line.
   */
  const lines = stats.split('\n',);
  return lines.reduce(
    function addWrittenBytes(
      total,
      line,
    ) {
      /**
       Name and value of one statistic.
       */
      const [name = '', value = '',] = line.trim()
        .split('=',);
      return (name.startsWith('block.',) && name.endsWith('.wr.bytes',))
        ? total + Number(value,)
        : total;
    },
    0,
  );
}

//endregion What the guest shows from outside

/**
 The last look that showed the guest working: when it was, and the bytes
 written by then.
 */
export type LinuxBakeProgress = {
  readonly at: number;
  readonly bytes: number;
};

/**
 Sentinel for a guest that has written too little for too long.
 */
export const LINUX_BAKE_HANGING: unique symbol = Symbol('a virtual machine wrote almost nothing for the whole stall window, so its setup hangs',);

/**
 Judges one look at what the guest has written. Enough bytes since the last
 sign of work are a new sign of work, from which the stall window starts again.

 @param bytes - bytes written by now

 @param limits - what counts as working, and how long may pass without it

 @param now - time of this look, in epoch milliseconds

 @param progress - the last look that showed the guest working

 @returns the last sign of work after this look, or {@link LINUX_BAKE_HANGING}

 @example
 ```ts
 linuxBakeProgressAfter({ bytes: 0, limits: DEFAULT_LINUX_BAKE_WAIT_LIMITS, now: 0, progress: { at: 0, bytes: 0 } });
 ```
 */
export function linuxBakeProgressAfter({
  bytes,
  limits,
  now,
  progress,
}: {
  readonly bytes: number;
  readonly limits: LinuxBakeWaitLimits;
  readonly now: number;
  readonly progress: LinuxBakeProgress;
},): LinuxBakeProgress | typeof LINUX_BAKE_HANGING {
  if ((bytes - progress.bytes) >= limits.progressBytes) {
    return {
      at: now,
      bytes,
    };
  }
  return ((now - progress.at) >= limits.stallMs) ? LINUX_BAKE_HANGING : progress;
}

/**
 A Linux template bake that will not finish: its guest says it failed, its
 machine is off, it has stopped working, or the caller's deadline passed.
 */
export class LinuxTemplateBakeError extends Error {
  /**
   @param message - what was observed and what to do about it
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'LinuxTemplateBakeError';
  }
}

/**
 Waits until the setup of a Linux template bake has finished in its guest.

 @param deadlineMs - longest the whole wait may take, for a caller with an outer
 bound of its own; omitted, no total time ends the wait

 @param limits - how often to look and what counts as hanging

 @param name - VM name without the mvm- prefix

 @throws {@link LinuxTemplateBakeError} when the guest failed, its machine is off,
 it stopped working or the deadline passed

 @example
 ```ts
 await waitForLinuxTemplateBake({ name: 'template-bake-fedora' });
 ```
 */
export async function waitForLinuxTemplateBake({
  deadlineMs = Number.POSITIVE_INFINITY,
  limits = DEFAULT_LINUX_BAKE_WAIT_LIMITS,
  name,
}: {
  readonly deadlineMs?: number;
  readonly limits?: LinuxBakeWaitLimits;
  readonly name: string;
},): Promise<void> {
  /**
   Logger of this wait.
   */
  const rl = tagged({
    tag: waitForLinuxTemplateBake.name,
    l,
  },);
  /**
   Prefixed libvirt domain name.
   */
  const domain = `${VM_PREFIX}${name}`;
  /**
   When the wait began.
   */
  const startTime = Date.now();
  /**
   Bytes written and the time, at the last look that showed the guest working.
   */
  const working: { last: LinuxBakeProgress; } = {
    last: {
      at: startTime,
      bytes: 0,
    },
  };

  rl.info(`waiting for the template bake in ${name} to finish...`,);

  for (;;) {
    /**
     Machine state as libvirt names it.
     */
    // oxlint-disable-next-line no-await-in-loop -- one look after another
    const state = await virsh({ args: [
      'domstate',
      domain,
    ], },);
    if ((state === 'shut off') || (state === 'crashed')) {
      throw new LinuxTemplateBakeError(
        `the template bake in ${name} failed: its machine is ${state} before the setup finished. A bake's guest powers itself off when its setup failed and the guest agent is not running, for example when the package mirror did not deliver qemu-guest-agent. Run the command again, and check the mirror if it fails the same way.`,
      );
    }
    // oxlint-disable-next-line no-await-in-loop -- one look after another
    if (await bakeReadyMarkerStands(domain,)) {
      rl.info(`template bake in ${name} finished`,);
      return;
    }
    /**
     What cloud-init says once its run is over.
     */
    // oxlint-disable-next-line no-await-in-loop -- one look after another
    const over = await askCloudInit(domain,);
    if (over !== NOT_SAID_OVER) {
      // The run may have written the marker between the look above and its end.
      // oxlint-disable-next-line no-await-in-loop -- the last look of this wait
      if (await bakeReadyMarkerStands(domain,)) {
        rl.info(`template bake in ${name} finished`,);
        return;
      }
      throw new LinuxTemplateBakeError(
        `the template bake in ${name} failed: cloud-init is over (${over.status}) and the setup did not finish. cloud-init recorded: ${over.recorded}`,
      );
    }
    /**
     Bytes the guest has written by now.
     */
    // oxlint-disable-next-line no-await-in-loop -- one look after another
    const bytes = await writtenBytes(domain,);
    /**
     Time of this look.
     */
    const now = Date.now();
    /**
     The last sign of work after this look.
     */
    const progress = linuxBakeProgressAfter({
      bytes,
      limits,
      now,
      progress: working.last,
    },);
    if (progress === LINUX_BAKE_HANGING) {
      /**
       The last look that showed the guest working.
       */
      const { last, } = working;
      throw new LinuxTemplateBakeError(
        `the template bake in ${name} stopped working: its guest wrote ${
          String(bytes - last.bytes,)
        } bytes to its disks in ${String((now - last.at) / MS_PER_SECOND,)}s, under the ${
          String(limits.progressBytes,)
        } a working setup writes, and did not say that it finished. Run the command again; a package mirror that stopped answering is one cause.`,
      );
    }
    working.last = progress;
    if ((now - startTime) >= deadlineMs) {
      throw new LinuxTemplateBakeError(
        `the template bake in ${name} did not finish within ${String(deadlineMs / MS_PER_SECOND,)}s`,
      );
    }
    rl.debug(`template bake in ${name} not finished yet (${String(Math.round((now - startTime) / MS_PER_SECOND,),)}s elapsed)`,);
    // oxlint-disable-next-line no-await-in-loop -- deliberate serial polling delay
    await wait(limits.pollIntervalMs,);
  }
}
