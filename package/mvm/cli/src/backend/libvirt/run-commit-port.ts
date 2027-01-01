/**
 The local libvirt port of the provider-neutral `run-commit` core: a guest made
 from the worktree's qcow2 template under `~/.local/share/mvm/run-commit/` (or
 from the Ubuntu base template on the first run), the guest script run through
 the QEMU guest agent, results pulled through the local file route, the template
 replaced atomically while the host lock is held, and the ephemeral machine
 destroyed.

 @module
 */

import { join, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  validateName,
  VMS_DIR,
} from '../../config.ts';
import { create as createLocalMachine, } from '../../create.ts';
import { destroy as destroyLocalMachine, } from '../../destroy.ts';
import { exec as execLocal, } from '../../exec.ts';
import { pullFile as pullLocalFile, } from '../../file-transfer.ts';
import { machineMayStillStandSentence, } from '../../machine-may-still-stand.ts';
import {
  readVmMeta,
  type FileTransferRoute,
} from '../../meta.ts';
import { qemuImg as runQemuImg, } from '../../qemu-img.ts';
import { machineDiskPath, } from '../../vm-folder.ts';
import { GuestDidNotShutDownError, } from '../../wait-for-a-guest-to-shut-down.ts';
import { writeCacheFileIntoPlace, } from '../../write-cache-file-into-place.ts';
import { isLocalCapacityFailure, } from '../local-capacity-failure.ts';
import { RUN_COMMIT_FETCH_BOUNDS, } from '../run-commit/commit-fetch-retry.ts';
import type { RunCommitPort, } from '../run-commit/port.ts';
import type {
  Backend,
  CreatedMachine,
} from '../types.ts';
import { streamLocalRunCommitCommand, } from './run-commit-command-stream.ts';
import { pullLocalRunCommitFile, } from './run-commit-pull-file.ts';
import { stopRunCommitMachine, } from './run-commit-stop-machine.ts';
import {
  listLocalRunCommitTemplates,
  localRunCommitTemplatePath,
  localRunCommitTemplatesDir,
  removeLocalRunCommitBackingLink,
  removeLocalRunCommitBackingLinks,
  removeLocalRunCommitTemplate,
  removeLocalRunCommitTemplateParts,
} from './run-commit-templates.ts';
import { localRunCommitTemplateUse, } from './run-commit-template-use.ts';
import { keptTemplateSizeCheck, } from './run-commit-template-size.ts';
import { prepareBackingTemplate, } from './run-commit-backing-template.ts';

//region Constants

/**
 Image whose guest configuration the local `run-commit` guest uses, and whose
 baked template the first run's worktree template is made from.
 */
const LOCAL_RUN_COMMIT_IMAGE = 'ubuntu';

//endregion Constants

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Types

/**
 The local backend operations the port reaches, so a test can hand it the four
 and no machine is made.
 */
export type LibvirtRunCommitOperations = Pick<
  Backend,
  'create' | 'destroy' | 'exec' | 'pullFile'
  >;

/**
 What one port instance can be given in place of this host's own operations.
 */
export type LibvirtRunCommitPortOptions = {
  readonly operations?: LibvirtRunCommitOperations;
  readonly templatesDirectory?: string;
  readonly diskPathOf?: (name: string,) => string;
  readonly stopMachine?: (input: {
    readonly name: string;
    readonly signal?: AbortSignal;
  },) => Promise<void>;
  readonly fileTransferRouteFor?: (name: string,) => Promise<FileTransferRoute>;
  readonly qemuImg?: (args: readonly string[]) => Promise<string>;
};

/**
 What the port remembers of one machine it created, until its destroy ends it.
 */
type LocalRunCommitMachine = {
  readonly diskPath: string;
};

//endregion Types

//region Defaults

/**
 The four local backend operations, taken from the package's own functions.
 */
const DEFAULT_OPERATIONS: LibvirtRunCommitOperations = {
  create: createLocalMachine,
  destroy: destroyLocalMachine,
  exec: execLocal,
  pullFile: pullLocalFile,
};

