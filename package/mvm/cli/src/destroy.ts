import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  listLocalRunCommitTemplates,
  localRunCommitTemplateDisplay,
  localRunCommitTemplateLines,
  localRunCommitTemplatesDir,
} from './backend/libvirt/run-commit-templates.ts';
import type {
  DestroyTarget,
  Leftover,
} from './backend/types.ts';
import {
  LIBVIRT_URI,
  validateName,
  VM_PREFIX,
} from './config.ts';
import {
  DestructionUnknownError,
  FolderLeftError,
  type FailedStep,
  StopFailedError,
  StorageLeftError,
  UndefineFailedError,
} from './destroy-errors.ts';
import {
  domainPresence,
  STATE_UNKNOWN_TO_LIBVIRT,
} from './guest-exec-status.ts';
import {
  machineFolderLeftover,
  runCommitTemplateLeftover,
} from './leftover-removal.ts';
import { pathExists, } from './path-exists.ts';
import {
  destroyVmAnswer,
  DOMAIN_STOPPED_STATES,
  listVms,
  type VirshAnswer,
  virshAnswer,
} from './virsh.ts';
import {
  machineDiskPath,
  machineFolder,
  machineFolderNames,
  namesWithNoMachine,
  removeMachineFolder,
} from './vm-folder.ts';

/**
 Logger root for mvm after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region One machine

/**
 Reads the machines libvirt lists after a failed undefine, which says whether the
 definition still stands.

 The listing is what decides whether the folder may go: a definition pointing at a
 removed disk is worse than a folder left behind. A listing that cannot be read
 leaves that unknown, which is a sentence of its own rather than a guess.

 @param diskPath - path of the disk this host made for the machine, named in a failure

 @param folder - path of the machine's folder, named in a failure

 @param name - VM name without the mvm- prefix

 @param step - the failed undefine, quoted in a failure

 @returns the machine names libvirt lists

 @throws {@link DestructionUnknownError} when the listing itself failed

 @example
 ```ts
 const names = await definitionsAfterFailedUndefine({ diskPath, folder, name: 'dev-01', step });
 ```
 */
async function definitionsAfterFailedUndefine({
  diskPath,
  folder,
  name,
  step,
}: {
  readonly diskPath: string;
  readonly folder: string;
  readonly name: string;
  readonly step: FailedStep;
},): Promise<readonly string[]> {
  try {
    return await listVms();
  }
  catch (listingFailure) {
    throw new DestructionUnknownError({
      diskPath,
      folder,
      listingFailure,
      name,
      undefine: step,
    },);
  }
}

/**
 Removes a machine's libvirt definition, if libvirt has one, and reports whether
 it had one.

 The stop and the `undefine` are the two calls this command sent before this
 round, so a machine that is defined takes no call it did not take then.
 Whether libvirt had a definition is decided by what those two answered,
 and the listing is asked only where the `undefine` failed,
 because that is the one answer a failure cannot settle:
 libvirt's own words for "no such domain" are quoted differently by each version,
 and a machine this call's `undefine` lost a race over is gone just as a machine
 libvirt never defined is.
 A machine libvirt still defines after the failed `undefine` refuses to go,
 because removing the disk its definition points at leaves a definition pointing
 at nothing.

 @param name - VM name without the mvm- prefix

 @param rl - tagged logger the steps are reported through

 @returns whether libvirt had a definition to remove, and the undefine whose
 storage removal failed when the definition went anyway

 @throws {@link StopFailedError} when the force-stop failed and libvirt still reports the domain up

 @throws {@link UndefineFailedError} when libvirt still defines the machine after the undefine

 @throws {@link DestructionUnknownError} when the undefine failed and the listing that would say whether the definition stands failed too

 @example
 ```ts
 await undefineIfDefined({ name: 'dev-01', rl });
 ```
 */
