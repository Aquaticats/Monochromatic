/**
 Waiting until a Hyper-V machine answers SSH, ending at its deadline or when the
 host says the machine is gone.
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { HYPER_V_GUEST_USER, } from './guest-user.ts';
import {
  findGuestAddress,
  type GuestAddressLookup,
} from './guest-address.ts';
import { runGuestSsh, } from './guest-ssh.ts';
import { machinePrivateKeyPath, } from './machine-lookup.ts';
import {
  startRelay,
  type HyperVRelay,
} from './relay-session.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Longest brief wait for the deadline task to remove a machine.
 */
const WAIT_UNTIL_GONE_MILLISECONDS = 30_000;

/**
 Milliseconds between looks while waiting for the machine gone.
 */
const WAIT_UNTIL_GONE_POLL_MILLISECONDS = 250;

/**
 Milliseconds a machine's first SSH answer is waited for after its create.
 */
export const HYPER_V_SSH_READY_MILLISECONDS = 120_000;

/**
 Milliseconds between two SSH readiness probes.
 */
const SSH_READY_POLL_MILLISECONDS = 1_000;

/**
 Waits until a machine answers SSH through the relay, polling inside the bound.
 A create whose deadline has passed ends with the time ran out sentence; a
 machine gone on the host ends at once with the same facts.

 @param alias - SSH alias of the host

 @param deadlineMs - deadline instant in milliseconds, when any

 @param folder - attempt folder on the host

 @param machineId - Hyper-V identifier of the machine

 @param machineMac - machine's hardware address

 @param name - machine name

 @param startedAt - start instant in milliseconds

 @throws Error when no SSH answer came, the deadline passed, or the machine is gone

 @example
 ```ts
 await waitForHyperVSshReady({
   alias: 'x13-win',
   deadlineMs: Date.now() + 120_000,
   folder: 'C:\\ProgramData\\mvm\\web-1',
   machineId: '7c6e0f8a-8a52-4c40-9a0e-9d0e2f29b123',
   machineMac: '00155D0A1B2C',
   name: 'web-1',
 });
 ```
 */