/**
 The disk path of one local machine under the account's `vms` folder.

 @param name - machine name without mvm's prefix

 @returns absolute disk path
 */
function diskPathOfDefault(name: string,): string {
  return machineDiskPath({ name, },);
}

/**
 Reads which route a created machine's files move through.

 @param name - machine name without mvm's prefix

 @returns the route its create recorded
 */
async function defaultFileTransferRouteFor(name: string,): Promise<FileTransferRoute> {
  /**
   Machine metadata the create wrote.
   */
  const meta = await readVmMeta(join(
    VMS_DIR,
    name,
  ),);
  return meta.fileTransfer ?? 'virtiofs';
}

/**
 Runs qemu-img with the given arguments.

 @param args - qemu-img arguments

 @returns the command's trimmed output
 */
async function defaultQemuImg(args: readonly string[],): Promise<string> {
  return await runQemuImg({ args, },);
}

//endregion Defaults

//region Port

/**
 Builds one local `libvirt` port with its own map of the machines it created.

 @param diskPathOf - reads the disk path of one machine, defaulting to the account's vms folder

 @param fileTransferRouteFor - reads the file route one machine recorded

 @param operations - local create, exec, pull and destroy operations

 @param qemuImg - runs qemu-img for the template conversion

 @param stopMachine - stops one guest gracefully before its disk is converted

 @param templatesDirectory - folder holding the worktree templates

 @returns the port

 @example
 ```ts
 const port = createLibvirtRunCommitPort();
 ```
 */