async function undefineIfDefined({
  name,
  rl,
}: {
  readonly name: string;
  readonly rl: {
    readonly debug: (message: string,) => void;
    readonly info: (message: string,) => void;
  };
},): Promise<{
  readonly defined: boolean;
  readonly storageLeft?: FailedStep;
}> {
  /**
   Folder holding everything this host kept for the machine, named in a failure.
   */
  const folder = machineFolder({ name, },);
  /**
   Disk this host made for the machine, which a definition points at.
   */
  const diskPath = machineDiskPath({ name, },);
  /**
   What the two calls proved about libvirt's definition of this machine.
   */
  const found: {
    defined: boolean;
    stopFailed?: FailedStep;
    storageLeft?: FailedStep;
  } = { defined: false, };

  /**
   Everything the force-stop answered.
   */
  const stop = await destroyVmAnswer({ name, },);
  if (stop.failure === undefined)
    found.defined = true;
  else {
    /**
     The failed force-stop, quoted in whichever message ends this destroy.
     */
    found.stopFailed = {
      commandLine: stop.commandLine,
      failure: stop.failure,
    };
    rl.debug(`the force-stop of ${name} failed, so mvm asked libvirt for the domain's state`,);
    /**
     What libvirt reports about the machine now, which says whether it is still up.
     */
    const reported = await domainPresence(`${VM_PREFIX}${name}`,);
    /**
     Whether libvirt answered with a state at all, which a domain it does not define prevents.
     */
    const known = reported.state !== STATE_UNKNOWN_TO_LIBVIRT;
    if (known && (!DOMAIN_STOPPED_STATES.has(reported.state,))) {
      throw new StopFailedError({
        diskPath,
        folder,
        name,
        state: reported.state,
        step: found.stopFailed,
      },);
    }
    // A domain libvirt reports as stopped, or does not report at all, leaves the
    // undefine below to settle whether anything of the machine stands.
    found.defined = known;
  }

  /**
   Everything the undefine answered.
   */
  const undefine = await virshAnswer({ args: [
    'undefine',
    `${VM_PREFIX}${name}`,
    '--remove-all-storage',
  ], },);
  if (undefine.failure === undefined)
    found.defined = true;
  else {
    /**
     The failed undefine, quoted in whichever message ends this destroy.
     */
    const step: FailedStep = {
      commandLine: undefine.commandLine,
      failure: undefine.failure,
    };
    /**
     The machines libvirt still defines, asked only because the undefine failed.
     */
    const stillDefined = await definitionsAfterFailedUndefine({
      diskPath,
      folder,
      name,
      step,
    },);
    if (stillDefined.includes(name,)) {
      throw new UndefineFailedError({
        diskPath,
        folder,
        name,
        step,
        ...((found.stopFailed === undefined) ? {} : { stop: found.stopFailed, }),
      },);
    }
    if (found.defined) {
      // The definition stood when this destroy began and is gone now, so this very
      // undefine dropped it and the storage removal is the part that failed.
      rl.debug(`libvirt dropped the definition of ${name} and reported a failure removing its storage`,);
      found.storageLeft = step;
    }
    else {
      // No definition stood before the undefine either, which is the machine a
      // create left behind before it defined one.
      rl.debug(`libvirt defines no machine named ${name}, so its undefine had nothing to remove`,);
    }
  }

  if (!found.defined)
    rl.info(`libvirt defines no machine named ${name}`,);
  return found;
}

