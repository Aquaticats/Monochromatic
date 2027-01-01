/**
 The shared `run-commit` port of the host backends: a fresh machine each run
 with no kept template, the backend's create and destroy, the backend's
 streamed guest command, a byte-exact pull as root, and a machine ended on an
 interrupt or when setup fails.

 Hyper-V and UTM differ in how they make a machine and reach its guest shell;
 the signal handling, cleanup, template-less shape and port contract live here
 once.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { machineMayStillStandSentence, } from '../../machine-may-still-stand.ts';
import type {
  BackendKind,
  CreatedMachine,
} from '../types.ts';
import { RUN_COMMIT_FETCH_BOUNDS, } from '../run-commit/commit-fetch-retry.ts';
import type { RunCommitPort, } from '../run-commit/port.ts';
import type { GuestCommandOutcome, } from '../run-commit/connection-lost.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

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

//region Contracts a host backend hands over

/**
 What one host backend supplies to the shared port: its own machine create,
 end, streamed command and pull, all naming the unprefixed machine name.

 @example
 ```ts
 const operations: HostRunCommitOperations = {
   createMachine: async ({ name }) => hyperVCreate({ name }),
   destroyMachine: async ({ name }) => endHyperV({ name }),
   pullFile: async ({ guestPath, name }) => hyperVPull({ asRoot: true, guestPath, name }),
   streamCommand: async ({ name, words }) => hyperVStream({ name, words }),
 };
 ```
 */
export type HostRunCommitOperations = {
  /**
   Creates one fresh machine of the named shape.
   */
  readonly createMachine: (request: {
    readonly diskGiB?: number;
    readonly name: string;
    readonly memoryGiB?: number;
    readonly vcpus?: number;
  },) => Promise<CreatedMachine>;
  /**
   Ends the machine of that name and answers once it is confirmed gone.
   */
  readonly destroyMachine: (input: {
    readonly name: string;
  },) => Promise<void>;
  /**
   Pulls one guest file out as root.
   */
  readonly pullFile: (input: {
    readonly name: string;
    readonly guestPath: string;
  },) => Promise<Buffer>;
  /**
   Streams one guest command line and answers its exit code.
   */
  readonly streamCommand: (input: {
    readonly name: string;
    readonly phase?: 'setup' | 'command' | 'single';
    readonly signal?: AbortSignal;
    readonly words: readonly string[];
  },) => Promise<number>;
  /**
   Streams one guest command line and tells a command's own exit from a lost
   connection, when the backend can.
   */
  readonly streamCommandOutcome?: (input: {
    readonly name: string;
    readonly phase?: 'setup' | 'command' | 'single';
    readonly signal?: AbortSignal;
    readonly words: readonly string[];
  },) => Promise<GuestCommandOutcome>;
};

/**
 Extra port fields a host backend sets beyond the shared template-less shape.

 @example
 ```ts
 const extras: HostRunCommitExtras = { guestPathStyle: 'windows', writesGuestMetrics: false };
 ```
 */
export type HostRunCommitExtras = Pick<RunCommitPort, 'guestCheckoutDir' | 'guestPathStyle' | 'guestScriptsOf' | 'guestScriptWordsOf' | 'normalUserRefusal' | 'runsCommandsAsRoot' | 'templateBeforeCommand' | 'writesGuestMetrics'>;

//endregion Contracts a host backend hands over

//region Port

/**
 Builds the shared template-less `run-commit` port for one host backend.

 @param kind - backend kind named in the may-still-stand sentence

 @param label - backend's name in progress lines

 @param fullNameOf - full provider machine name of one unprefixed name

 @param operations - backend's own create, end, stream and pull

 @param validateName - validates one machine name for the backend

 @returns the port

 @example
 ```ts
 const port = createHostRunCommitPort({
   fullNameOf: name => `mvm-${name}`,
   kind: 'hyper-v',
   label: 'Hyper-V',
   operations,
   validateName,
 });
 ```
 */
export function createHostRunCommitPort({
  extras,
  fullNameOf,
  kind,
  label,
  operations,
  validateName,
}: {
  readonly extras?: HostRunCommitExtras;
  readonly fullNameOf: (name: string,) => string;
  readonly kind: BackendKind;
  readonly label: string;
  readonly operations: HostRunCommitOperations;
  readonly validateName: (name: string,) => void;
},): RunCommitPort {
  /**
   Logger scoped to this port.
   */
  const rl = tagged({
    tag: createHostRunCommitPort.name,
    l,
  },);
  /**
   Streamed outcome operation this backend supplied, when any.
   */
  const streamOutcome = operations.streamCommandOutcome;
  return {
    checkoutFetchLowSpeedLimitBytesPerSecond: RUN_COMMIT_FETCH_BOUNDS.localLowSpeedLimitBytesPerSecond,
    kind,
    noKeptTemplateReason: 'this provider keeps no new template for this run',
    async createMachine(request,): Promise<CreatedMachine> {
      rl.debug(`creating ${label} run-commit machine ${request.name}`,);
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
        rl.info(`received ${signal} while making ${label} machine ${request.name}, cleaning up...`,);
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
        const created = await operations.createMachine({
          ...(request.diskGiB === undefined ? {} : { diskGiB: request.diskGiB, }),
          ...(request.memoryGiB === undefined ? {} : { memoryGiB: request.memoryGiB, }),
          name: request.name,
          ...(request.vcpus === undefined ? {} : { vcpus: request.vcpus, }),
        },);
        if (interrupted.signal !== undefined) {
          await operations.destroyMachine({ name: request.name, },);
          process.kill(
            process.pid,
            interrupted.signal,
          );
        }
        return created;
      }
      catch (error: unknown) {
        try {
          await operations.destroyMachine({ name: request.name, },);
        }
        catch (cleanupError: unknown) {
          throw new Error(
            `making ${label} machine ${request.name} failed: ${caughtValueText(error,)}; ending what it left also failed: ${caughtValueText(cleanupError,)}`,
            { cause: cleanupError, },
          );
        }
        throw error;
      }
    },
    createTemplate(): Promise<void> {
      // The machine starts fresh each run: a host backend keeps no template between runs.
      return Promise.resolve();
    },
    async destroyMachine({ name, },): Promise<void> {
      await operations.destroyMachine({ name, },);
    },
    fullNameOf,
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
        kind,
        name,
      },);
    },
    async pullFile({
      guestPath,
      name,
    },): Promise<Buffer> {
      return await operations.pullFile({
        guestPath,
        name,
      },);
    },
    removeTemplate(): Promise<void> {
      // The machine starts fresh each run: a host backend keeps no template between runs.
      return Promise.resolve();
    },
    async streamCommand({
      name,
      phase,
      signal,
      words,
    },): Promise<number> {
      if (signal?.aborted === true)
        return SIGINT_EXIT_STATUS;
      return await operations.streamCommand({
        name,
        ...(phase === undefined ? {} : { phase, }),
        ...(signal === undefined ? {} : { signal, }),
        words,
      },);
    },
    ...(streamOutcome === undefined
      ? {}
      : {
        async streamCommandOutcome({
          name,
          phase,
          signal,
          words,
        },): Promise<GuestCommandOutcome> {
          if (signal?.aborted === true) {
            return {
              code: SIGINT_EXIT_STATUS,
              kind: 'exited',
            };
          }
          return await streamOutcome({
            name,
            ...(phase === undefined ? {} : { phase, }),
            ...(signal === undefined ? {} : { signal, }),
            words,
          },);
        },
      }),
    ...extras,
    validateName,
  };
}

//endregion Port