export function createLibvirtRunCommitPort({
  diskPathOf = diskPathOfDefault,
  fileTransferRouteFor = defaultFileTransferRouteFor,
  operations = DEFAULT_OPERATIONS,
  qemuImg = defaultQemuImg,
  stopMachine = stopRunCommitMachine,
  templatesDirectory = localRunCommitTemplatesDir(),
}: LibvirtRunCommitPortOptions = {},): RunCommitPort {
  /**
   Logger scoped to this port's operations.
   */
  const rl = tagged({
    tag: 'libvirtRunCommit',
    l,
  },);
  /**
   Machines this port created, by unprefixed machine name.
   */
  const machines = new Map<string, LocalRunCommitMachine>();
  return {
    checkoutFetchLowSpeedLimitBytesPerSecond: RUN_COMMIT_FETCH_BOUNDS.localLowSpeedLimitBytesPerSecond,
    runsCommandsAsRoot: true,
    async createMachine(request,): Promise<CreatedMachine> {
      rl.debug(`creating local run-commit machine ${request.name}`,);
      /**
       Backing links this template kept from machines that no longer stand and
       that no live run is making, removed before this run makes its own.
       */
      const templateUse = await localRunCommitTemplateUse({
        dir: templatesDirectory,
        templateName: request.templateName,
      },);
      for (const link of templateUse.staleLinks) {
        // oxlint-disable-next-line no-await-in-loop -- one stale backing link at a time
        await removeLocalRunCommitBackingLink({
          dir: templatesDirectory,
          machineName: link.machineName,
          templateName: request.templateName,
        },);
      }
      /**
       Whether the kept template is at least as large as the disk asked for.
       */
      const sizeCheck = request.templatePresent
        ? await keptTemplateSizeCheck({
          ...((request.diskGiB === undefined) ? {} : { diskGiB: request.diskGiB, }),
          templateName: request.templateName,
          templatesDirectory,
        },)
        : {
          fits: true,
          note: '',
        };
      if (sizeCheck.note !== '')
        rl.info(sizeCheck.note,);
      /**
       Backing link prepared for a run whose template already exists.
       */
      const backing = sizeCheck.fits
        ? await prepareBackingTemplate({
          request,
          templatesDirectory,
        },)
        : {};
      try {
        /**
         What the local create answered.
         */
        const created = await operations.create({
          ...((backing.backingTemplatePath === undefined) ? {} : { backingTemplatePath: backing.backingTemplatePath, }),
          ...((request.diskGiB === undefined) ? {} : { diskGiB: request.diskGiB, }),
          image: LOCAL_RUN_COMMIT_IMAGE,
          ...(request.memoryGiB === undefined ? {} : { memoryGiB: request.memoryGiB, }),
          name: request.name,
          ...(request.vcpus === undefined ? {} : { vcpus: request.vcpus, }),
        },);
        machines.set(
          request.name,
          { diskPath: diskPathOf(request.name,), },
        );
        return sizeCheck.fits ? created : {
          ...created,
          templatePresent: false,
        };
      }
      catch (error: unknown) {
        if (backing.linkPath !== undefined) {
          await removeLocalRunCommitBackingLinks({
            dir: templatesDirectory,
            machineName: request.name,
          },);
        }
        throw error;
      }
    },
    async createTemplate({
      machineName,
      signal,
      templateName,
      templatePresent,
    },): Promise<void> {
      /**
       State this run's create recorded.
       */
      const state = machines.get(machineName,);
      if (state === undefined) {
        throw new Error(
          `no local run-commit machine named ${machineName} was recorded, so its disk cannot be saved as the template ${templateName}`,
        );
      }
      rl.info(`saving the local run-commit template ${templateName} from the disk of ${machineName}`,);
      try {
        await stopMachine({
          name: machineName,
          ...((signal === undefined) ? {} : { signal, }),
        },);
      }
      catch (error: unknown) {
        if (!(error instanceof GuestDidNotShutDownError))
          throw error;

        throw new Error(
          `${error.message}. This run's disk is not saved as the template; the next run starts from ${
            templatePresent ? 'the old template' : 'the base image, as this one did'
          }.`,
          { cause: error, },
        );
      }
      /**
       Path the template is published under.
       */
      const templatePath = localRunCommitTemplatePath({
        dir: templatesDirectory,
        templateName,
      },);
      await removeLocalRunCommitTemplateParts({
        dir: templatesDirectory,
        templateName,
      },);
      await writeCacheFileIntoPlace({
        destPath: templatePath,
        replace: true,
        write: async function convertDisk(temporaryPath,) {
          await qemuImg([
            'convert',
            '-O',
            'qcow2',
            state.diskPath,
            temporaryPath,
          ],);
        },
      },);
    },
    async destroyMachine({ name, },): Promise<void> {
      await operations.destroy({ word: name, },);
      await removeLocalRunCommitBackingLinks({
        dir: templatesDirectory,
        machineName: name,
      },);
      machines.delete(name,);
    },
    fullNameOf(name: string,): string {
      return name;
    },
    isRecoverableCreateFailure(error: unknown,): boolean {
      return isLocalCapacityFailure(error,);
    },
    kind: 'libvirt',
    keptTemplateLifetimeOf(templateName,): string {
      return `remove it with \`mvm --backend libvirt remove-template ${templateName}\``;
    },
    async listTemplates(): Promise<readonly string[]> {
      return await listLocalRunCommitTemplates({ dir: templatesDirectory, },);
    },
    mayStillStandSentence(name: string,): string {
      return machineMayStillStandSentence({
        kind: 'libvirt',
        name,
      },);
    },
    async pullFile({
      guestPath,
      name,
    },): Promise<Buffer> {
      return await pullLocalRunCommitFile({
        fileTransferRouteFor,
        guestPath,
        name,
        operations,
      },);
    },
    async removeTemplate({ templateName, },): Promise<void> {
      await removeLocalRunCommitTemplate({
        dir: templatesDirectory,
        templateName,
      },);
    },
    async streamCommand({
      name,
      signal,
      words,
    },): Promise<number> {
      return await streamLocalRunCommitCommand({
        execute: operations.exec,
        name,
        ...(signal === undefined ? {} : { signal, }),
        words,
      },);
    },
    templateIsReplacedAtomically: true,
    validateName(name: string,): void {
      validateName(name,);
    },
  };
}

//endregion Port
