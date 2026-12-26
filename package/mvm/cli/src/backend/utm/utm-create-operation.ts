/**
 The `create` operation of the UTM backend: resolve the Mac, refuse a machine
 without network, check the base, choose the attempt folder and identity, write
 the note, run the maker script that makes the copy and start it, and schedule
 the launch agents when `--delete-after` was given.

 @module
 */

import { randomUUID, } from 'node:crypto';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { repositoryRootFrom, } from '../../repository-root.ts';
import type {
  Backend,
  CreatedMachine,
} from '../types.ts';
import {
  beginHostMachine,
  type HostNoteMaking,
} from '../hosts/index.ts';
import { utmBaseFolder, } from './config.ts';
import {
  bundleName,
  macAddressFor,
  newUtmUuid,
  utmDisplayName,
} from './utm-bundle.ts';
import { ensureUtmBase, } from './utm-base.ts';
import { makeUtmMachine, } from './utm-copy.ts';
import {
  assertUtmDeleteAfterFitsCalendar,
  scheduleUtmDeleteAfter,
} from './utm-delete-after.ts';
import { endUtmMachine, } from './utm-end.ts';
import { utmAliasOf, } from './utm-host-lookup.ts';
import { createMacosMachine, } from './utm-macos-machine.ts';
import {
  ensureKeypair,
  machineKeyDir,
} from './utm-ssh-keys.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Mebibytes in one gibibyte, turning the caller's memory size into the MiB
 UTM's plist holds.
 */
const MEBIBYTES_PER_GIBIBYTE = 1_024;

/**
 Creates and starts one machine on the Mac: a macOS machine copied from the kept
 macOS base when the image is `macos`, otherwise a Linux machine as a copy of
 the Ubuntu base.

 @param args - machine name, host alias, size and optional delete-after time

 @returns what the machine was made with, in the create line's words

 @throws Error when the network is `none`, the base fails or the maker script fails

 @example
 ```ts
 const made = await create({ name: 'mac-1', vcpus: 2, memoryGiB: 2 });
 ```
 */
export async function create(args: Parameters<Backend['create']>[0],): Promise<CreatedMachine> {
  if (args.image === 'macos') {
    return await createMacosMachine({
      ...(args.deleteAfter === undefined ? {} : { deleteAfter: args.deleteAfter, }),
      ...(args.host === undefined ? {} : { host: args.host, }),
      ...(args.memoryGiB === undefined ? {} : { memoryGiB: args.memoryGiB, }),
      name: args.name,
      ...(args.network === undefined ? {} : { network: args.network, }),
      ...(args.vcpus === undefined ? {} : { vcpus: args.vcpus, }),
    },);
  }
  if ((args.image !== undefined) && (args.image !== 'ubuntu')) {
    throw new Error(`the utm backend makes the images macos (a macOS machine copied from the kept base) and ubuntu (the default, a Linux machine); ${args.image} is not one`,);
  }
  if (args.deleteAfter !== undefined) {
    assertUtmDeleteAfterFitsCalendar({ deleteAfter: args.deleteAfter, },);
  }
  /**
   Alias of the Mac this create works on.
   */
  const alias = await utmAliasOf((args.host === undefined ? {} : { host: args.host, }),);
  if (args.network === 'none') {
    // The trial never ran a machine with its network removed; refuse clearly.
    throw new Error('the utm backend cannot make a machine with --network none: removing the only network device removes UTM\'s own command channel and SSH, and no serial agent exists yet',);
  }
  /**
   Identifier known before anything starts.
   */
  const uuid = newUtmUuid();
  /**
   Hardware address of this machine.
   */
  const macAddress = macAddressFor(uuid,);
  /**
   Base the copy comes from.
   */
  const base = await ensureUtmBase({ alias, },);
  /**
   Root folder mvm keeps its files in on the Mac.
   */
  const root = utmBaseFolder();
  /**
   Folder chosen for this attempt, part of the note before anything runs.
   */
  const folder = `${root}/${args.name}-${randomUUID()}`;
  /**
   Bundle path inside the attempt folder.
   */
  const bundle = `${folder}/${bundleName(args.name,)}`;
  /**
   Keypair this machine has of its own, kept on this computer.
   */
  const key = await ensureKeypair({ dir: machineKeyDir({ uuid, },), },);
  /**
   CPUs and memory this machine gets.
   */
  const cpus = args.vcpus ?? 2;
  /**
   Memory in gibibytes.
   */
  const memoryGiB = args.memoryGiB ?? 2;
  /**
   Memory in MiB for UTM's plist.
   */
  const memoryMiB = memoryGiB * MEBIBYTES_PER_GIBIBYTE;
  /**
   Checkout mark, so `destroy --all` ends only this checkout's machines.
   */
  const checkout = await repositoryRootFrom(process.cwd(),);
  /**
   A note written before anything starts: `machineId` is already the UUID.
   */
  const made = await beginHostMachine({
    backend: 'utm',
    endMachine: endUtmMachine,
    folder,
    ...(args.host === undefined ? {} : { host: args.host, }),
    machineId: uuid,
    memoryGiB,
    name: args.name,
    maker: async function maker(_place: {
      readonly note: HostNoteMaking;
    },) {
      await makeUtmMachine({
        alias,
        baseBundle: base.bundle,
        bundle,
        cpus,
        folder,
        key,
        macAddress,
        memoryMiB,
        name: args.name,
        network: 'shared',
        uuid,
      },);
      return {
        created: {
          machineKind: 'virtual-machine',
          osFamily: 'linux',
          provider: 'utm',
          providerName: utmDisplayName(args.name,),
          sizeLine: `${String(cpus,)} processors, ${String(memoryGiB,)} GiB, a copy of the Ubuntu base on the Mac's external drive`,
        },
        machineId: uuid,
      };
    },
  },);
  if (args.deleteAfter !== undefined) {
    /**
     Whole-minute stop and delete instants scheduled on the Mac.
     */
    const ending = await scheduleUtmDeleteAfter({
      alias,
      deleteAfter: args.deleteAfter,
      uuid,
    },);
    /**
     Logger scoped to this create.
     */
    const rl = tagged({
      tag: create.name,
      l,
    },);
    rl.info(ending.notice,);
  }
  return made.created;
}
