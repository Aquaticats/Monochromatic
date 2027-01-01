/**
 The AWS port of the provider-neutral `run-commit` core: a fresh machine made
 through the same create `mvm --backend aws create` uses, a root command
 streamed over Session Manager, a file pull that reads as root, and a destroy
 that leaves no machine, launch template, schedule or kept template.

 No template is kept between runs, as `keepingNoNewTemplate` says of a port
 that keeps nothing: the machine starts fresh each time, and no image or disk
 is made.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { machineMayStillStandSentence, } from '../../machine-may-still-stand.ts';
import type {
  RunCommitAttempt,
  RunCommitPort,
} from '../run-commit/port.ts';
import type { GuestCommandOutcome, } from '../run-commit/connection-lost.ts';
import {
  MACHINE_STILL_STANDS,
  RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
  type RunCommitMachineGoneReason,
} from '../run-commit/machine-gone.ts';
import { runCommitCommandWasLost, } from '../run-commit/command-was-lost.ts';
import type { CreatedMachine, } from '../types.ts';
import { awsCreate, } from './create.ts';
import { awsDestroy, } from './destroy.ts';
import { validateAwsName, } from './machine-name.ts';
import {
  isRecoverableAwsRunCommitFailure,
  kindOfAwsRunCommitFailure,
} from './run-commit-failure.ts';
import { pullFileFromAwsMachine, } from './run-commit-pull.ts';
import {
  awsMachineGoneReasonAfterPull,
  streamAwsCommand,
} from './run-commit-stream.ts';
import { maskAwsText, } from './masking.ts';
import { startAwsDevToolsImageBake, } from './start-stored-image-bake.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Port

/**
 Builds one AWS `run-commit` port.

 @returns the port

 @example
 ```ts
 const port = createAwsRunCommitPort();
 ```
 */
export function createAwsRunCommitPort(): RunCommitPort {
  return {
    kind: 'aws',
    runsCommandsAsRoot: true,
    async createMachine(request,): Promise<CreatedMachine> {
      /**
       Region the machine stood in and whether it booted a stored dev-tools image.
       */
      const choice: {
        used?: boolean;
        region?: string
      } = {};
      /**
       The machine Amazon made.
       */
      const machine = await awsCreate({
        ...((request.awsMarket === undefined) ? {} : { awsMarket: request.awsMarket, }),
        ...((request.diskGiB === undefined) ? {} : { diskGiB: request.diskGiB, }),
        ...((request.location === undefined) ? {} : { location: request.location, }),
        ...((request.lostPlace === undefined) ? {} : { lostPlace: request.lostPlace, }),
        ...((request.memoryGiB === undefined) ? {} : { memoryGiB: request.memoryGiB, }),
        name: request.name,
        ...((request.needs === undefined) ? {} : { needs: request.needs, }),
        ...((request.rental === undefined) ? {} : { rental: request.rental, }),
        ...((request.serverType === undefined) ? {} : { serverType: request.serverType, }),
        onStoredImageChoice: function rememberChoice(stored,) {
          choice.used = stored.used;
          choice.region = stored.region;
        },
        storedDevToolsImage: true,
        ...((request.vcpus === undefined) ? {} : { vcpus: request.vcpus, }),
      },);
      if (((choice.used) === false) && (choice.region !== undefined)) {
        /**
         Logger of the background bake start.
         */
        const rl = tagged({
          tag: 'awsRunCommitStoredImageBake',
          l,
        },);
        await startAwsDevToolsImageBake({
          region: choice.region,
          rl,
        },);
      }
      return machine;
    },
    createTemplate(): Promise<void> {
      // The machine starts fresh each run: AWS keeps no template between runs.
      return Promise.resolve();
    },
    async destroyMachine({ name, },): Promise<void> {
      await awsDestroy({ word: name, },);
    },
    fullNameOf(name: string,): string {
      return `${VM_PREFIX}${name}`;
    },
    isRecoverableCreateFailure(error: unknown,): boolean {
      return isRecoverableAwsRunCommitFailure(error,);
    },
    nameIsTaken(error: unknown,): boolean {
      return kindOfAwsRunCommitFailure(error,) === 'name-taken';
    },
    listTemplates(): Promise<readonly string[]> {
      // The machine starts fresh each run: no template stands to list.
      return Promise.resolve([],);
    },
    mayStillStandSentence(name: string,): string {
      return machineMayStillStandSentence({
        kind: 'aws',
        name,
      },);
    },
    async pullFile({
      guestPath,
      name,
    },): Promise<Buffer> {
      return await pullFileFromAwsMachine({
        guestPath,
        name,
      },);
    },
    async machineGoneAfterPull(name,): Promise<RunCommitMachineGoneReason | typeof MACHINE_STILL_STANDS> {
      try {
        return await awsMachineGoneReasonAfterPull(name,);
      }
      catch (error: unknown) {
        tagged({
          tag: 'awsRunCommitMachineGoneAfterPull',
          l,
        },)
          .debug(`could not ask Amazon whether ${name} still runs after a file pull failed: ${maskAwsText(caughtValueText(error,),)}`,);
        return MACHINE_STILL_STANDS;
      }
    },
    removeTemplate(): Promise<void> {
      // The machine starts fresh each run: AWS keeps no template between runs.
      return Promise.resolve();
    },
    async streamCommand({
      name,
      signal,
      words,
    },): Promise<number> {
      return await streamAwsCommand({
        name,
        ...((signal === undefined) ? {} : { signal, }),
        words,
      },);
    },
    async streamCommandOutcome({
      name,
      signal,
      words,
    },): Promise<GuestCommandOutcome> {
      /**
       Holder of the reason Amazon gave when the machine was gone.
       */
      const gone: { reason?: RunCommitMachineGoneReason; } = {};
      /**
       Exit status the streamed command reported.
       */
      const code = await streamAwsCommand({
        name,
        onMachineGone: function keepReason(reason,) {
          gone.reason = reason;
        },
        ...((signal === undefined) ? {} : { signal, }),
        words,
      },);
      // A gone machine or a broken connection already wrote its sentence and gave its status, so the run is lost and keeps no template.
      if (runCommitCommandWasLost(code,)) {
        return {
          code,
          detail: `the command stream ended with status ${String(code,)}`,
          kind: 'connection-lost',
          ...((gone.reason === undefined)
            ? ((code === RUN_COMMIT_MACHINE_GONE_EXIT_STATUS)
              ? { goneReason: { kind: 'unknown' as const, }, }
              : {})
            : { goneReason: gone.reason, }),
        };
      }
      return {
        code,
        kind: 'exited',
      };
    },
    validateName(name: string,): void {
      validateAwsName(name,);
    },
  };
}

/**
 One ordered AWS attempt of the core for a direct `--backend aws` run, with the
 caller's floors, needs and regions.

 @param create - create arguments from the run-commit command

 @returns the single AWS attempt

 @example
 ```ts
 const attempt = awsRunCommitAttempt({ vcpus: 4 });
 ```
 */
export function awsRunCommitAttempt(
  create: RunCommitAttempt['create'] = {},
): RunCommitAttempt {
  return {
    create,
    port: createAwsRunCommitPort(),
    provider: 'aws',
  };
}

//endregion Port
