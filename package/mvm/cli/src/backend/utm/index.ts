/**
 The UTM host backend: Linux machines on a Mac, made as copies of one base on
 the external drive, put into UTM's list with `open -g -a`, run and ended
 through `utmctl`, reached by SSH through the Mac.

 @module
 */

import { randomUUID, } from 'node:crypto';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { repositoryRootFrom, } from '../../repository-root.ts';
import type {
  Backend,
  CreatedMachine,
  DestroyTarget,
  Leftover,
  SizesAnswer,
  SizesRequest,
} from '../types.ts';
import type { VmInfo, } from '../../list.ts';
import type { ExecResult, } from '../../exec.ts';
import {
  beginHostMachine,
  hostsForBackend,
  listHostFolder,
  listMachinesOnHost,
  readHostNotes,
  removeHostNote,
  runOnHost,
  type HostNote,
  type HostNoteMaking,
} from '../hosts/index.ts';
import {
  utmBaseFolder,
} from './config.ts';
import {
  bundleName,
  macAddressFor,
  newUtmUuid,
  utmConfigPlist,
  utmDisplayName,
} from './utm-bundle.ts';
import { ensureUtmBase, } from './utm-base.ts';
import { endUtmMachine, } from './utm-end.ts';
import { createMacosMachine, isMacosNote, } from './utm-macos-machine.ts';
import {
  askUtmAndMacosMachineStates,
  clearGoneMacosNotes,
  endMacosMachine,
} from './utm-macos-end.ts';
import {
  execMacosNote,
  pullMacosNote,
  pushMacosNote,
} from './utm-macos-use.ts';
import { findNotedMachine, } from './utm-target.ts';
import {
  utmIpAddress,
  utmList,
} from './utm-list.ts';
import {
  posixQuote,
  runUtmctl,
} from './utmctl.ts';

import {
  ensureKeypair,
  machineKeyDir,
  utmPullFile,
  utmPushFile,
  utmGuestExec,
  UTM_GUEST_USER,
  waitForGuestSsh,
} from './utm-ssh.ts';
import { scheduleUtmDeleteAfter, } from './utm-delete-after.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Helpers

/**
 Name of the file a note names the machine's key in, inside its key folder,
 and the account the guest's cloud-init creates.
 */
const GUEST_KEY_FILE = 'id_ed25519';

/**
 Resolves the one Mac host a call names, or the only one offering `utm`.

 @param host - host alias the call named, or absent

 @returns the host's alias
 */
async function utmAliasOf({ host, }: { readonly host?: string; },): Promise<string> {
  /**
   Hosts offering `utm`.
   */
  const hosts = await hostsForBackend({
    ...(host === undefined ? {} : { host, }),
    backend: 'utm',
  },);
  /**
   The one host this call asks.
   */
  const [entry,] = hosts;
  if (entry === undefined)
    throw new Error('no host offers the utm backend',);
  return entry.alias;
}

/**
 Finds the note a name refers to among notes on one Mac.

 @param alias - SSH alias of the Mac

 @param name - machine name without mvm's prefix

 @returns the note

 @throws Error when no note names it
 */
async function notedMachine({
  alias,
  name,
}: {
  readonly alias: string;
  readonly name: string;
},): Promise<HostNote> {
  /**
   Notes on the Mac.
   */
  const notes = await readHostNotes({
    alias,
    os: 'macos',
  },);
  return findNotedMachine({
    by: 'name',
    notes,
    word: name,
  },);
}

/**
 Runs the maker script on the Mac, which records its own process first, copies
 the base into the attempt folder, rewrites the identity, makes the machine's
 seed with its own key, registers the bundle with UTM, starts it without a
 window and waits until SSH answers.

 @param args - machine identity and folder

 @returns what the maker answered
 */
