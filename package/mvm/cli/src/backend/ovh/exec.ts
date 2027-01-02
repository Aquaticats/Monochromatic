/**
 Exec, interactive shell, file transfer, and ephemeral run for the ovh backend.

 Each operation resolves the target instance once, prefix-scoped and exact, so
 it can never act on a foreign instance that merely shares the `mvm-` shape, and
 connects as the account the instance's image names. {@link ovhRun} reuses the
 shared {@link ephemeralRun} helper with this backend's own operations.

 @module
 */

import { ephemeralRun, } from '../ephemeral-run.ts';
import type { VirtualMachineNeed, } from '../machine-kind.ts';
import type { ExecResult, } from '../../exec.ts';
import {
  type NetworkMode,
  refuseNetworkNoneOnRentedMachine,
} from '../../network-mode.ts';
import type { RunOutcome, } from '../types.ts';
import {
  refuseSpotOnOnDemandBackend,
  type RentalKind,
} from '../rental-kind.ts';
import { validateOvhName, } from './config.ts';
import {
  assertNotDeleting,
  findMvmInstance,
  instanceLoginUser,
  publicIpv4,
} from './instances.ts';
import { ovhDestroy, } from './destroy-and-list.ts';
import {
  ovhClone,
  ovhCreate,
} from './lifecycle.ts';
import {
  scpPull,
  scpPush,
  sshExec,
  sshShell,
} from './ssh.ts';

//region Target resolution

/**
 Resolves a VM name to where it answers and as whom.
 
 @param name - VM name without the mvm- prefix
 
 @returns public IPv4 and the login account its image names
 
 @throws Error when the name is invalid, no single owned instance matches, the
 project is still deleting that instance, or it has no public address
 
 @example
 ```ts
 const { ip, user } = await resolveTarget({ name: 'dev-01' });
 ```
 */
async function resolveTarget({
  name,
}: {
  readonly name: string;
},): Promise<{
  readonly ip: string;
  readonly user: string;
}> {
  validateOvhName(name,);
  /**
   The one instance mvm owns under that name.
   */
  const instance = await findMvmInstance({ name, },);
  assertNotDeleting({
    instance,
    name,
  },);
  return {
    ip: publicIpv4({ instance, },),
    user: await instanceLoginUser({ instance, },),
  };
}

//endregion Target resolution

//region Operations

/**
 Runs a command inside a VM over SSH.
 
 @param name - VM name without the mvm- prefix

 @param standardInput - `end` to give the command an input already at its end,
 or `forward` to hand it this process's own standard input

 @param words - words the caller gave, which become the line the remote shell reads
 
 @returns captured stdout, stderr, and exit code
 
 @example
 ```ts
 const result = await ovhExec({ name: 'dev-01', words: ['uname -a'] });
 ```
 */
export async function ovhExec({
  name,
  standardInput,
  startWhereRunWorked,
  words,
}: {
  readonly name: string;
  readonly standardInput?: 'end' | 'forward';
  readonly startWhereRunWorked?: boolean;
  readonly words: readonly string[];
},): Promise<ExecResult> {
  return sshExec({
    ...(standardInput === undefined ? {} : { standardInput, }),
    ...(startWhereRunWorked === undefined ? {} : { startWhereRunWorked, }),
    words,
    ...await resolveTarget({ name, },),
  },);
}

/**
 Opens an interactive SSH session to a VM.
 
 @param name - VM name without the mvm- prefix
 
 @example
 ```ts
 await ovhShell({ name: 'dev-01' });
 ```
 */
export async function ovhShell({
  name,
}: {
  readonly name: string;
},): Promise<void> {
  await sshShell({ ...await resolveTarget({ name, },), },);
}

/**
 Pushes a host file into a VM over SCP.
 
 @param guestPath - destination path on the instance
 
 @param hostPath - local source path
 
 @param name - VM name without the mvm- prefix
 
 @returns the path the file was written to
 
 @example
 ```ts
 await ovhPush({ name: 'dev-01', hostPath: '/tmp/a', guestPath: '/tmp/a' });
 ```
 */
export async function ovhPush({
  guestPath,
  hostPath,
  name,
}: {
  readonly name: string;
  readonly hostPath: string;
  readonly guestPath: string;
},): Promise<string> {
  return scpPush({
    guestPath,
    hostPath,
    ...await resolveTarget({ name, },),
  },);
}

/**
 Pulls a file out of a VM over SCP.
 
 @param guestPath - source path on the instance
 
 @param name - VM name without the mvm- prefix
 
 @returns file contents
 
 @example
 ```ts
 const bytes = await ovhPull({ name: 'dev-01', guestPath: '/tmp/out.txt' });
 ```
 */
export async function ovhPull({
  guestPath,
  name,
}: {
  readonly name: string;
  readonly guestPath: string;
},): Promise<Buffer> {
  return scpPull({
    guestPath,
    ...await resolveTarget({ name, },),
  },);
}

/**
 Creates an ephemeral VM, runs a command in it, then destroys it, so a billed
 instance never outlives the call.
 
 @param from - source VM to clone from (fresh VM when omitted)
 
 @param memoryGiB - least memory the fresh machine may have, in gibibytes; a
 clone keeps the source's size, so a floor beside `from` is refused
 
 @param vcpus - fewest virtual CPUs the fresh machine may have; a clone keeps
 the source's size, so a floor beside `from` is refused
 
 @param needs - needs the job declared, which the fresh machine is made to meet
 
 @param network - whether the guest gets a network device; an OVHcloud instance is
 a machine the provider starts with a network interface, so `none` is refused here

 @param words - words the caller gave, which become the line the remote shell reads
 
 @returns captured stdout, stderr, and exit code
 
 @throws Error when a floor is asked beside a source machine to clone, or when a
 guest with no network device is asked for, which a rented instance cannot be
 
 @example
 ```ts
 const result = await ovhRun({ words: ['uname -a'] });
 const sized = await ovhRun({ words: ['nproc'], memoryGiB: 4, vcpus: 2 });
 ```
 */
export function ovhRun({
  from,
  image,
  measure,
  memoryGiB,
  needs,
  network,
  rental,
  vcpus,
  words,
}: {
  readonly from?: string;
  readonly image?: string;
  readonly measure?: boolean;
  readonly memoryGiB?: number;
  readonly needs?: readonly VirtualMachineNeed[];
  readonly network?: NetworkMode;
  readonly rental?: RentalKind;
  readonly vcpus?: number;
  readonly words: readonly string[];
},): Promise<RunOutcome> {
  // Refused before an ephemeral machine is made, so a call that cannot be honoured
  // starts nothing that would bill for it.
  refuseNetworkNoneOnRentedMachine({
    backend: 'ovh',
    ...(network === undefined ? {} : { network, }),
  },);
  if (rental !== undefined)
    refuseSpotOnOnDemandBackend({
      backend: 'ovh',
      rental,
    },);
  return ephemeralRun({
    ...(from !== undefined ? { from, } : {}),
    ...((image === undefined) ? {} : { image, }),
    ...((measure === undefined) ? {} : { measure, }),
    ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
    ...((needs === undefined) ? {} : { needs, }),
    ...(network === undefined ? {} : { network, }),
    ...((vcpus === undefined) ? {} : { vcpus, }),
    words,
    ops: {
      clone: ovhClone,
      create: ovhCreate,
      destroy: ovhDestroy,
      exec: ovhExec,
      kind: 'ovh',
    },
  },);
}

//endregion Operations
