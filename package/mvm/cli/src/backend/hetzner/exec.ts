/**
 Hetzner exec, interactive shell, file transfer, and ephemeral run.
 
 Each operation resolves the target server label-scoped (so it can never act
 on an unrelated `mvm-<name>` server) to obtain its public IPv4, then connects
 over SSH/SCP. {@link hetznerRun} reuses the shared {@link ephemeralRun} helper with
 the Hetzner operations rather than the libvirt-bound exported `run`.
 
 @module
 */

import { ephemeralRun, } from '../ephemeral-run.ts';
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
import { getMvmServerByName, } from './api-resources.ts';
import { validateHetznerName, } from './config.ts';
import { hetznerDestroy, } from './destroy-and-list.ts';
import {
  hetznerClone,
  hetznerCreate,
} from './lifecycle.ts';
import {
  scpPull,
  scpPush,
  sshExec,
  sshShell,
} from './ssh.ts';

//region Server resolution

/**
 Resolves a VM name to its public IPv4, label-scoped and exact.
 
 @param name - VM name without the mvm- prefix
 
 @returns public IPv4 address of the matching server
 
 @throws Error when the name is invalid, no single server matches, or it has no IPv4
 
 @example
 ```ts
 const ip = await resolveIp('dev-01');
 ```
 */
async function resolveIp(name: string,): Promise<string> {
  validateHetznerName(name,);
  /**
   Matching server, resolved through the label-scoped exact lookup.
   */
  const server = await getMvmServerByName({ name, },);
  /**
   Public IPv4 of the server, when one is attached.
   */
  const ip = server.public_net
    .ipv4
    ?.ip;
  if ((ip === undefined) || (ip === '')) {
    throw new Error(`VM ${name} has no public IPv4`,);
  }
  return ip;
}

//endregion Server resolution

//region Operations

/**
 Runs a command inside a Hetzner VM over SSH.
 
 @param name - VM name without the mvm- prefix

 @param standardInput - `end` to give the command an input already at its end,
 or `forward` to hand it this process's own standard input

 @param words - words the caller gave, which become the line the remote shell reads
 
 @returns captured stdout, stderr, and exit code
 
 @example
 ```ts
 const result = await hetznerExec({ name: 'dev-01', words: ['uname -a'] });
 ```
 */
export async function hetznerExec(
  {
    name,
    standardInput,
    startWhereRunWorked,
    words,
  }: {
    readonly name: string;
    readonly standardInput?: 'end' | 'forward';
    readonly startWhereRunWorked?: boolean;
    readonly words: readonly string[];
  },
): Promise<ExecResult> {
  return sshExec({
    ip: await resolveIp(name,),
    ...(standardInput === undefined ? {} : { standardInput, }),
    ...(startWhereRunWorked === undefined ? {} : { startWhereRunWorked, }),
    words,
  },);
}

/**
 Opens an interactive SSH session to a Hetzner VM.
 
 @param name - VM name without the mvm- prefix
 
 @example
 ```ts
 await hetznerShell({ name: 'dev-01' });
 ```
 */
export async function hetznerShell({ name, }: { readonly name: string; },): Promise<void> {
  await sshShell({ ip: await resolveIp(name,), },);
}

/**
 Pushes a host file into a Hetzner VM over SCP.
 
 @param guestPath - absolute destination path on the server
 
 @param hostPath - local source path
 
 @param name - VM name without the mvm- prefix
 
 @returns remote path the file was written to
 
 @example
 ```ts
 await hetznerPush({ name: 'dev-01', hostPath: '/tmp/a', guestPath: '/root/a' });
 ```
 */
export async function hetznerPush(
  {
    guestPath,
    hostPath,
    name,
  }: {
    readonly name: string;
    readonly hostPath: string;
    readonly guestPath: string;
  },
): Promise<string> {
  return scpPush({
    guestPath,
    hostPath,
    ip: await resolveIp(name,),
  },);
}

/**
 Pulls a file from a Hetzner VM over SCP.
 
 @param guestPath - absolute source path on the server
 
 @param name - VM name without the mvm- prefix
 
 @returns file contents
 
 @example
 ```ts
 const bytes = await hetznerPull({ name: 'dev-01', guestPath: '/root/out.txt' });
 ```
 */
export async function hetznerPull(
  {
    guestPath,
    name,
  }: {
    readonly name: string;
    readonly guestPath: string;
  },
): Promise<Buffer> {
  return scpPull({
    guestPath,
    ip: await resolveIp(name,),
  },);
}

/**
 Creates an ephemeral Hetzner VM, runs a command, then destroys it.
 
 @param from - source VM to clone from (fresh VM when omitted)
 
 @param memoryGiB - least memory the fresh machine may have, in gibibytes; a
 clone keeps the source's size, so a floor beside `from` is refused
 
 @param vcpus - fewest virtual CPUs the fresh machine may have; a clone keeps
 the source's size, so a floor beside `from` is refused
 
 @param network - whether the guest gets a network device; a Hetzner server is an
 instance the provider starts with a network interface, so `none` is refused here

 @param words - words the caller gave, which become the line the remote shell reads
 
 @returns captured stdout, stderr, and exit code
 
 @throws Error when a floor is asked beside a source machine to clone, or when a
 guest with no network device is asked for, which a Hetzner server cannot be
 
 @example
 ```ts
 const result = await hetznerRun({ words: ['uname -a'] });
 const sized = await hetznerRun({ words: ['nproc'], memoryGiB: 4, vcpus: 2 });
 ```
 */
export function hetznerRun(
  {
    from,
    image,
    measure,
    memoryGiB,
    network,
    rental,
    vcpus,
    words,
  }: {
    readonly from?: string;
    readonly image?: string;
    readonly measure?: boolean;
    readonly memoryGiB?: number;
    readonly network?: NetworkMode;
    readonly rental?: RentalKind;
    readonly vcpus?: number;
    readonly words: readonly string[];
  },
): Promise<RunOutcome> {
  // Refused before an ephemeral machine is made, so a call that cannot be honoured
  // starts nothing that would bill for it.
  refuseNetworkNoneOnRentedMachine({
    backend: 'hetzner',
    ...(network === undefined ? {} : { network, }),
  },);
  if (rental !== undefined)
    refuseSpotOnOnDemandBackend({
      backend: 'hetzner',
      rental,
    },);
  return ephemeralRun({
    ...(from !== undefined ? { from, } : {}),
    ...((image === undefined) ? {} : { image, }),
    ...((measure === undefined) ? {} : { measure, }),
    ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
    ...(network === undefined ? {} : { network, }),
    ...((vcpus === undefined) ? {} : { vcpus, }),
    words,
    ops: {
      clone: hetznerClone,
      create: hetznerCreate,
      destroy: hetznerDestroy,
      exec: hetznerExec,
      kind: 'hetzner',
    },
  },);
}

//endregion Operations
