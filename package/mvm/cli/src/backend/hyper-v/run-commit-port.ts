/**
 The Hyper-V port of the provider-neutral `run-commit` core: a fresh Linux
 machine made through the same `create` the backend uses (with the deadline task
 that ends it), the shared guest script streamed over the relay's SSH as root,
 files pulled as root, and the machine ended by its note's identifier and folder.

 No template is kept between runs: the machine starts fresh from the read-only
 Ubuntu base each time, and no child disk is saved as a template.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  validateName,
  VM_PREFIX,
} from '../../config.ts';
import { machineMayStillStandSentence, } from '../../machine-may-still-stand.ts';
import type { CreatedMachine, } from '../types.ts';
import { endOneNotedMachine, } from './destroy.ts';
import {
  hyperVHostAlias,
  readHyperVNotes,
} from './operations.ts';
import { createHyperVMachine, } from './create-machine.ts';
import {
  hyperVStreamExec,
  hyperVPullFile,
} from './run-command.ts';
import type { RunCommitPort, } from '../run-commit/port.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 How long a Hyper-V machine made for one command lives before its scheduled task
 ends it, whatever became of the command or of this process.

 One day, the same reason as the rented providers' one-command end: jobs of two
 hours are ordinary in this repository, and a machine left by a killed run costs
 local disk and memory rather than money, but must still end without this
 computer.
 */
export const HYPER_V_RUN_COMMIT_DELETE_AFTER = '24h';

/**
 Exit status a shell reports for a command ended by `SIGINT`: 128 plus signal 2.
 */
const SIGINT_EXIT_STATUS = 130;

/**
 Signals that ask a run to end: the terminal's interrupt, a service manager's
 termination and a closed terminal.
 */
const ENDING_SIGNALS = [
  'SIGINT',
  'SIGTERM',
  'SIGHUP',
] as const;

//endregion Constants

//region Helpers

/**
 Ends the machine one run-commit name stands for on the host, through the note
 that the create wrote, and answers once the host proved it gone.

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
   Host alias the machine stands on.
   */
  const alias = await hyperVHostAlias(host === undefined ? {} : { host, },);
  /**
   Notes standing on that host.
   */
  const notes = await readHyperVNotes(alias,);
  /**
   Note of this run's machine, when it still stands.
   */
  const note = notes.find(function sameName(entry,) {
    return entry.name === name;
  },);
  if (note === undefined)
    return;
  await endOneNotedMachine({
    alias,
    note,
  },);
}

//endregion Helpers

//region Port

/**
 Builds one Hyper-V `run-commit` port for one host.

 @param host - host alias the run named, when any

 @returns the port

 @example
 ```ts
 const port = createHyperVRunCommitPort({ host: 'x13-win' });
 ```
 */
export function createHyperVRunCommitPort({
  host,
}: {
  readonly host?: string;
} = {},): RunCommitPort {
  /**
   Logger scoped to this port.
   */
  const rl = tagged({
    tag: createHyperVRunCommitPort.name,
    l,
  },);
  return {
    kind: 'hyper-v',
    async createMachine(request,): Promise<CreatedMachine> {
      rl.debug(`creating Hyper-V run-commit machine ${request.name}`,);
      /**
       The ending signal received while the machine is being made, when one arrived.
       */
      const interrupted: { signal?: NodeJS.Signals; } = {};
      /**
       Stops the first ending signal from killing this process before the machine
       is ended, so a Ctrl-C during a make removes what the make put on the host.

       @param signal - the ending signal received
       */
      function onSignal(signal: NodeJS.Signals,): void {
        if (interrupted.signal !== undefined)
          return;
        interrupted.signal = signal;
        rl.info(`received ${signal} while making Hyper-V machine ${request.name}, cleaning up...`,);
      }
      for (const signal of ENDING_SIGNALS) {
        process.on(
          signal,
          onSignal,
        );
      }
      /**
       Removes this create's ending-signal listeners when the create ends.
       */
      using _listeners = {
        [Symbol.dispose](): void {
          for (const signal of ENDING_SIGNALS) {
            process.removeListener(
              signal,
              onSignal,
            );
          }
        },
      };
      try {
        /**
         What the create answered.
         */
        const created = await createHyperVMachine({
          deleteAfter: HYPER_V_RUN_COMMIT_DELETE_AFTER,
          ...(host === undefined ? {} : { host, }),
          ...(request.memoryGiB === undefined ? {} : { memoryGiB: request.memoryGiB, }),
          name: request.name,
          ...(request.vcpus === undefined ? {} : { vcpus: request.vcpus, }),
        },);
        if (interrupted.signal !== undefined) {
          await endRunCommitMachine({
            ...(host === undefined ? {} : { host, }),
            name: request.name,
          },);
          process.kill(
            process.pid,
            interrupted.signal,
          );
        }
        return created;
      }
      catch (error: unknown) {
        try {
          await endRunCommitMachine({
            ...(host === undefined ? {} : { host, }),
            name: request.name,
          },);
        }
        catch (cleanupError: unknown) {
          throw new Error(
            `making Hyper-V machine ${request.name} failed: ${caughtValueText(error,)}; ending what it left also failed: ${caughtValueText(cleanupError,)}`,
            { cause: cleanupError, },
          );
        }
        throw error;
      }
    },
    createTemplate(): Promise<void> {
      // The machine starts fresh each run: Hyper-V keeps no template between runs.
      return Promise.resolve();
    },
    async destroyMachine({
      name,
    },): Promise<void> {
      await endRunCommitMachine({
        ...(host === undefined ? {} : { host, }),
        name,
      },);
    },
    fullNameOf(name: string,): string {
      return `${VM_PREFIX}${name}`;
    },
    isRecoverableCreateFailure(): boolean {
      return false;
    },
    keepsNoNewTemplate: true,
    listTemplates(): Promise<readonly string[]> {
      // The machine starts fresh each run: no template stands to list.
      return Promise.resolve([],);
    },
    mayStillStandSentence(name: string,): string {
      return machineMayStillStandSentence({
        kind: 'hyper-v',
        name,
      },);
    },
    async pullFile({
      guestPath,
      name,
    },): Promise<Buffer> {
      return await hyperVPullFile({
        asRoot: true,
        guestPath,
        ...(host === undefined ? {} : { host, }),
        name,
      },);
    },
    removeTemplate(): Promise<void> {
      // The machine starts fresh each run: Hyper-V keeps no template between runs.
      return Promise.resolve();
    },
    async streamCommand({
      name,
      signal,
      words,
    },): Promise<number> {
      if (signal?.aborted === true)
        return SIGINT_EXIT_STATUS;
      return await hyperVStreamExec({
        ...(host === undefined ? {} : { host, }),
        name,
        ...(signal === undefined ? {} : { signal, }),
        words: [
          'sudo',
          '--non-interactive',
          '--',
          ...words,
        ],
      },);
    },
    validateName(name: string,): void {
      validateName(name,);
    },
  };
}

//endregion Port
