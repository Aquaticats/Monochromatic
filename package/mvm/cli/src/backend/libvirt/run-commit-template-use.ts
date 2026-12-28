/**
 Which machines and live runs still use one local `run-commit` template: a
 machine that libvirt defines or whose folder stands, a machine whose run-owned
 provider record names a live process, and a live run holding the template's
 lock. A hidden backing link whose machine is neither standing nor named by a
 live run is stale: its name or age alone is no proof that anything uses it.

 @module
 */

import {
  DISKS_UNREADABLE,
  machinesBackedBy,
} from '../../machine-disks-and-their-backing-files.ts';
import { pathExists, } from '../../path-exists.ts';
import { machineFolder, } from '../../vm-folder.ts';
import {
  createProviderRecordStore,
  NO_PROVIDER_RECORD,
  type ProviderRecordStore,
} from '../provider-records.ts';
import { isRunCommitLockHeld, } from '../run-commit/run-commit-lock.ts';
import {
  localRunCommitBackingLinks,
  localRunCommitTemplatePath,
  localRunCommitTemplatesDir,
  removeLocalRunCommitBackingLinks,
  type LocalRunCommitBackingLink,
} from './run-commit-templates.ts';

//region Liveness

/**
 Whether a run-owned provider record names a living process for one machine.

 @param machineName - machine name without mvm's prefix

 @param records - provider record store, defaulting to this account's folder

 @returns whether a live libvirt run owns the machine's record

 @example
 ```ts
 const making = await localRunCommitMachineHasLivingRun({ machineName: 'wt-e1a2b3c4' });
 ```
 */
export async function localRunCommitMachineHasLivingRun({
  machineName,
  records = createProviderRecordStore(),
}: {
  readonly machineName: string;
  readonly records?: ProviderRecordStore;
},): Promise<boolean> {
  /**
   Record standing under this machine's name, when one stands.
   */
  const record = await records.read(machineName,);
  if (record === NO_PROVIDER_RECORD)
    return false;
  if ((record.owner !== 'run') || (record.provider !== 'libvirt'))
    return false;
  return await records.ownerIsAlive(record,);
}

/**
 Whether one machine still stands on this host: libvirt lists it, or its folder
 is on disk, which a create makes before it defines the domain.

 @param machineName - machine name without mvm's prefix

 @param machines - machine names libvirt lists now, when already read

 @returns whether the machine stands

 @example
 ```ts
 const stands = await localRunCommitMachineStands({ machineName: 'wt-e1a2b3c4', machines: [] });
 ```
 */
async function localRunCommitMachineStands({
  machineName,
  machines,
}: {
  readonly machineName: string;
  readonly machines?: readonly string[];
},): Promise<boolean> {
  if (machines?.includes(machineName) === true)
    return true;
  return await pathExists(machineFolder({ name: machineName, },),);
}

//endregion Liveness

//region Cleaning up

/**
 Removes every hidden backing link of one machine a sweep confirmed gone.

 @param machineName - machine name without mvm's prefix

 @example
 ```ts
 await removeLocalRunCommitBackingLinksOfGoneMachine({ machineName: 'wt-e1a2b3c4' });
 ```
 */
export async function removeLocalRunCommitBackingLinksOfGoneMachine({
  machineName,
}: {
  readonly machineName: string;
},): Promise<void> {
  await removeLocalRunCommitBackingLinks({
    dir: localRunCommitTemplatesDir(),
    machineName,
  },);
}

//endregion Cleaning up

//region Template use

/**
 What still uses one local `run-commit` template and which backing links are
 stale.

 @example
 ```ts
 const use = await localRunCommitTemplateUse({ dir, templateName: 'wt-a' });
 ```
 */
export type LocalRunCommitTemplateUse = {
  /**
   Whether a disk under the machines folder could not be read, so which
   machines name the template is unknown.
   */
  readonly disksUnreadable: boolean;
  /**
   Machine names that stand now and whose disks or links name the template.
   */
  readonly existingMachines: readonly string[];
  /**
   Machine names whose backing link stands while a live run owns their record.
   */
  readonly makingMachines: readonly string[];
  /**
   Whether a live process holds the template's run-commit lock.
   */
  readonly liveRunLockHeld: boolean;
  /**
   Hidden backing links whose machine does not stand and whose run is not live.
   */
  readonly staleLinks: readonly LocalRunCommitBackingLink[];
};

