/**
 What a Windows bake does with a guest that hangs in its shutdown. A Windows
 disk may be booted again, which replays its journal once inside the bake, so
 the bake switches a hanging machine off and goes on. The template is taken only
 from a disk whose guest then powered itself off.

 A machine that crashed or is paused is not switched off and booted again: its
 guest did not stop with its work written out, so the bake gives it up.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VIRTIO_VERIFY_AGENT_TIMEOUT_MS, } from './config.ts';
import { waitForGuestAgent, } from './virsh-wait.ts';
import {
  destroyVmAnswer,
  DOMAIN_STOPPED_STATES,
  domainState,
  startVm,
} from './virsh.ts';
import {
  DEFAULT_SHUTDOWN_WAIT_LIMITS,
  GuestDidNotShutDownError,
  shutDownVm,
  type ShutdownWaitLimits,
} from './wait-for-a-guest-to-shut-down.ts';

/**
 Logger root of this module.
 */
const l = tagged({ tag: 'mvm', },);

/**
 States of a hanging guest whose machine may be switched off and booted again.
 */
const SWITCH_OFF_STATES: ReadonlySet<string> = new Set([
  'in shutdown',
  'running',
],);

/**
 Asks a Windows bake's guest to shut down, and switches its machine off when the
 guest hangs. For a disk the bake boots again afterwards.

 @param limits - limits of the wait

 @param name - bake machine's name without the mvm- prefix

 @returns whether the machine had to be switched off

 @throws {@link GuestDidNotShutDownError} when the machine crashed or is in another state it may not be switched off in

 @example
 ```ts
 await shutDownOrSwitchOff({ name: 'template-bake-windows' });
 ```
 */
export async function shutDownOrSwitchOff({
  limits = DEFAULT_SHUTDOWN_WAIT_LIMITS,
  name,
}: {
  readonly limits?: ShutdownWaitLimits;
  readonly name: string;
},): Promise<boolean> {
  /**
   Logger of this shutdown.
   */
  const rl = tagged({
    tag: shutDownOrSwitchOff.name,
    l,
  },);
  try {
    await shutDownVm({
      limits,
      name,
    },);
    return false;
  }
  catch (error) {
    if (!((error instanceof GuestDidNotShutDownError) && SWITCH_OFF_STATES.has(error.state,)))
      throw error;

    rl.info(`${error.message}. Switching the machine off to boot its disk again.`,);
    /**
     What the force-stop answered.
     */
    const answer = await destroyVmAnswer({ name, },);
    // The guest may have powered off between the last look and the force-stop.
    if ((answer.failure !== undefined) && (!DOMAIN_STOPPED_STATES.has(await domainState({ name, },),)))
      throw answer.failure;
    return true;
  }
}

/**
 Shuts down a Windows bake's guest before its disk is taken as a template. A
 guest that hangs is switched off, booted once more and asked again, so the
 template still comes from a clean power-off.

 @param limits - limits of each wait

 @param name - bake machine's name without the mvm- prefix

 @throws {@link GuestDidNotShutDownError} when the guest hangs a second time, crashed or is paused

 @throws Error when the guest agent does not answer after the second boot

 @example
 ```ts
 await shutDownWithOneMoreBoot({ name: 'template-bake-windows' });
 ```
 */
export async function shutDownWithOneMoreBoot({
  limits = DEFAULT_SHUTDOWN_WAIT_LIMITS,
  name,
}: {
  readonly limits?: ShutdownWaitLimits;
  readonly name: string;
},): Promise<void> {
  if (!(await shutDownOrSwitchOff({
    limits,
    name,
  },)))
    return;

  await startVm({ name, },);
  await waitForGuestAgent({
    name,
    timeoutMs: VIRTIO_VERIFY_AGENT_TIMEOUT_MS,
  },);
  await shutDownVm({
    limits,
    name,
  },);
}
