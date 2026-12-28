/**
 Removing one kept local `run-commit` template, after proving the name is a
 template this tool wrote and that no machine still uses it.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { validateName, } from '../../config.ts';
import { pathExists, } from '../../path-exists.ts';
import { listVms, } from '../../virsh.ts';
import { machineFolder, } from '../../vm-folder.ts';
import {
  acquireRunCommitLock,
  RunCommitMachineBusyError,
  type RunCommitMachineLock,
} from '../run-commit/run-commit-lock.ts';
import {
  listLocalRunCommitTemplates,
  localRunCommitTemplatePath,
  localRunCommitTemplatesDir,
  removeLocalRunCommitBackingLink,
  removeLocalRunCommitTemplate,
} from './run-commit-templates.ts';
import { localRunCommitTemplateUse, } from './run-commit-template-use.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 The refusal naming every machine or live run that still uses one template, with
 a command that works for each case.

 @param name - template name

 @param existingMachines - machines that stand and use the template

 @param makingMachines - machines a live run is still making

 @param liveRunLockHeld - whether a live run holds the template's lock

 @returns the refusal sentence

 @example
 ```ts
 localRunCommitTemplateInUseMessage({ existingMachines: ['wt-e1a2b3c4'], liveRunLockHeld: false, makingMachines: [], name: 'wt-a' });
 ```
 */
function localRunCommitTemplateInUseMessage({
  existingMachines,
  liveRunLockHeld,
  makingMachines,
  name,
}: {
  readonly existingMachines: readonly string[];
  readonly liveRunLockHeld: boolean;
  readonly makingMachines: readonly string[];
  readonly name: string;
},): string {
  /**
   Commands that end the standing machines using the template, one each.
   */
  const destroyCommands = existingMachines
    .map(function destroyCommandOf(machineName,) {
      return `\`mvm --backend libvirt destroy ${machineName}\``;
    },)
    .join(', ',);
  /**
   Command that removes the template once the live run has finished.
   */
  const removeCommand = `\`mvm --backend libvirt remove-template ${name}\``;
  return [
    ...((existingMachines.length === 0)
      ? []
      : [`still used by machine(s) ${existingMachines.join(', ',)}: their disks or backing links name it, so end them with ${destroyCommands} first`]),
    ...((makingMachines.length === 0)
      ? []
      : [`still used by a live run-commit making machine(s) ${makingMachines.join(', ',)}: its process still runs and its backing link names the template, so wait for it to finish, then run ${removeCommand}`]),
    ...((!liveRunLockHeld)
      ? []
      : [`still used by a live run-commit holding its lock, so wait for it to finish, then run ${removeCommand}`]),
  ].join('; ',);
}

/**
 Acquires the template's run-commit lock while it is removed, refusing with the
 wait command when a live run holds it.

 @param name - template name to lock

 @returns the held lock

 @throws Error when a live run holds the lock, naming the command that works after it

 @example
 ```ts
 const lock = await acquireTemplateRemovalLock({ name: 'wt-a' });
 ```
 */
async function acquireTemplateRemovalLock({ name, }: {
  readonly name: string;
},): Promise<RunCommitMachineLock> {
  try {
    return await acquireRunCommitLock({ name, },);
  }
  catch (error: unknown) {
    if (error instanceof RunCommitMachineBusyError) {
      throw new Error(
        `the run-commit template ${name} is ${
          localRunCommitTemplateInUseMessage({
            existingMachines: [],
            liveRunLockHeld: true,
            makingMachines: [],
            name,
          },)
        }; nothing was removed`,
        { cause: error, },
      );
    }
    throw error;
  }
}

/**
 Removes one kept local `run-commit` template that no machine or live run uses,
 first removing the hidden backing links of machines that do not stand and that
 no live run is making.

 @param name - template name in the local templates folder

 @throws Error when the name is not a kept template this tool wrote, when a
 machine's disk still names it as its backing file, when a live run still uses
 it, when a template a machine may use cannot be checked, or when removing it
 leaves the file behind

 @example
 ```ts
 await removeLibvirtRunCommitTemplate({ name: 'wt-0123456789ab' });
 ```
 */
export async function removeLibvirtRunCommitTemplate({
  name,
}: {
  readonly name: string;
},): Promise<void> {
  validateName(name,);
  /**
   Logger scoped to this removal.
   */
  const rl = tagged({
    tag: removeLibvirtRunCommitTemplate.name,
    l,
  },);
  /**
   Folder holding this account's local run-commit templates.
   */
  const dir = localRunCommitTemplatesDir();
  /**
   Templates this host keeps now.
   */
  const templates = await listLocalRunCommitTemplates({ dir, },);
  if (!templates.includes(name,)) {
    /**
     Machines libvirt defines now.
     */
    const machines = await listVms();
    if (machines.includes(name,) || (await pathExists(machineFolder({ name, },),))) {
      throw new Error(
        `no kept run-commit template named ${name} exists in ${dir}: ${name} is a machine on this host, not a kept run-commit template, so nothing was removed; end that machine with \`mvm --backend libvirt destroy ${name}\``,
      );
    }
    throw new Error(
      `no kept run-commit template named ${name} exists in ${dir}, the folder mvm writes run-commit templates to; nothing was removed`,
    );
  }
  /**
   Absolute path of the template file.
   */
  const templatePath = localRunCommitTemplatePath({
    dir,
    templateName: name,
  },);
  /**
   Machines libvirt defines now.
   */
  const machines = await listVms();
  /**
   What still uses this template and which backing links are stale.
   */
  const use = await localRunCommitTemplateUse({
    dir,
    machines,
    templateName: name,
  },);
  if (use.disksUnreadable) {
    throw new Error(
      `the run-commit template ${name} was not removed: a disk under the machines folder could not be read, so mvm cannot prove no machine uses it`,
    );
  }
  for (const link of use.staleLinks) {
    // oxlint-disable-next-line no-await-in-loop -- one stale backing link at a time
    await removeLocalRunCommitBackingLink({
      dir,
      machineName: link.machineName,
      templateName: name,
    },);
  }
  if ((use.existingMachines
    .length
    > 0) || (use.makingMachines
      .length
      > 0)
    || use.liveRunLockHeld) {
    throw new Error(
      `the run-commit template ${name} is ${
        localRunCommitTemplateInUseMessage({
          existingMachines: use.existingMachines,
          liveRunLockHeld: use.liveRunLockHeld,
          makingMachines: use.makingMachines,
          name,
        },)
      }; nothing was removed`,
    );
  }
  /**
   Lock held while the template goes, so no run starts using it meanwhile.
   */
  const held = await acquireTemplateRemovalLock({ name, },);
  /**
   Lock released when this removal ends.
   */
  await using _held = held;
  await removeLocalRunCommitTemplate({
    dir,
    templateName: name,
  },);
  if (await pathExists(templatePath,)) {
    throw new Error(
      `removing the local run-commit template ${name} left ${templatePath} behind`,
    );
  }
  rl.info(`removed the local run-commit template ${name} at ${templatePath}`,);
}
