/**
 The `create` operation of the UTM backend: resolve the Mac, refuse a machine
 without network, check the base, choose the attempt folder and identity, write
 the note, run the maker script that makes the copy and start it, and schedule
 the launch agents when `--delete-after` was given. The timed end is scheduled
 inside the maker, once the copy stands and before the note is marked ready, so
 a failure cleans up like any failed maker step and a cut-off create's note
 stays `making` for the next create to end. A macOS machine's timed end is set
 by its helper inside the maker, before its note is marked ready.

 @module
 */

import { randomUUID, } from 'node:crypto';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { validateName, } from '../../config.ts';
import { DEFAULT_LINUX_DISK_GIB, } from '../size-request.ts';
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
import { standingBaseForCopy, } from './utm-base-before-copy.ts';
import { makeUtmMachine, } from './utm-copy.ts';
import {
  assertUtmDeleteAfterFitsCalendar,
  scheduleUtmDeleteAfter,
} from './utm-delete-after.ts';
import { endUtmMachine, } from './utm-end.ts';
import { utmAliasOf, } from './utm-host-lookup.ts';
import { createMacMachine, } from './utm-mac-machine.ts';
import { askUtmAndMacosMachineStates, } from './utm-mac-listing-states.ts';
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
 Schedules the whole-minute timed end of a machine whose note is still
 unfinished, naming why it failed when it does so the maker failure says so.

 @param alias - SSH alias of the Mac

 @param deleteAfter - duration as `30m`, `2h`, `1d2h3m4s`

 @param name - machine name

 @param uuid - machine UUID

 @returns the notice line naming the stop and delete times

 @throws Error naming the timed-end reason when the Mac did not answer or the
 calendar refused the time
 */
async function scheduleCreationTimedEnd({
  alias,
  deleteAfter,
  name,
  uuid,
}: {
  readonly alias: string;
  readonly deleteAfter: string;
  readonly name: string;
  readonly uuid: string;
},): Promise<string> {
  try {
    /**
     Whole-minute stop and delete instants scheduled on the Mac.
     */
    const ending = await scheduleUtmDeleteAfter({
      alias,
      deleteAfter,
      uuid,
    },);
    return ending.notice;
  }
  catch (error: unknown) {
    throw new Error(
      `scheduling the timed end of machine ${name} (UTM ${uuid}) on host ${alias} failed: ${caughtValueText(error,)}; the machine was made and its note stays unfinished, so the next create of ${name} ends it`,
      { cause: error, },
    );
  }
}

/**
 Creates and starts one machine on the Mac: a macOS machine copied from the kept
 macOS base when the image is `macos`, otherwise a Linux machine as a copy of
 the Ubuntu base.

 @param args - machine name, host alias, size and optional delete-after time

 @returns what the machine was made with, in the create line's words

 @throws Error when the name is refused, the network is `none`, the base fails,
 the maker script fails, or scheduling the timed end fails

 @example
 ```ts
 const made = await create({ name: 'mac-1', vcpus: 2, memoryGiB: 2 });
 ```
 */
export async function create(args: Parameters<Backend['create']>[0],): Promise<CreatedMachine> {
  validateName(args.name,);
  if (((args.image === 'macos') || (args.image === 'windows')) && (args.diskGiB !== undefined)) {
    throw new Error(`the utm backend cannot choose the disk size of a ${args.image} machine, whose disk is a copy of the kept base`,);
  }
  if ((args.diskGiB !== undefined) && (args.diskGiB < DEFAULT_LINUX_DISK_GIB)) {
    throw new Error(`this linux image needs a ${String(DEFAULT_LINUX_DISK_GIB,)} GiB disk and ${String(args.diskGiB,)} GiB was asked`,);
  }
  if ((args.image === 'macos') || (args.image === 'windows')) {
    return await createMacMachine({
      askStates: askUtmAndMacosMachineStates,
      ...(args.deleteAfter === undefined ? {} : { deleteAfter: args.deleteAfter, }),
      ...(args.host === undefined ? {} : { host: args.host, }),
      kind: args.image,
      ...(args.memoryGiB === undefined ? {} : { memoryGiB: args.memoryGiB, }),
      name: args.name,
      ...(args.network === undefined ? {} : { network: args.network, }),
      ...(args.vcpus === undefined ? {} : { vcpus: args.vcpus, }),
    },);
  }
  if ((args.image !== undefined) && (args.image !== 'ubuntu')) {
    throw new Error(`the utm backend makes the images macos (a macOS machine copied from the kept base), windows (a Windows for Arm machine copied from the kept base) and ubuntu (the default, a Linux machine); ${args.image} is not one`,);
  }
  if (args.deleteAfter !== undefined) {
    assertUtmDeleteAfterFitsCalendar({ deleteAfter: args.deleteAfter, },);
  }
  /**
   Alias of the Mac this create works on.
   */
  const alias = await utmAliasOf((args.host === undefined ? {} : { host: args.host, }),);
  if (args.network === 'none') {
    throw new Error('the utm backend does not make a Linux machine with --network none: the bundle runs on UTM\'s Apple backend (Backend Apple in config.plist) whose empty Network array removes every network device; utmctl exec and utmctl file push answered "Operation not supported by the backend." for that backend on 2026-12-26, and the bundle\'s Serial port is a PTY only UTM\'s window reads, so nothing here reached a guest without its network; no machine was made',);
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
   Base the copy comes from, looked at again under the hold before copying.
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
    askStates: askUtmAndMacosMachineStates,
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
      /**
       Logger scoped to this create.
       */
      const rl = tagged({
        tag: create.name,
        l,
      },);
      /**
       Base whose bundle stands once the hold is held, chosen again if it left.
       */
      const baseForCopy = await standingBaseForCopy({
        alias,
        base,
        onLine: function say(line,) {
          rl.info(line,);
        },
      },);
      await makeUtmMachine({
        alias,
        baseBundle: baseForCopy.bundle,
        bundle,
        cpus,
        ...((args.diskGiB === undefined) ? {} : { diskGiB: args.diskGiB, }),
        display: args.screen === 'on',
        folder,
        key,
        macAddress,
        memoryMiB,
        name: args.name,
        network: 'shared',
        uuid,
      },);
      if (args.deleteAfter !== undefined) {
        rl.info(await scheduleCreationTimedEnd({
          alias,
          deleteAfter: args.deleteAfter,
          name: args.name,
          uuid,
        },),);
      }
      return {
        created: {
          machineKind: 'virtual-machine',
          osFamily: 'linux',
          provider: 'utm',
          providerName: utmDisplayName(args.name,),
          sizeLine: `${String(cpus,)} processors, ${String(memoryGiB,)} GiB, ${
            (args.diskGiB === undefined) ? '' : `${String(args.diskGiB,)} GiB, `
          }a copy of the Ubuntu base on the Mac's external drive`,
        },
        machineId: uuid,
      };
    },
  },);
  return made.created;
}
