/**
 VM lifecycle polling operations.
 
 Provides guest agent readiness checks and graceful shutdown
 waiting logic for libvirt VMs.
 
 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { MS_PER_SECOND, } from '@monochromatic-dev/const-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  agentCommand,
  GuestAgentReplyError,
  GuestAgentUnreachableError,
} from './agent-command.ts';
import { GUEST_BAKE_READY_MARKER_PATH, } from './cloud-init-init-systems.ts';
import { VM_PREFIX, } from './config.ts';
import { FILE_COMMAND_TIMEOUT_SECONDS, } from './guest-file.ts';
import { virsh, } from './virsh.ts';

/**
 Logger root for mvm after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 Milliseconds between guest agent ping attempts.
 */
const AGENT_POLL_INTERVAL_MS = MS_PER_SECOND;

/**
 Milliseconds between polls for the marker file a template bake writes when
 every bake step has finished.
 */
const BAKE_READY_POLL_INTERVAL_MS = MS_PER_SECOND;

/**
 Default maximum milliseconds to wait for guest agent before giving up.
 Five minutes: on 2026-10-05 a fresh Alpine VM's agent first answered 45 seconds
 after start on a busy host, and a Windows VM's agent about 80 seconds after a
 reboot, so the earlier 15 seconds failed `mvm create` although the VM was fine.
 The wait ends as soon as the agent answers.
 */
const DEFAULT_AGENT_TIMEOUT_MS = 300_000;

/**
 Milliseconds between VM state polls when waiting for shutdown.
 */
const SHUTDOWN_POLL_INTERVAL_MS = MS_PER_SECOND;

/**
 Maximum milliseconds to wait for graceful shutdown.
 */
const SHUTDOWN_TIMEOUT_MS = 120_000;

/**
 Polls the QEMU guest agent until it responds, indicating the VM has fully booted
 and is ready to accept commands.
 
 @param name - VM name without the mvm- prefix
 
 @param timeoutMs - Maximum milliseconds to wait (defaults to five minutes)
 
 @throws Error when the guest agent does not respond within the timeout
 
 @example
 ```ts
 await waitForGuestAgent({ name: 'dev-01' });
 await waitForGuestAgent({ name: 'template', timeoutMs: 120_000 });
 ```
 */
export async function waitForGuestAgent({
  name,
  timeoutMs = DEFAULT_AGENT_TIMEOUT_MS,
}: {
  readonly name: string;
  readonly timeoutMs?: number;
},): Promise<void> {
  /**
   Logger scoped to this call so retry logs are namespaced.
   */
  const rl = tagged({
    tag: waitForGuestAgent.name,
    l,
  },);
  /**
   Prefixed libvirt domain name; what {@link virsh} expects on the wire.
   */
  const fullName = `${VM_PREFIX}${name}`;
  /**
   Pre-serialised `guest-ping` payload; reused on every poll.
   */
  const pingPayload = JSON.stringify({ execute: 'guest-ping', },);
  /**
   Wall-clock reference for the timeout check; epoch ms at entry.
   */
  const startTime = Date.now();

  rl.info(`waiting for guest agent on ${name}...`,);

  /**
   Retry state; a failed attempt below the deadline explicitly requests the next poll.
   */
  const polling = { retryPending: true, };
  while (polling.retryPending) {
    polling.retryPending = false;
    try {
      // oxlint-disable-next-line no-await-in-loop -- deliberate serial polling attempt
      await virsh({ args: [
        'qemu-agent-command',
        fullName,
        pingPayload,
      ], },);
      rl.info(`guest agent on ${name} is ready`,);
      return;
    }
    catch (error) {
      if (!(Error.isError(error,)))
        throw error;

      /**
       Milliseconds since polling began; compared against `timeoutMs` to give up.
       */
      const elapsed = Date.now()
        - startTime;
      if (elapsed >= timeoutMs) {
        throw new Error(
          `guest agent on ${name} did not respond within ${
            String(timeoutMs / MS_PER_SECOND,)
          }s`,
          { cause: error, },
        );
      }
      rl.debug(
        `guest agent not ready yet (${
          String(Math.round(elapsed / MS_PER_SECOND,),)
        }s elapsed), retrying...`,
      );
      // oxlint-disable-next-line no-await-in-loop -- deliberate serial polling delay
      await wait(AGENT_POLL_INTERVAL_MS,);
      polling.retryPending = true;
    }
  }
}

/**
 Waits until the guest agent can open the marker file a Linux template bake
 writes at the end of its cloud-init runcmd, so a bake whose image already runs
 the agent at boot does not shut down before the recipe and cleanup finished.

 @param name - VM name without the mvm- prefix

 @param timeoutMs - Maximum milliseconds to wait; defaults to five minutes

 @throws Error when the guest never answers or the marker does not appear within the timeout

 @example
 ```ts
 await waitForGuestBakeReady({ name: 'template', timeoutMs: 120_000 });
 ```
 */