async function makeUtmMachine({
  alias,
  baseBundle,
  bundle,
  cpus,
  folder,
  key,
  macAddress,
  memoryMiB,
  name,
  network,
  uuid,
}: {
  readonly alias: string;
  readonly baseBundle: string;
  readonly bundle: string;
  readonly cpus: number;
  readonly folder: string;
  readonly key: { readonly privateKeyPath: string; readonly publicKey: string; };
  readonly macAddress: string;
  readonly memoryMiB: number;
  readonly name: string;
  readonly network: 'none' | 'shared';
  readonly uuid: string;
},): Promise<void> {
  /**
   Cloud-init user-data carrying this machine's own key.
   */
  const userData = `#cloud-config
users:
  - name: ${UTM_GUEST_USER}
    sudo: ALL=(ALL) NOPASSWD:ALL
    shell: /bin/bash
    lock_passwd: false
    ssh_authorized_keys:
      - ${key.publicKey}
ssh_pwauth: false
`;
  /**
   Config plist of this machine, identity already rewritten.
   */
  const plist = utmConfigPlist({
    cpus,
    diskPath: 'disk.raw',
    efiVariableStorePath: 'efi_vars.fd',
    macAddress,
    memoryMiB,
    name: utmDisplayName(name,),
    network,
    seedIsoPath: 'seed.iso',
    uuid,
  },);
  /**
   Base64 plists and user-data so no quoting crosses the host shell.
   */
  const encodedPlist = Buffer.from(
    plist,
    'utf8',
  )
    .toString('base64',);
  /**
   Encoded user-data.
   */
  const encodedUserData = Buffer.from(
    userData,
    'utf8',
  )
    .toString('base64',);
  /**
   The maker script: its first act writes its own process number and start time
   into the attempt folder.
   */
  const script = `set -e
folder=${posixQuote(folder,)}
mkdir -p "$folder"
printf '%s\\t%s\\n' "$$" "$(ps -p $$ -o lstart= | sed 's/^ *//;s/ *$//')" > "$folder/maker-process"
cp -c -R ${posixQuote(baseBundle,)} ${posixQuote(bundle,)}
printf %s ${posixQuote(encodedPlist,)} | base64 -d > ${posixQuote(`${bundle}/config.plist`,)}
printf %s ${posixQuote(encodedUserData,)} | base64 -d > "$folder/user-data"
printf 'instance-id: ${utmDisplayName(name,)}\nlocal-hostname: ${utmDisplayName(name,)}\n' > "$folder/meta-data"
rm -f -- ${posixQuote(`${bundle}/Data/seed.iso`,)}
hdiutil makehybrid -iso -joliet -default-volume-name cidata -o ${posixQuote(`${bundle}/Data/seed.iso`,)} "$folder"
open -g -a /Applications/UTM.app ${posixQuote(bundle,)}
`;
  /**
   What the maker script answered.
   */
  const made = await runOnHost({
    alias,
    deadlineMs: 120_000,
    words: [
      'sh',
      '-c',
      posixQuote(script,),
    ],
  },);
  if (made.status !== 0) {
    throw new Error(`making the bundle of ${name} on host ${alias} failed with status ${String(made.status,)}: ${(made.stderr.trim() || made.stdout.trim() || 'no output')}`,);
  }
  /**
   Start answer from UTM.
   */
  const started = await runUtmctl({
    alias,
    args: [
      'start',
      uuid,
    ],
  },);
  if (started.status !== 0) {
    throw new Error(`utmctl start ${uuid} failed: ${(started.stderr.trim() || started.stdout.trim() || 'no output')}`,);
  }
  if (network === 'none')
    return;
  /**
   Address UTM answers, polled within the call's bound.
   */
  let address = '';
  /**
   When the address wait started.
   */
  const addressStarted = Date.now();
  while ((address === '') && ((Date.now() - addressStarted) < 90_000)) {
    // oxlint-disable-next-line no-await-in-loop -- one address question at a time until it answers
    address = await utmIpAddress({
      alias,
      uuid,
    },);
    if (address === '') {
      // oxlint-disable-next-line no-await-in-loop -- wait between questions
      await new Promise(function pause(resolve,) {
        setTimeout(
          resolve,
          1_000,
        );
      },);
    }
  }
  if (address === '')
    throw new Error(`machine ${name} (UTM ${uuid}) on host ${alias} never answered with an address`,);
  await waitForGuestSsh({
    address,
    alias,
    deadlineMs: 90_000,
    keyPath: key.privateKeyPath,
  },);
}

//endregion Helpers

//region Backend

/**
 The UTM backend: Linux machines on a Mac.
 */