/**
 Destroys a single VM by force-stopping it, removing its libvirt definition, and
 deleting everything this host kept for it.

 A machine no longer defined by libvirt is not a reason to stop: the folder it
 left is what an interrupted create, a failed clone, or an earlier `destroy` that
 could not undefine leaves behind, and a destroy is the command that ends a
 machine's remains on this host. Only a name that is neither defined nor on disk
 is refused, so a mistyped name still says so.

 @param name - VM name without the mvm- prefix

 @param rl - Tagged logger for status messages

 @throws Error when the name is neither defined by libvirt nor present on disk,
 or when libvirt still defines the machine after the undefine

 @throws {@link StopFailedError} when the force-stop failed and libvirt still reports the domain up

 @throws {@link UndefineFailedError} when libvirt still defines the machine after the undefine

 @throws {@link DestructionUnknownError} when the undefine and the listing after it both failed

 @throws {@link StorageLeftError} when the definition went but libvirt reported that the storage removal failed

 @throws {@link FolderLeftError} when everything libvirt held of the machine is gone and its folder is still there

 @example
 ```ts
 await destroyOne({ name: 'dev-01', rl: logger });
 ```
 */
async function destroyOne(
  {
    name,
    rl,
  }: {
    readonly name: string;
    readonly rl: {
      readonly debug: (msg: string,) => void;
      readonly info: (msg: string,) => void;
    };
  },
): Promise<void> {
  rl.info(`destroying VM ${name}`,);

  /**
   Whether anything this host kept for the machine is on disk.
   */
  const folder = machineFolder({ name, },);
  /**
   Whether the folder stands, which a destroy of a defined machine settles below.
   */
  const heldOnDisk = await pathExists(folder,);

  /**
   Whether libvirt had a definition to remove, and the undefine whose storage
   removal failed when the definition went anyway.
   */
  const wasDefined = await undefineIfDefined({
    name,
    rl,
  },);

  if ((!wasDefined.defined) && (!heldOnDisk)) {
    throw new Error(
      `no VM named ${name}: libvirt defines none, and ${folder} does not exist`,
    );
  }

  try {
    await removeMachineFolder({
      name,
      rl,
    },);
  }
  catch (error) {
    if (!(Error.isError(error,)))
      throw error;

    throw new FolderLeftError({
      cause: error,
      folder,
      name,
      ...((wasDefined.storageLeft === undefined) ? {} : { storageLeft: wasDefined.storageLeft, }),
    },);
  }

  if (wasDefined.storageLeft !== undefined) {
    throw new StorageLeftError({
      diskPath: machineDiskPath({ name, },),
      folder,
      name,
      step: wasDefined.storageLeft,
    },);
  }

  rl.info(`VM ${name} destroyed`,);
}

//endregion One machine

//region Every machine

/**
 Destroys a VM by force-stopping it, removing its libvirt definition,
 and deleting all associated storage and metadata.

 The word is a name and nothing else: a libvirt machine is this host's own domain,
 which this backend knows by the name it was created with, so the identifier
 reading is refused and says so rather than ending a machine whose name happens to
 look like one.

 @param by - which reading of the word the caller asked for, absent when it named
 none

 @param word - the machine's name without the mvm- prefix

 @throws Error when the identifier reading was asked for, which this backend cannot
 honour

 @throws Error when the VM cannot be undefined (e.g. does not exist)

 @example
 ```ts
 await destroy({ word: 'dev-01' });
 ```
 */
export async function destroy({
  by,
  word,
}: DestroyTarget,): Promise<void> {
  if (by === 'id') {
    throw new Error(
      `the libvirt backend has no provider identifier for its machines: each is this host's own libvirt domain, which mvm knows by the name it was created with, so --by id has nothing to look one up by. Name the machine instead, as mvm --backend libvirt destroy <name>, and list the names with mvm --backend libvirt list.`,
    );
  }
  validateName(word,);
  /**
   Kept local run-commit templates now, so a template name is answered as a
   template instead of as a missing machine, unless a machine of that name stands.
   */
  const templates = await listLocalRunCommitTemplates({ dir: localRunCommitTemplatesDir(), },);
  if (templates.includes(word,)
    && (!(await listVms()).includes(word,))
    && (!(await pathExists(machineFolder({ name: word, },))))) {
    throw new Error(
      `the name ${word} is a kept local run-commit template, not a machine: remove it with \`mvm --backend libvirt remove-template ${word}\``,
    );
  }
  /**
   Tagged logger so destroy entries are scoped to {@link destroy} in the output.
   */
  const rl = tagged({
    tag: destroy.name,
    l,
  },);
  await destroyOne({
    name: word,
    rl,
  },);
}