/**
 Classification of one hidden backing link of a template.
 */
type LocalRunCommitBackingLinkUse =
  | {
    readonly kind: 'existing';
    readonly machineName: string;
  }
    | {
      readonly kind: 'making';
      readonly machineName: string;
    }
    | {
      readonly kind: 'stale';
      readonly link: LocalRunCommitBackingLink;
      readonly machineName: string;
    };

/**
 Reads what still uses one local `run-commit` template: disks backed by it,
 hidden backing links whose machine stands or whose run-owned record has a live
 owner, and a live holder of the template's lock. Backing links that name no
 standing machine and no live owner are answered as stale.

 @param dir - folder holding templates

 @param templateName - worktree template name

 @param machines - machine names libvirt lists now, when already read

 @param records - provider record store, defaulting to this account's folder

 @param lockDirectory - folder holding run-commit locks, defaulting to this account's folder

 @returns the template's existing machines, live makers, lock state and stale links

 @example
 ```ts
 const use = await localRunCommitTemplateUse({ dir: '/data/run-commit', templateName: 'wt-a' });
 ```
 */
export async function localRunCommitTemplateUse({
  dir,
  lockDirectory,
  machines,
  records = createProviderRecordStore(),
  templateName,
}: {
  readonly dir: string;
  readonly lockDirectory?: string;
  readonly machines?: readonly string[];
  readonly records?: ProviderRecordStore;
  readonly templateName: string;
},): Promise<LocalRunCommitTemplateUse> {
  /**
   Absolute path of the template file.
   */
  const templatePath = localRunCommitTemplatePath({
    dir,
    templateName,
  },);
  /**
   Machines whose disks name this template as their backing file.
   */
  const holders = await machinesBackedBy(templatePath,);
  /**
   Standing machines whose disks name the template.
   */
  const holderNames = (holders === DISKS_UNREADABLE) ? [] : holders;
  /**
   Hidden backing links that name this template.
   */
  const links = await localRunCommitBackingLinks({
    dir,
    templateName,
  },);
  /**
   Classification of each backing link.
   */
  const inspected = await Promise.all(links.map(async function classify(
    link,
  ): Promise<LocalRunCommitBackingLinkUse> {
    if ((holderNames.includes(link.machineName,))
      || (await localRunCommitMachineStands({
        machineName: link.machineName,
        ...((machines === undefined) ? {} : { machines, }),
      },))) {
      return {
        kind: 'existing' as const,
        machineName: link.machineName,
      };
    }
    if (await localRunCommitMachineHasLivingRun({
      machineName: link.machineName,
      records,
    },)) {
      return {
        kind: 'making' as const,
        machineName: link.machineName,
      };
    }
    return {
      kind: 'stale' as const,
      link,
      machineName: link.machineName,
    };
  },),);
  /**
   Machines that stand and use the template, sorted and unique.
   */
  const existingMachines = [...new Set([
    ...holderNames,
    ...inspected.flatMap(function existingNameOf(entry,) {
      return (entry.kind === 'existing') ? [entry.machineName,] : [];
    },),
  ],)].toSorted();
  /**
   Machines a live run owns a backing link for while no definition or folder
   stands under their name, sorted.
   */
  const makingMachines = inspected.flatMap(function makingNameOf(entry,) {
    return (entry.kind === 'making') ? [entry.machineName,] : [];
  },)
    .toSorted();
  /**
   Backing links no standing machine and no live run owns.
   */
  const staleLinks = inspected.flatMap(function staleOf(entry,) {
    return (entry.kind === 'stale') ? [entry.link,] : [];
  },);
  /**
   Whether a live process holds the template's lock.
   */
  const liveRunLockHeld = await isRunCommitLockHeld({
    name: templateName,
    ...((lockDirectory === undefined) ? {} : { lockDirectory, }),
  },);
  return {
    disksUnreadable: holders === DISKS_UNREADABLE,
    existingMachines,
    liveRunLockHeld,
    makingMachines,
    staleLinks,
  };
}

//endregion Template use