export const utmBackend: Backend = {
  async create(args,): Promise<CreatedMachine> {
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
    /**
     Alias of the Mac this create works on.
     */
    const alias = await utmAliasOf({
      ...(args.host === undefined ? {} : { host: args.host, }),
    },);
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
     Memory in mebibytes.
     */
    const memoryGiB = args.memoryGiB ?? 2;
    /**
     Memory in MiB for UTM's plist.
     */
    const memoryMiB = memoryGiB * 1_024;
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
      await scheduleUtmDeleteAfter({
        alias,
        deleteAfter: args.deleteAfter,
        uuid,
      },);
      /**
       Logger scoped to this create.
       */
      const rl = tagged({
        tag: utmBackend.create.name,
        l,
      },);
      rl.info(`scheduled a launch agent of the signed-in user to stop ${uuid} and another to delete it after ${args.deleteAfter}`,);
    }
    return made.created;
  },
  async destroy(args: DestroyTarget,): Promise<void> {
    if (args.by === 'id') {
      // Resolve by identifier across the Mac's notes.
      /**
       Alias of the Mac.
       */
      const alias = await utmAliasOf({},);
      /**
       Notes on the Mac.
       */
      const notes = await readHostNotes({
        alias,
        os: 'macos',
      },);
      /**
       Note whose identifier matches.
       */
      const note = findNotedMachine({
        by: 'id',
        notes,
        word: args.word,
      },);
      /**
       Outcome of ending it.
       */
      const outcome = await (isMacosNote(note,)
        ? endMacosMachine
        : endUtmMachine)({
          alias,
          note,
          os: 'macos',
        },);
      if (!outcome.gone) {
        throw new Error(`could not end machine ${note.name} (UTM ${note.machineId ?? 'unrecorded'}) on host ${alias}: ${outcome.left}; the note stays`,);
      }
      await removeHostNote({
        alias,
        attempt: note.attempt,
        name: note.name,
        notes,
        os: 'macos',
      },);
      return;
    }
    /**
     Alias of the Mac.
     */
    const alias = await utmAliasOf({},);
    /**
     Notes on the Mac.
     */
    const notes = await readHostNotes({
      alias,
      os: 'macos',
    },);
    /**
     Note the name names.
     */
    const note = findNotedMachine({
      by: 'name',
      notes,
      word: args.word,
    },);
    /**
     Outcome of ending it.
     */
    const outcome = await (isMacosNote(note,)
      ? endMacosMachine
      : endUtmMachine)({
        alias,
        note,
        os: 'macos',
      },);
    if (!outcome.gone) {
      throw new Error(`could not end machine ${note.name} (UTM ${note.machineId ?? 'unrecorded'}) on host ${alias}: ${outcome.left}; the note stays`,);
    }
    await removeHostNote({
      alias,
      attempt: note.attempt,
      name: note.name,
      notes,
      os: 'macos',
    },);
  },
  async destroyAll(): Promise<void> {
    /**
     Alias of the Mac.
     */
    const alias = await utmAliasOf({},);
    /**
     Checkout mark of this checkout.
     */
    const checkout = await repositoryRootFrom(process.cwd(),);
    /**
     Notes on the Mac.
     */
    const notes = await readHostNotes({
      alias,
      os: 'macos',
    },);
    for (const note of notes) {
      if (note.checkout !== checkout) {
        // oxlint-disable-next-line no-continue -- another checkout's machine stays untouched
        continue;
      }
      // oxlint-disable-next-line no-await-in-loop -- one machine ended at a time
      const outcome = await (isMacosNote(note,)
        ? endMacosMachine
        : endUtmMachine)({
          alias,
          note,
          os: 'macos',
        },);
      if (!outcome.gone) {
        throw new Error(`could not end machine ${note.name} (UTM ${note.machineId ?? 'unrecorded'}) on host ${alias}: ${outcome.left}; the note stays`,);
      }
      // oxlint-disable-next-line no-await-in-loop -- one note removed at a time
      await removeHostNote({
        alias,
        attempt: note.attempt,
        name: note.name,
        os: 'macos',
      },);
    }
  },
  async exec(args,): Promise<ExecResult> {
    /**
     Alias of the Mac.
     */
    const alias = await utmAliasOf({},);
    /**
     Note the name names.
     */
    const note = await notedMachine({
      alias,
      name: args.name,
    },);
    if (isMacosNote(note,)) {
      return await execMacosNote({
        alias,
        note,
        ...(args.standardInput === undefined ? {} : { standardInput: args.standardInput, }),
        words: args.words,
      },);
    }
    if (note.machineId === undefined)
      throw new Error(`machine ${args.name} has no UTM identifier in its note, so nothing is run in it`,);
    /**
     Address UTM answers for the machine.
     */
    const address = await utmIpAddress({
      alias,
      uuid: note.machineId,
    },);
    if (address === '')
      throw new Error(`UTM reports no address for machine ${args.name} (UTM ${note.machineId}) on host ${alias}`,);
    return await utmGuestExec({
      address,
      alias,
      keyPath: join(
        machineKeyDir({ uuid: note.machineId, },),
        GUEST_KEY_FILE,
      ),
      ...(args.standardInput === undefined ? {} : { standardInput: args.standardInput, }),
      words: args.words,
    },);
  },
  async leftovers(args,): Promise<readonly Leftover[]> {
    /**
     Alias of the Mac.
     */
    const alias = await utmAliasOf({
      ...(args?.host === undefined ? {} : { host: args.host, }),
    },);
    /**
     Folder name mvm's base lives under, which is not a machine.
     */
    const baseFolderName = 'base';
    /**
     Raw entries of mvm's folder, so the base folder and the helper are not reported as leftovers.
     */
    const entries: readonly string[] = await listHostFolder({
      alias,
      os: 'macos',
      path: utmBaseFolder(),
    },);
    /**
     Notes standing on the Mac.
     */
    const notes = await readHostNotes({
      alias,
      os: 'macos',
    },);
    /**
     Names notes account for: each machine's name and its attempt folder.
     */
    const noted = new Set(notes.flatMap(function names(note,) {
      return [
        note.name,
        note.folder.slice(note.folder.lastIndexOf('/',) + 1,),
      ];
    },),);
    /**
     Bookkeeping files, not machines.
     */
    const bookkeeping = new Set([
      'notes.json',
      'hold.json',
      baseFolderName,
      'macos-helper',
    ],);
    return entries.filter(function unaccounted(name,) {
      return (!bookkeeping.has(name,)) && (!noted.has(name,));
    },)
      .map(function leftover(name,): Leftover {
        return {
          backend: 'utm',
          display: `${name} in mvm's folder on host ${alias} (${utmBaseFolder()})`,
          host: alias,
          kind: 'host-leftover',
          name,
        };
      },);
  },
  async list(args,): Promise<readonly VmInfo[]> {
    /**
     Alias of the Mac.
     */
    const alias = await utmAliasOf({
      ...(args?.host === undefined ? {} : { host: args.host, }),
    },);
    /**
     Notes standing on the Mac.
     */
    const notes = await readHostNotes({
      alias,
      os: 'macos',
    },);
    /**
     UTM's own listing, asked once.
     */
    const rows = await utmList({ alias, },);
    /**
     Whether UTM still lists an identifier.
     */
    const listed = new Set(rows.map(function uuidOf(row,) {
      return row.uuid;
    },),);
    await clearGoneMacosNotes({
      alias,
      notes,
    },);
    for (const note of notes) {
      if (isMacosNote(note,)) {
        // oxlint-disable-next-line no-continue -- macOS notes were cleared above
        continue;
      }
      if ((note.state !== 'ready') || (note.machineId === undefined)
        || listed.has(note.machineId))
        continue;
      // oxlint-disable-next-line no-await-in-loop -- one ended machine cleared at a time
      const outcome = await endUtmMachine({
        alias,
        note,
        os: 'macos',
      },);
      if (outcome.gone) {
        // oxlint-disable-next-line no-await-in-loop -- one note removed at a time
        await removeHostNote({
          alias,
          attempt: note.attempt,
          name: note.name,
          os: 'macos',
        },);
      }
    }
    return await listMachinesOnHost({
      askStates: askUtmAndMacosMachineStates,
      backend: 'utm',
      entry: {
        alias,
        backends: ['utm',],
      },
    },);
  },
  async pullFile(args,): Promise<Buffer> {
    /**
     Alias of the Mac.
     */
    const alias = await utmAliasOf({},);
    /**
     Note the name names.
     */
    const note = await notedMachine({
      alias,
      name: args.name,
    },);
    if (isMacosNote(note,)) {
      return await pullMacosNote({
        alias,
        guestPath: args.guestPath,
        note,
      },);
    }
    if (note.machineId === undefined)
      throw new Error(`machine ${args.name} has no UTM identifier in its note, so nothing is read from it`,);
    /**
     Address UTM answers.
     */
    const address = await utmIpAddress({
      alias,
      uuid: note.machineId,
    },);
    if (address === '')
      throw new Error(`UTM reports no address for machine ${args.name} (UTM ${note.machineId}) on host ${alias}`,);
    return await utmPullFile({
      address,
      alias,
      guestPath: args.guestPath,
      keyPath: join(
        machineKeyDir({ uuid: note.machineId, },),
        GUEST_KEY_FILE,
      ),
    },);
  },
  async pushFile(args,): Promise<string> {
    /**
     Alias of the Mac.
     */
    const alias = await utmAliasOf({},);
    /**
     Note the name names.
     */
    const note = await notedMachine({
      alias,
      name: args.name,
    },);
    if (isMacosNote(note,)) {
      return await pushMacosNote({
        alias,
        guestPath: args.guestPath,
        hostPath: args.hostPath,
        note,
      },);
    }
    if (note.machineId === undefined)
      throw new Error(`machine ${args.name} has no UTM identifier in its note, so nothing is written into it`,);
    /**
     Address UTM answers.
     */
    const address = await utmIpAddress({
      alias,
      uuid: note.machineId,
    },);
    if (address === '')
      throw new Error(`UTM reports no address for machine ${args.name} (UTM ${note.machineId}) on host ${alias}`,);
    /**
     Local bytes to push.
     */
    const content = await readFile(args.hostPath,);
    return await utmPushFile({
      address,
      alias,
      content,
      guestPath: args.guestPath,
      keyPath: join(
        machineKeyDir({ uuid: note.machineId, },),
        GUEST_KEY_FILE,
      ),
    },);
  },
  async sizes(_args: SizesRequest,): Promise<SizesAnswer> {
    return {
      lines: ['the utm backend makes one size: 2 processors and 2 GiB, a copy of the Ubuntu base on the Mac\'s external drive',],
    };
  },
  async update(): Promise<void> {
    throw new Error('the utm backend updates nothing: its base is one Ubuntu 24.04 arm64 cloud image on the Mac\'s external drive',);
  },
  async clone(): Promise<void> {
    throw new Error('the utm backend clones nothing yet: a copy of a running machine through cp -c -R is not built',);
  },
  async run(): Promise<never> {
    throw new Error('the utm backend runs no throwaway machine yet: run-commit comes last',);
  },
  async shell(): Promise<never> {
    throw new Error('the utm backend opens no interactive shell yet: use exec',);
  },
};