export async function waitForGuestBakeReady({
  name,
  timeoutMs = DEFAULT_AGENT_TIMEOUT_MS,
}: {
  readonly name: string;
  readonly timeoutMs?: number;
},): Promise<void> {
  /**
   Logger scoped to this wait so retry logs are namespaced.
   */
  const rl = tagged({
    tag: waitForGuestBakeReady.name,
    l,
  },);
  /**
   Prefixed libvirt domain name the agent runs in.
   */
  const domain = `${VM_PREFIX}${name}`;
  /**
   Wall-clock reference for the timeout check; epoch ms at entry.
   */
  const startTime = Date.now();

  rl.info(`waiting for the template bake in ${name} to finish...`,);

  /**
   Retry state; each failed attempt below the deadline requests another poll.
   */
  const polling = { retryPending: true, };
  while (polling.retryPending) {
    polling.retryPending = false;
    try {
      /**
       Agent handle of the marker file, once it exists.
       */
      // oxlint-disable-next-line no-await-in-loop -- deliberate serial polling attempt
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
        // oxlint-disable-next-line no-await-in-loop -- closing the handle of the poll that just opened it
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
      rl.info(`template bake in ${name} finished`,);
      return;
    }
    catch (error) {
      if ((error instanceof GuestAgentReplyError) || (error instanceof GuestAgentUnreachableError)) {
        /**
         Milliseconds since polling began; compared against `timeoutMs` to give up.
         */
        const elapsed = Date.now()
          - startTime;
        if (elapsed >= timeoutMs) {
          throw new Error(
            `the template bake in ${name} did not finish within ${
              String(timeoutMs / MS_PER_SECOND,)
            }s`,
            { cause: error, },
          );
        }
        rl.debug(
          `template bake in ${name} not finished yet (${
            String(Math.round(elapsed / MS_PER_SECOND,),)
          }s elapsed), retrying...`,
        );
        // oxlint-disable-next-line no-await-in-loop -- deliberate serial polling delay
        await wait(BAKE_READY_POLL_INTERVAL_MS,);
        polling.retryPending = true;
        continue;
      }
      throw error;
    }
  }
}

/**
 Sends a graceful shutdown request to a VM via the guest agent.
 
 @param name - VM name without the mvm- prefix
 
 @example
 ```ts
 await shutdownVm({ name: 'dev-01' });
 ```
 */
export async function shutdownVm({ name, }: { readonly name: string; },): Promise<void> {
  /**
   Logger scoped to this shutdown call so the diagnostic catch is namespaced.
   */
  const rl = tagged({
    tag: shutdownVm.name,
    l,
  },);
  /**
   Prefixed libvirt domain name; what {@link virsh} expects on the wire.
   */
  const fullName = `${VM_PREFIX}${name}`;
  /**
   Serialised `guest-shutdown` request; the response is ignored because the agent dies mid-shutdown.
   */
  const payload = JSON.stringify({ execute: 'guest-shutdown', },);
  try {
    await virsh({ args: [
      'qemu-agent-command',
      fullName,
      payload,
    ], },);
  }
  catch (error) {
    if (!(Error.isError(error,)))
      throw error;

    // Guest agent often disconnects before sending a response during shutdown.
    // This is expected behavior: the VM is shutting down.
    rl.debug('guest agent disconnected during shutdown (expected)',);
  }
}

/**
 Polls VM state until it reaches "shut off", indicating graceful shutdown completed.
 
 @param name - VM name without the mvm- prefix

 @param timeoutMs - longest wait, in milliseconds; omitted, the two minutes a guest
 asked to shut down is given

 @throws Error when the VM does not shut down within the timeout
 
 @example
 ```ts
 await waitForShutdown({ name: 'dev-01' });
 await waitForShutdown({ name: 'template-bake-reactos-pid4321-1f2e3d4c', timeoutMs: 900_000 });
 ```
 */
export async function waitForShutdown({
  name,
  timeoutMs = SHUTDOWN_TIMEOUT_MS,
}: {
  readonly name: string;
  readonly timeoutMs?: number;
},): Promise<void> {
  /**
   Logger scoped to this call so polling logs are namespaced.
   */
  const rl = tagged({
    tag: waitForShutdown.name,
    l,
  },);
  /**
   Prefixed libvirt domain name; what `virsh domstate` expects on the wire.
   */
  const fullName = `${VM_PREFIX}${name}`;
  /**
   Wall-clock reference for the timeout check; epoch ms at entry.
   */
  const startTime = Date.now();

  rl.info(`waiting for VM ${name} to shut down...`,);

  /**
   Latest libvirt domain state; polling continues until it reaches `shut off`.
   */
  const polling = {
    state: await virsh({ args: [
      'domstate',
      fullName,
    ], },),
  };
  while (polling.state !== 'shut off') {
    /**
     Milliseconds since polling began; compared against the shutdown timeout to give up.
     */
    const elapsed = Date.now()
      - startTime;
    if (elapsed >= timeoutMs) {
      throw new Error(
        `VM ${name} did not shut down within ${
          String(timeoutMs / MS_PER_SECOND,)
        }s`,
      );
    }

    rl.debug(
      `VM state: ${polling.state} (${String(Math.round(elapsed / MS_PER_SECOND,),)}s elapsed)`,
    );
    // oxlint-disable-next-line no-await-in-loop -- deliberate serial polling delay
    await wait(SHUTDOWN_POLL_INTERVAL_MS,);
    // oxlint-disable-next-line no-await-in-loop -- deliberate serial state polling
    polling.state = await virsh({ args: [
      'domstate',
      fullName,
    ], },);
  }
  rl.info(`VM ${name} has shut down`,);
}
