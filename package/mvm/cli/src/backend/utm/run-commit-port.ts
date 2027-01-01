/**
 The UTM port of the provider-neutral `run-commit` core: a fresh Linux machine
 made through the same `create` the backend uses (a copy of the Ubuntu base
 with its two launch agents for the timed end), the shared guest script streamed
 over the guest's SSH as root, files pulled as root, and the machine ended by
 its note's UUID and attempt folder.

 No template is kept between runs: the machine starts fresh from the Ubuntu
 base copy each time. The port's shared signal handling and contract live in
 `../host-run-commit/port.ts`.

 @module
 */

import { join, } from 'node:path';

import {
  validateName,
  VM_PREFIX,
} from '../../config.ts';
import { createHostRunCommitPort, } from '../host-run-commit/port.ts';
import type { RunCommitPort, } from '../run-commit/port.ts';
import {
  readHostNotes,
  removeHostNote,
} from '../hosts/index.ts';
import { create, } from './utm-create-operation.ts';
import { endUtmMachine, } from './utm-end.ts';
import {
  GUEST_KEY_FILE,
  notedMachine,
  utmAliasOf,
} from './utm-host-lookup.ts';
import { utmIpAddress, } from './utm-list.ts';
import { utmGuestStreamExec, } from './utm-ssh.ts';
import { utmPullFile, } from './utm-ssh-files.ts';
import { machineKeyDir, } from './utm-ssh-keys.ts';

//region Constants

/**
 How long a UTM machine made for one command lives before its launch agents end
 it, whatever became of the command or of this process.

 One day, the same reason as the rented providers' one-command end: jobs of two
 hours are ordinary in this repository, and a machine left by a killed run costs
 local disk and memory rather than money, but must still end without this
 computer.
 */
export const UTM_RUN_COMMIT_DELETE_AFTER = '24h';

//endregion Constants

//region Helpers

/**
 Ends the machine one run-commit name stands for on the Mac, through the note
 that the create wrote, and answers once the Mac proved it gone.

 @param host - host alias the run named, when any

 @param name - machine name without mvm's prefix

 @throws Error when a note of the name stands and its machine could not be proved gone
 */
async function endRunCommitMachine({
  host,
  name,
}: {
  readonly host?: string;
  readonly name: string;
},): Promise<void> {
  /**
   Alias of the Mac the machine stands on.
   */
  const alias = await utmAliasOf(host === undefined ? {} : { host, },);
  /**
   Notes on that Mac.
   */
  const notes = await readHostNotes({
    alias,
    os: 'macos',
  },);
  /**
   Note of this run's machine, when it still stands.
   */
  const note = notes.find(function sameName(entry,) {
    return entry.name === name;
  },);
  if (note === undefined)
    return;
  /**
   Outcome of ending it.
   */
  const outcome = await endUtmMachine({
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
    os: 'macos',
  },);
}

/**
 Resolves the Mac, ready note, guest address and key of one run-commit machine
 for a guest command or a pull.

 @param host - host alias the run named, when any

 @param name - machine name without mvm's prefix

 @returns alias, address and private key path of the machine's guest
 */
async function readyGuestOf({
  host,
  name,
}: {
  readonly host?: string;
  readonly name: string;
},): Promise<{
  readonly address: string;
  readonly alias: string;
  readonly keyPath: string;
}> {
  /**
   Alias of the Mac the machine stands on.
   */
  const alias = await utmAliasOf(host === undefined ? {} : { host, },);
  /**
   Ready note the name names.
   */
  const note = await notedMachine({
    alias,
    name,
  },);
  if ((note.state !== 'ready') || (note.machineId === undefined)) {
    throw new Error(`machine ${name} on host ${alias} has no ready note with a UTM identifier, so its guest cannot be reached`,);
  }
  /**
   Address UTM answers for the machine.
   */
  const address = await utmIpAddress({
    alias,
    uuid: note.machineId,
  },);
  if (address === '') {
    throw new Error(`UTM reports no address for machine ${name} (UTM ${note.machineId}) on host ${alias}`,);
  }
  return {
    address,
    alias,
    keyPath: join(
      machineKeyDir({ uuid: note.machineId, },),
      GUEST_KEY_FILE,
    ),
  };
}

//endregion Helpers

//region Port

/**
 Builds one UTM `run-commit` port for one Mac.

 @param host - host alias the run named, when any

 @returns the port

 @example
 ```ts
 const port = createUtmRunCommitPort({ host: 'm1' });
 ```
 */
export function createUtmRunCommitPort({
  host,
}: {
  readonly host?: string;
} = {},): RunCommitPort {
  return createHostRunCommitPort({
    extras: { runsCommandsAsRoot: true, },
    fullNameOf(name: string,): string {
      return `${VM_PREFIX}${name}`;
    },
    kind: 'utm',
    label: 'UTM',
    operations: {
      async createMachine(request,) {
        return await create({
          deleteAfter: UTM_RUN_COMMIT_DELETE_AFTER,
          ...(request.diskGiB === undefined ? {} : { diskGiB: request.diskGiB, }),
          ...(host === undefined ? {} : { host, }),
          ...(request.memoryGiB === undefined ? {} : { memoryGiB: request.memoryGiB, }),
          name: request.name,
          ...(request.vcpus === undefined ? {} : { vcpus: request.vcpus, }),
        },);
      },
      async destroyMachine({ name, },) {
        await endRunCommitMachine({
          ...(host === undefined ? {} : { host, }),
          name,
        },);
      },
      async pullFile({
        guestPath,
        name,
      },) {
        /**
         Mac, guest address and key of this run-commit machine.
         */
        const guest = await readyGuestOf({
          ...(host === undefined ? {} : { host, }),
          name,
        },);
        return await utmPullFile({
          address: guest.address,
          alias: guest.alias,
          asRoot: true,
          guestPath,
          keyPath: guest.keyPath,
        },);
      },
      async streamCommand({
        name,
        signal,
        words,
      },) {
        /**
         Mac, guest address and key of this run-commit machine.
         */
        const guest = await readyGuestOf({
          ...(host === undefined ? {} : { host, }),
          name,
        },);
        return await utmGuestStreamExec({
          address: guest.address,
          alias: guest.alias,
          keyPath: guest.keyPath,
          ...(signal === undefined ? {} : { signal, }),
          words: [
            'sudo',
            '--non-interactive',
            '--',
            ...words,
          ],
        },);
      },
    },
    validateName,
  },);
}

//endregion Port
