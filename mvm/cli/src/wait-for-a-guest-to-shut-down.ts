/**
 The wait for a guest to shut down: it ends when the machine is off, when it
 crashed, or when the guest has stopped working. No short fixed time ends a
 shutdown that is still going on, because a bake that gives up here throws away
 everything its guest did.

 A slow shutdown and a hanging one are told apart by the rule of
 `guest-disk-writes.ts`, read from outside: the bytes written to the guest's
 disks. A guest is not called hanging before {@link SHUTDOWN_LEAST_WAIT_MS},
 and a request it may never have got is sent again meanwhile.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  MS_PER_MINUTE,
  MS_PER_SECOND,
} from '@monochromatic-dev/const-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from './config.ts';
import {
  GUEST_HANGING,
  GUEST_PROGRESS_BYTES,
  GUEST_STALL_MS,
  type GuestDiskProgress,
  guestDiskProgressAfter,
  guestWrittenBytes,
} from './guest-disk-writes.ts';
import { shutdownVm, } from './virsh-wait.ts';
import { virsh, } from './virsh.ts';

/**
 Logger root of this module.
 */
const l = tagged({ tag: 'mvm', },);

//region Limits

/**
 Seconds between two sendings of the shutdown request.
 */
const ASK_AGAIN_SECONDS = 10;

/**
 Minutes of {@link SHUTDOWN_LEAST_WAIT_MS}.
 */
const LEAST_WAIT_MINUTES = 35;

/**
 Shortest time after which a guest asked to shut down may be called hanging.
 systemd forces a power-off that has not finished after 30 minutes
 (`poweroff.target`: `JobTimeoutSec=30min`, `JobTimeoutAction=poweroff-force`),
 so a systemd guest is given that long to end itself, and five minutes for the
 forced power-off.
 */
export const SHUTDOWN_LEAST_WAIT_MS: number = LEAST_WAIT_MINUTES * MS_PER_MINUTE;

/**
 Limits of one wait for a shutdown.

 @example
 ```ts
 const limits: ShutdownWaitLimits = { ...DEFAULT_SHUTDOWN_WAIT_LIMITS, leastMs: 0 };
 ```
 */
export type ShutdownWaitLimits = {
  /**
   Milliseconds after which the request is sent again to a guest still running.
   */
  readonly askAgainMs: number;
  /**
   Milliseconds before which the guest is never called hanging.
   */
  readonly leastMs: number;
  /**
   Milliseconds between two looks at the guest.
   */
  readonly pollIntervalMs: number;
  /**
   Bytes written within {@link ShutdownWaitLimits.stallMs} that count as working.
   */
  readonly progressBytes: number;
  /**
   Milliseconds without that many bytes written after which the guest is hanging.
   */
  readonly stallMs: number;
};

/**
 Limits a shutdown is waited for with.
 */
export const DEFAULT_SHUTDOWN_WAIT_LIMITS: ShutdownWaitLimits = {
  askAgainMs: ASK_AGAIN_SECONDS * MS_PER_SECOND,
  leastMs: SHUTDOWN_LEAST_WAIT_MS,
  pollIntervalMs: MS_PER_SECOND,
  progressBytes: GUEST_PROGRESS_BYTES,
  stallMs: GUEST_STALL_MS,
};

//endregion Limits

/**
 A guest that will not reach a clean power-off: it crashed, it stopped working,
 or the caller's deadline passed.
 */
export class GuestDidNotShutDownError extends Error {
  /**
   State libvirt reported at the last look.
   */
  readonly state: string;

  /**
   @param state - state libvirt reported at the last look

   @param message - what was observed
   */
  constructor({
    message,
    state,
  }: {
    readonly message: string;
    readonly state: string;
  },) {
    super(message,);
    this.name = 'GuestDidNotShutDownError';
    this.state = state;
  }
}

/**
 Sentinel for a wait on a guest that shuts itself down, which has no request to send again.
 */
const NO_REQUEST: unique symbol = Symbol('waitForShutdown waits on a guest that powers ITSELF off, so it sends no request',);

/**
 Looks at a guest until its machine is off.

 @param deadlineMs - longest the whole wait may take

 @param limits - how often to look and ask, and what counts as hanging

 @param name - VM name without the mvm- prefix

 @param askAgain - sends the request once more, or {@link NO_REQUEST}

 @param signal - ends the wait once aborted

 @throws {@link GuestDidNotShutDownError} when the machine crashed, the guest
 stopped working or the deadline passed
 */