/**
 Destroys all managed VMs.
 
 The listing decides what is destroyed, so a folder whose machine libvirt no
 longer defines is not touched here: it names no machine this backend knows, and
 `mvm --backend libvirt leftovers` is the command that names those for a person to
 read.

 @throws Error when any VM cannot be destroyed
 
 @example
 ```ts
 await destroyAll();
 ```
 */
export async function destroyAll(): Promise<void> {
  /**
   Tagged logger so bulk-destroy entries are scoped to {@link destroyAll} in the output.
   */
  const rl = tagged({
    tag: destroyAll.name,
    l,
  },);
  /**
   Current set of managed VM names enumerated before any destruction runs.
   */
  const vms = await listVms();
  /**
   Kept local `run-commit` templates, which are a warm cache and not machines.
   */
  const keptTemplates = await localRunCommitTemplateLines({ dir: localRunCommitTemplatesDir(), },);

  if (vms.length
    === 0) {
    rl.info('no VMs to destroy',);
    for (const line of keptTemplates)
      rl.info(`keeping ${line}`,);
    return;
  }

  rl.info(`destroying all ${String(vms.length,)} VMs`,);
  /**
   Sentences naming each refused name and why it was left, in listing order.
   */
  const refused: string[] = [];
  // Destroy sequentially to avoid overwhelming libvirt with concurrent operations
  for (const name of vms) {
    try {
      validateName(name,);
    }
    catch (error) {
      /**
       The validator's own explanation of why this name is refused.
       */
      const reason = caughtValueText(error,);
      /**
       Sentence naming the machine left and the action a person can take.
       */
      const sentence = `leaving the machine libvirt lists as ${VM_PREFIX}${name} alone: ${reason}; it was not stopped or undefined, and its folder was not touched. Inspect it with \`virsh --connect ${LIBVIRT_URI} list --all\` and rename or remove it there, because mvm destroy refuses a name that is not letters, digits, hyphens or underscores starting with a letter or digit.`;
      rl.info(sentence,);
      refused.push(sentence,);
      continue;
    }
    // oxlint-disable-next-line no-await-in-loop -- intentionally sequential to avoid libvirt contention
    await destroyOne({
      name,
      rl,
    },);
  }
  for (const line of keptTemplates)
    rl.info(`keeping ${line}`,);
  if (refused.length
    > 0) {
    throw new Error(refused.join(' ',),);
  }
}

//region Folders with no machine

/**
 Names the folders under the account's `vms` directory that no libvirt domain is
 behind, and the kept local `run-commit` templates, without removing either.

 A folder no domain accounts for names a machine that was destroyed after its
 domain was lost, one whose create never finished, or one another backend or
 another program keeps; `mvm destroy <name>` removes the remains of that name.
 A kept run-commit template is removed by `mvm --backend libvirt remove-template
 <name>`, which each line names.

 @returns the leftover entries, folders first then templates in sorted order

 @example
 ```ts
 const leftovers = await leftovers();
 ```
 */
export async function leftovers(): Promise<readonly Leftover[]> {
  /**
   Folders under the account's vms directory that no domain is behind.
   */
  const folders = namesWithNoMachine({
    folders: await machineFolderNames(),
    machines: await listVms(),
  },);
  /**
   Folder holding this account's local run-commit templates.
   */
  const dir = localRunCommitTemplatesDir();
  return [
    ...folders.map(function folderEntry(name,) {
      return machineFolderLeftover({
        backend: 'libvirt',
        name,
      },);
    },),
    ...(await listLocalRunCommitTemplates({ dir, },)).map(function templateEntry(name,) {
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