//endregion Backend

export {
  posixQuote as utmPosixQuote,
};
export {
  macAddressFor,
  newUtmUuid,
  utmConfigPlist,
  utmDisplayName,
} from './utm-bundle.ts';
export {
  utmBaseFolder,
  utmDataDir,
  utmctlCommand,
  utmctlTimeoutMs,
} from './config.ts';
export {
  deleteAgentLabel,
  scheduleUtmDeleteAfter,
  stopAgentLabel,
  utmAgentPlist,
} from './utm-delete-after.ts';
export { endUtmMachine, } from './utm-end.ts';
export {
  ensureMacosGuestHelper,
  MACOS_BASE_BUNDLE_ENV,
  MACOS_HELPER_FOLDER_NAME,
  macosBaseBundle,
  macosHelperBinary,
  macosHelperFolder,
} from './macos-guest-helper.ts';
export {
  MACOS_GUEST_HELPER_ENTITLEMENTS,
  MACOS_GUEST_HELPER_SWIFT_SOURCE,
} from './macos-guest-virtualization-helper-source.ts';
export {
  ensureMacosBaseKey,
  ensureMacosMachineKey,
  MACOS_GUEST_USER,
  MACOS_LEASES_PATH_ENV,
  macosGuestAddressFromLease,
  macosHelperProcessPath,
} from './macos-guest-ssh.ts';
export {
  createMacosMachine,
  isMacosNote,
  MACOS_MAX_MEMORY_GIB,
  MACOS_MAX_VCPUS,
  macosAttemptFolder,
  macosMachineSize,
} from './utm-macos-machine.ts';
export {
  askUtmAndMacosMachineStates,
  clearGoneMacosNotes,
  endMacosMachine,
} from './utm-macos-end.ts';
export {
  parseUtmList,
  utmIpAddress,
  utmList,
  type UtmListRow,
} from './utm-list.ts';
export {
  stateOfUtmStatus,
} from './utm-states.ts';
export { findNotedMachine, } from './utm-target.ts';
export {
  runUtmctl,
  UtmCommandFailedError,
  UtmNoAnswerError,
  utmctlOrThrow,
  type UtmctlAnswer,
} from './utmctl.ts';