async function lookUntilOff({
  askAgain,
  deadlineMs,
  limits,
  name,
  signal,
}: {
  readonly askAgain: (() => Promise<void>) | typeof NO_REQUEST;
  readonly deadlineMs: number;
  readonly limits: ShutdownWaitLimits;
  readonly name: string;
  readonly signal?: AbortSignal;
},): Promise<void> {
  /**
   Logger of this wait.
   */
  const rl = tagged({
    tag: lookUntilOff.name,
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
   When the stall window first opens, so that it closes no sooner than the least wait.
   */
  const judgedFrom = startTime + Math.max(
    0,
    limits.leastMs - limits.stallMs,
  );
  /**
   The last look that showed the guest working, and when the request last went out.
   */
  const seen: {
    asked: number;
    working: GuestDiskProgress;
  } = {
    asked: startTime,
    working: {
      at: startTime,
      bytes: 0,
    },
  };

  rl.info(`waiting for VM ${name} to shut down...`,);

  for (;;) {
    /**
     Machine state as libvirt names it.
     */
    // oxlint-disable-next-line no-await-in-loop -- one look after another
    const state = await virsh({ args: [
      'domstate',
      domain,
    ], },);
    // Asked after the state: a caller that aborts and then switches the machine off must not see it off.
    signal?.throwIfAborted();
    if (state === 'shut off') {
      rl.info(`VM ${name} has shut down`,);
      return;
    }
    if (state === 'crashed') {
      throw new GuestDidNotShutDownError({
        message: `VM ${name} did not shut down: its machine crashed`,
        state,
      },);
    }
    /**
     Milliseconds since the request last went out.
     */
    const unasked = Date.now()
      - seen.asked;
    if ((askAgain !== NO_REQUEST)
      && (state === 'running')
      && (unasked >= limits.askAgainMs)) {
      rl.debug(`VM ${name} is still running, asking it to shut down again`,);
      // oxlint-disable-next-line no-await-in-loop -- one request after another
      await askAgain();
      seen.asked = Date.now();
    }
    /**
     Bytes the guest has written by now.
     */
    // oxlint-disable-next-line no-await-in-loop -- one look after another
    const bytes = await guestWrittenBytes(domain,);
    /**
     Time of this look.
     */
    const now = Date.now();
    /**
     The last sign of work after this look; before the window opens, this look.
     */
    const progress = (now < judgedFrom)
      ? {
        at: now,
        bytes,
      }
      : guestDiskProgressAfter({
        bytes,
        limits,
        now,
        progress: seen.working,
      },);
    if (progress === GUEST_HANGING) {
      /**
       The last look that showed the guest working.
       */
      const { working, } = seen;
      /**
       Bytes written since that look, and the seconds since it and since the wait began.
       */
      const quiet = {
        bytes: bytes - working.bytes,
        seconds: (now - working.at) / MS_PER_SECOND,
        waited: (now - startTime) / MS_PER_SECOND,
      };
      throw new GuestDidNotShutDownError({
        message: `VM ${name} did not shut down: ${String(quiet.waited,)}s after the wait began, its guest had written ${
          String(quiet.bytes,)
        } bytes to its disks in the last ${String(quiet.seconds,)}s, under the ${
          String(limits.progressBytes,)
        } a working guest writes, so it hangs`,
        state,
      },);
    }
    seen.working = progress;
    if ((now - startTime) >= deadlineMs) {
      throw new GuestDidNotShutDownError({
        message: `VM ${name} did not shut down within ${String(deadlineMs / MS_PER_SECOND,)}s`,
        state,
      },);
    }
    rl.debug(`VM state: ${state} (${String(Math.round((now - startTime) / MS_PER_SECOND,),)}s elapsed)`,);
    // oxlint-disable-next-line no-await-in-loop -- deliberate serial polling delay
    await wait(limits.pollIntervalMs,);
  }
}

/**
 Waits for a guest that shuts itself down, such as an installer's last command.

 @param deadlineMs - longest the whole wait may take, for a caller whose guest
 could keep writing without ever ending; omitted, no total time ends the wait

 @param limits - how often to look and what counts as hanging

 @param name - VM name without the mvm- prefix

 @throws {@link GuestDidNotShutDownError} when the machine crashed, the guest
 stopped working or the deadline passed

 @example
 ```ts
 await waitForShutdown({ name: 'template-bake-reactos' });
 ```
 */
export async function waitForShutdown({
  deadlineMs = Number.POSITIVE_INFINITY,
  limits = DEFAULT_SHUTDOWN_WAIT_LIMITS,
  name,
}: {
  readonly deadlineMs?: number;
  readonly limits?: ShutdownWaitLimits;
  readonly name: string;
},): Promise<void> {
  await lookUntilOff({
    askAgain: NO_REQUEST,
    deadlineMs,
    limits,
    name,
  },);
}

/**
 Asks a guest to shut down through its agent and waits until its machine is off,
 asking again while it goes on running.

 @param limits - how often to look and ask, and what counts as hanging

 @param name - VM name without the mvm- prefix

 @param signal - ends the wait once aborted, for a caller that then switches the machine off itself

 @throws {@link GuestDidNotShutDownError} when the machine crashed or the guest stopped working

 @throws the signal's reason once it is aborted, also when the machine is off by then

 @example
 ```ts
 await shutDownVm({ name: 'template-bake-fedora' });
 ```
 */
export async function shutDownVm({
  limits = DEFAULT_SHUTDOWN_WAIT_LIMITS,
  name,
  signal,
}: {
  readonly limits?: ShutdownWaitLimits;
  readonly name: string;
  readonly signal?: AbortSignal;
},): Promise<void> {
  await shutdownVm({ name, },);
  await lookUntilOff({
    askAgain: async function askAgain(): Promise<void> {
      await shutdownVm({ name, },);
    },
    deadlineMs: Number.POSITIVE_INFINITY,
    limits,
    name,
    ...((signal === undefined) ? {} : { signal, }),
  },);
}