export async function waitForHyperVSshReady({
  alias,
  deadlineMs,
  folder,
  machineId,
  machineMac,
  name,
  startedAt = Date.now(),
}: {
  readonly alias: string;
  readonly deadlineMs?: number;
  readonly folder: string;
  readonly machineId: string;
  readonly machineMac: string;
  readonly name: string;
  readonly startedAt?: number;
},): Promise<void> {
  /**
   Logger scoped to this wait.
   */
  const rl = tagged({
    tag: waitForHyperVSshReady.name,
    l,
  },);
  /**
   When the wait loop began, for the readiness bound.
   */
  const waitStartedAt = Date.now();
  /**
   Marker when no guest address is known yet.
   */
  const noAddress = Symbol('guest address not known yet during readiness wait');
  /**
   Marker when no relay stands.
   */
  const noRelay = Symbol('relay not standing yet during readiness wait');
  /**
   State updated while waiting.
   */
  const waitState: {
    address: string | typeof noAddress;
    lastReason: string;
    relay: HyperVRelay | typeof noRelay;
  } = {
    address: noAddress,
    lastReason: 'no probe ran',
    relay: noRelay,
  };
  /**
   Disposes the relay standing when this wait ends.
   */
  await using relayGuard = {
    async [Symbol.asyncDispose](): Promise<void> {
      if (waitState.relay !== noRelay) {
        /**
         Relay to dispose.
         */
        const standing = waitState.relay;
        waitState.relay = noRelay;
        await standing[Symbol.asyncDispose]();
      }
    },
  };
  /**
   Local private key of the machine.
   */
  const keyPath = machinePrivateKeyPath(name,);
  /**
   Seconds the start has taken so far, one decimal place.

   @returns seconds text with one decimal place
   */
  function startSeconds(): string {
    return ((Date.now() - startedAt) / MILLISECONDS_PER_SECOND).toFixed(1,);
  }
  /**
   Waits briefly for the deadline task to remove the machine and proves it gone.
   */
  async function waitUntilGone(): Promise<void> {
    /**
     When the brief wait began.
     */
    const begun = Date.now();
    while ((Date.now() - begun) < WAIT_UNTIL_GONE_MILLISECONDS) {
      try {
        /**
         What the host address lookup answered.
         */
        // oxlint-disable-next-line no-await-in-loop -- serial loop waits for each step before the next
        const found = await findGuestAddress({
          alias,
          folder,
          machineId,
          machineMac,
        },);
        if (found.state === 'gone')
          return;
      }
      catch (error: unknown) {
        rl.debug(`looking for machine ${name} gone failed: ${caughtValueText(error,)}`,);
      }
      // oxlint-disable-next-line no-await-in-loop -- bounded wait for the host task
      await wait(WAIT_UNTIL_GONE_POLL_MILLISECONDS,);
    }
  }
  while ((Date.now() - waitStartedAt) < HYPER_V_SSH_READY_MILLISECONDS) {
    if ((deadlineMs !== undefined) && (Date.now() >= deadlineMs)) {
      // oxlint-disable-next-line no-await-in-loop -- serial loop waits for each step before the next
      await waitUntilGone();
      throw new Error(`the time given ran out before machine ${name} on host ${alias} answered SSH: the start had taken ${startSeconds()} s so far, and nothing is left`,);
    }
    /**
     What the host address lookup answered.
     */
    let lookup: GuestAddressLookup = { state: 'waiting', };
    try {
      // oxlint-disable-next-line no-await-in-loop -- serial readiness polling
      lookup = await findGuestAddress({
        alias,
        folder,
        machineId,
        machineMac,
      },);
    }
    catch (error: unknown) {
      waitState.lastReason = caughtValueText(error,);
    }
    if (lookup.state === 'gone') {
      throw new Error(`machine ${name} on host ${alias} is gone before it answered SSH: the start had taken ${startSeconds()} s so far, and nothing is left`,);
    }
    if (lookup.state === 'address') {
      if ((waitState.address !== noAddress) && (lookup.address !== waitState.address)
        && (waitState.relay !== noRelay)) {
        /**
         Relay to the previous address.
         */
        const previous = waitState.relay;
        waitState.relay = noRelay;
        // oxlint-disable-next-line no-await-in-loop -- previous relay ended before the next address relay starts
        await previous[Symbol.asyncDispose]();
      }
      waitState.address = lookup.address;
    }
    else if (lookup.state === 'waiting')
      waitState.lastReason = 'waiting for the guest address on the host';
    if (waitState.address !== noAddress) {
      try {
        /**
         Relay to the current address, started on first use.
         */
        const activeRelay: HyperVRelay = (waitState.relay === noRelay)
          // oxlint-disable-next-line no-await-in-loop -- one relay per wait
          ? await startRelay({
            alias,
            guestAddress: waitState.address,
          },)
          : waitState.relay;
        waitState.relay = activeRelay;
        /**
         What one readiness probe answered.
         */
        // oxlint-disable-next-line no-await-in-loop -- serial readiness polling
        const probe = await runGuestSsh({
          alias,
          guestTarget: `${HYPER_V_GUEST_USER}@${waitState.address}`,
          keyPath,
          relay: activeRelay,
          remoteCommand: 'true',
        },);
        if (probe.exitCode === 0) {
          if ((deadlineMs !== undefined) && (Date.now() >= deadlineMs)) {
            // oxlint-disable-next-line no-await-in-loop -- deadline wait for host task before ending
            await waitUntilGone();
            throw new Error(`the time given ran out before machine ${name} on host ${alias} answered SSH: the start had taken ${startSeconds()} s so far, and nothing is left`,);
          }
          rl.debug(`machine ${name} answered SSH after ${String(Date.now() - waitStartedAt,)} ms`,);
          return;
        }
        waitState.lastReason = probe.stderr
          .toString('utf8',)
          .trim()
          || `ssh exited with status ${String(probe.exitCode,)}`;
      }
      catch (error: unknown) {
        waitState.lastReason = caughtValueText(error,);
      }
    }
    // oxlint-disable-next-line no-await-in-loop -- serial readiness polling
    await wait(SSH_READY_POLL_MILLISECONDS,);
  }
  throw new Error(`machine ${name} on host ${alias} did not answer SSH within ${String(HYPER_V_SSH_READY_MILLISECONDS,)} ms: ${waitState.lastReason}`,);
}
