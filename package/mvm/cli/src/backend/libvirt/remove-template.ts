/**
 Removing one kept local `run-commit` template, after proving the name is a
 template this tool wrote and that no machine still uses it.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { validateName, } from '../../config.ts';
import {
  DISKS_UNREADABLE,
  machinesBackedBy,
} from '../../machine-disks-and-their-backing-files.ts';
import { pathExists, } from '../../path-exists.ts';
import { listVms, } from '../../virsh.ts';
import { machineFolder, } from '../../vm-folder.ts';
import {
  listLocalRunCommitTemplates,
  localRunCommitBackingMachineNames,
  localRunCommitTemplatePath,
  localRunCommitTemplatesDir,
  removeLocalRunCommitTemplate,
} from './run-commit-templates.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 Removes one kept local `run-commit` template that no machine uses.

 @param name - template name in the local templates folder

 @throws Error when the name is not a kept template this tool wrote, when a
 machine's disk still names it as its backing file, when a template a machine may
 use cannot be checked, or when removing it leaves the file behind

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
   Machines whose disks name this template as their backing file.
   */
  const holders = await machinesBackedBy(templatePath,);
  if (holders === DISKS_UNREADABLE) {
    throw new Error(
      `the run-commit template ${name} was not removed: a disk under the machines folder could not be read, so mvm cannot prove no machine uses it`,
    );
  }
  /**
   Machine names that still have hidden backing links to this template.
   */
  const linkedMachines = await localRunCommitBackingMachineNames({
    dir,
    templateName: name,
  },);
  /**
   Every machine that still uses the template, sorted and unique.
   */
  const users = [...new Set([
    ...holders,
    ...linkedMachines,
  ],)].toSorted();
  if (users.length > 0) {
    throw new Error(
      `the run-commit template ${name} is still used by machine(s) ${users.join(', ')}: their disks or backing links name it, so nothing was removed; end those machines with \`mvm --backend libvirt destroy <name>\` first`,
    );
  }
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
