/**
 Names the folders under the account's `vms` directory that no libvirt domain is
 behind, and the kept local `run-commit` templates `remove-template` can remove,
 without removing anything.

 @module
 */

import { listVms, } from '../../virsh.ts';
import {
  machineFolderNames,
  namesWithNoMachine,
} from '../../vm-folder.ts';
import {
  machineFolderLeftover,
  runCommitTemplateLeftover,
} from '../../leftover-removal.ts';
import type { Leftover, } from '../types.ts';
import {
  listLocalRunCommitTemplates,
  localRunCommitTemplateDisplay,
  localRunCommitTemplatesDir,
} from './run-commit-templates.ts';
import { localRunCommitTemplateUse, } from './run-commit-template-use.ts';

//region Folders with no machine

/**
 Names the folders under this host's `vms` directory that no libvirt machine is
 behind, and the kept local run-commit templates that no standing machine or
 live run uses, removing nothing.

 A folder no domain accounts for names a machine that was destroyed after its
 domain was lost, one whose create never finished, or one another backend or
 another program keeps; `mvm --backend libvirt destroy <name>` removes the
 remains of that name.
 A kept run-commit template is removed by `mvm --backend libvirt remove-template
 <name>`, which each line names, and a template still used by a standing machine
 or live run is left out so every printed command works.

 @returns the leftover entries, folders first then removable templates in sorted order

 @example
 ```ts
 const left = await leftovers();
 ```
 */
export async function leftovers(): Promise<readonly Leftover[]> {
  /**
   Machines libvirt defines now.
   */
  const machines = await listVms();
  /**
   Folders under the account's vms directory that no domain is behind.
   */
  const folders = namesWithNoMachine({
    folders: await machineFolderNames(),
    machines,
  },);
  /**
   Folder holding this account's local run-commit templates.
   */
  const dir = localRunCommitTemplatesDir();
  /**
   Kept local templates remove-template would remove, omitting those a machine
   or live run still uses, so every printed command works.
   */
  const templates = (await Promise.all((await listLocalRunCommitTemplates({ dir, },)).map(
    async function nameWhenRemovable(name,) {
      /**
       What still uses this template and which backing links are stale.
       */
      const use = await localRunCommitTemplateUse({
        dir,
        machines,
        templateName: name,
      },);
      if (use.disksUnreadable || (use.existingMachines
        .length
        > 0)
        || (use.makingMachines
          .length
          > 0)
        || use.liveRunLockHeld) {
        return undefined;
      }
      return name;
    },
  ),)).filter(function isName(name,): name is string {
    return name !== undefined;
  },);
  return [
    ...folders.map(function folderEntry(name,) {
      return machineFolderLeftover({
        backend: 'libvirt',
        name,
      },);
    },),
    ...templates.map(function templateEntry(name,) {
      return runCommitTemplateLeftover({
        backend: 'libvirt',
        display: localRunCommitTemplateDisplay({
          dir,
          name,
        },),
        name,
      },);
    },),
  ];
}

//endregion Folders with no machine
