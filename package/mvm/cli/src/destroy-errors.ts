/**
 The sentences a `mvm destroy` says when it stops part-way, one for each step that
 can stop: the force-stop, the undefine, the listing asked after a failed undefine,
 and the removal of the machine's folder.

 Each sentence names the machine as the person typed it, the step that failed, what
 is certain and what is not, and what to type next. What libvirt or the operating
 system answered is quoted after those lines, under a label naming the call, so a
 reader diagnosing a storage or a permission failure still has it, while a first
 line holding only a command line says nothing about what is left.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import type { ReadonlyDeep, } from 'type-fest';

import { VM_PREFIX, } from './config.ts';
import type { CommandFailedError, } from './spawn-errors.ts';

//region What a failed step answered

/**
 A `virsh` call that failed, kept for the words it printed.

 The destroy reads both steps' answers itself instead of letting the first failure
 end the command, because a force-stop that fails and an undefine that fails leave
 different things standing, and the person needs to be told which.
 */
export type FailedStep = {
  /**
   Command line the answer came from, which the message quotes.
   */
  readonly commandLine: string;
  /**
   The failure itself, whose standard error the message quotes.
   */
  readonly failure: CommandFailedError;
};

/**
 Lines quoting what a failed `virsh` call answered, under a label naming the call.

 @param step - the failed call and the command line it ran

 @returns the label line and one line per line of the command's standard error

 @example
 ```ts
 commandAnswer({ commandLine: 'virsh ... destroy mvm-dev', failure });
 ```
 */
function commandAnswer(step: ReadonlyDeep<FailedStep>,): readonly string[] {
  /**
   The failure this step ended with, whose words the message quotes.
   */
  const { failure, } = step;
  /**
   How the command ended, in the words the shell reports.
   */
  const ended = (failure.exitCode === undefined)
    ? `was ended by ${failure.signal ?? 'a signal'}`
    : `exited with status ${String(failure.exitCode,)}`;
  /**
   What the command wrote to standard error, without the blank edges of it.
   */
  const written = failure
    .stderr
    .trim();
  return [
    `the command's answer (${step.commandLine}), which ${ended}:`,
    ...((written === '')
      ? ['  it wrote nothing to standard error']
      : written
        .split('\n',)
        .map(function indent(line,) {
          return `  ${line}`;
        },)),
  ];
}

/**
 Lines quoting what a failed call answered, under a label naming who answered.

 The listing mvm asks after a failed undefine is not a command whose words are the
 operating system's, so the label is the caller's: `the operating system's answer`
 for a filesystem refusal, and `the listing's answer` for a listing that failed.

 @param failure - the caught refusal

 @param label - who answered, as the label's subject

 @param work - what was being done when it answered

 @returns the label line and one line per line of the answer

 @example
 ```ts
 callAnswer({ failure, label: 'the operating system\'s answer', work: 'removing /vms/dev' });
 ```
 */
function callAnswer({
  failure,
  label,
  work,
}: {
  readonly failure: unknown;
  readonly label: string;
  readonly work: string;
},): readonly string[] {
  /**
   What the answering side said, as the caught value renders it.
   */
  const written = caughtValueText(failure,)
    .trim();
  return [
    `${label} (${work}):`,
    ...written
      .split('\n',)
      .map(function indent(line,) {
        return `  ${line}`;
      },),
  ];
}

//endregion What a failed step answered

//region Errors

/**
 The force-stop failed while libvirt still reports the domain up, so the machine
 was not stopped and nothing of it was removed.

 @example
 ```ts
 try {
   await destroy({ name: 'dev-01' });
 }
 catch (error) {
   if (error instanceof StopFailedError) console.error(error.state);
 }
 ```
 */
export class StopFailedError extends Error {
  /**
   State libvirt reported for the domain after the failed stop.
   */
  readonly state: string;

  /**
   @param diskPath - path of the disk this host made for the machine

   @param folder - path of the machine's folder

   @param name - VM name without the mvm- prefix

   @param state - state libvirt reported for the domain, such as `paused`

   @param step - the failed force-stop and its answer
   */
  constructor({
    diskPath,
    folder,
    name,
    state,
    step,
  }: {
    readonly diskPath: string;
    readonly folder: string;
    readonly name: string;
    readonly state: string;
    readonly step: FailedStep;
  },) {
    super(
      [
        `stopping VM ${name} did not finish: the force-stop, the step that switches the machine off, failed, and libvirt still reports ${VM_PREFIX}${name} as ${state}`,
        `what may be left: the domain, still ${state}, with its libvirt definition and its disk at ${diskPath}, and the machine's folder ${folder} with everything in it, which mvm did not touch`,
        `next: run \`mvm --backend libvirt destroy ${name}\` again; if the guest will not stop, shut it down from its own console with \`mvm --backend libvirt shell ${name}\` and run the destroy again`,
        ...commandAnswer(step,),
      ].join('\n',),
      { cause: step.failure, },
    );
    this.name = 'StopFailedError';
    this.state = state;  }
}

/**
 The undefine failed while libvirt still defines the machine, so its definition and
 the storage that definition names are still there.

 @example
 ```ts
 try {
   await destroy({ name: 'dev-01' });
 }
 catch (error) {
   if (error instanceof UndefineFailedError) console.error(error.folder);
 }
 ```
 */
export class UndefineFailedError extends Error {
  /**
   Path of the machine's folder, which nothing removed.
   */
  readonly folder: string;

  /**
   @param diskPath - path of the disk this host made for the machine

   @param folder - path of the machine's folder

   @param name - VM name without the mvm- prefix

   @param step - the failed undefine and its answer

   @param stop - the failed force-stop and its answer, when the force-stop failed before the undefine did
   */
  constructor({
    diskPath,
    folder,
    name,
    step,
    stop,
  }: {
    readonly diskPath: string;
    readonly folder: string;
    readonly name: string;
    readonly step: FailedStep;
    readonly stop?: FailedStep;
  },) {
    super(
      [
        `removing VM ${name} did not finish: the undefine, the step that deletes libvirt's definition of the machine and the storage that definition names, failed, and libvirt still defines ${VM_PREFIX}${name}`,
        `what may be left: the definition, and its storage volumes, which for a machine mvm made is the disk at ${diskPath} and any other volume the definition names`,
        ...((stop === undefined)
          ? [
            `nothing of the machine is running: this destroy stopped it, or libvirt reported it already stopped, before the undefine was asked`,
          ]
          : [
            `what mvm cannot tell: whether the guest is still running, because the force-stop before this step failed too, and that command's answer is the first block below`,
          ]),
        `mvm removed nothing from this host: the folder ${folder} and everything in it is as it was`,
        `next: run \`mvm --backend libvirt destroy ${name}\` again, which sends the same steps; if libvirt keeps refusing, the command's answer at the end of this message says why`,
        ...((stop === undefined) ? [] : commandAnswer(stop,)),
        ...commandAnswer(step,),
      ].join('\n',),
      { cause: step.failure, },
    );
    this.name = 'UndefineFailedError';
    this.folder = folder;
  }
}

/**
 The undefine failed and the listing that says whether libvirt still defines the
 machine failed too, so what is left is unknown.

 @example
 ```ts
 try {
   await destroy({ name: 'dev-01' });
 }
 catch (error) {
   if (error instanceof DestructionUnknownError) console.error(error.message);
 }
 ```
 */
export class DestructionUnknownError extends Error {
  /**
   @param diskPath - path of the disk this host made for the machine

   @param folder - path of the machine's folder, which nothing removed

   @param listingFailure - the caught failure of the listing

   @param name - VM name without the mvm- prefix

   @param undefine - the failed undefine and its answer
   */
  constructor({
    diskPath,
    folder,
    listingFailure,
    name,
    undefine,
  }: {
    readonly diskPath: string;
    readonly folder: string;
    readonly listingFailure: unknown;
    readonly name: string;
    readonly undefine: FailedStep;
  },) {
    super(
      [
        `VM ${name} is in an unknown state: the undefine failed, and the listing that says whether libvirt still defines ${VM_PREFIX}${name} failed too, so mvm cannot tell what is left`,
        `what may be left: the libvirt definition, and the storage volumes that definition names (the disk at ${diskPath} for a machine mvm made), or neither, or one of them`,
        `mvm removed nothing from this host: the folder ${folder} and everything in it is as it was`,
        `next: run \`mvm --backend libvirt list\` to see whether ${VM_PREFIX}${name} is still defined, then run \`mvm --backend libvirt destroy ${name}\` again`,
        ...commandAnswer(undefine,),
        ...callAnswer({
          failure: listingFailure,
          label: 'the listing\'s answer',
          work: `the listing mvm asks after a failed undefine, ${VM_PREFIX}${name}`,
        },),
      ].join('\n',),
      { cause: listingFailure, },
    );
    this.name = 'DestructionUnknownError';
  }
}

/**
 The undefine left no definition of the machine but reported that it could not
 remove the machine's storage, so a volume the definition named may still be there.

 @example
 ```ts
 try {
   await destroy({ name: 'dev-01' });
 }
 catch (error) {
   if (error instanceof StorageLeftError) console.error(error.folder);
 }
 ```
 */
export class StorageLeftError extends Error {
  /**
   Path of the machine's folder, which this destroy did remove.
   */
  readonly folder: string;

  /**
   @param diskPath - path of the disk this host made for the machine

   @param folder - path of the machine's folder, which was removed

   @param name - VM name without the mvm- prefix

   @param step - the failed undefine and its answer
   */
  constructor({
    diskPath,
    folder,
    name,
    step,
  }: {
    readonly diskPath: string;
    readonly folder: string;
    readonly name: string;
    readonly step: FailedStep;
  },) {
    super(
      [
        `VM ${name}'s definition is gone, but libvirt reported that it could not remove the machine's storage: libvirt defined ${VM_PREFIX}${name} when mvm asked for the undefine, and after the undefine failed it defines no machine of that name, so a volume the definition named may still be there`,
        `what may be left: a storage volume the definition named, at the path the command's answer names, which is outside ${folder} because mvm removed that folder and the disk it kept at ${diskPath}`,
        `next: delete the file the answer names if it should go; \`mvm --backend libvirt list\` names no machine called ${name}`,
        ...commandAnswer(step,),
      ].join('\n',),
      { cause: step.failure, },
    );
    this.name = 'StorageLeftError';
    this.folder = folder;
  }
}

/**
 Removing the machine's folder failed, so the folder and what is inside it are
 still on this host after everything libvirt held of the machine went.

 @example
 ```ts
 try {
   await destroy({ name: 'dev-01' });
 }
 catch (error) {
   if (error instanceof FolderLeftError) console.error(error.folder);
 }
 ```
 */
export class FolderLeftError extends Error {
  /**
   Path of the folder that is still there.
   */
  readonly folder: string;

  /**
   @param cause - the operating system's refusal to remove the folder

   @param folder - path of the machine's folder

   @param name - VM name without the mvm- prefix

   @param storageLeft - the failed undefine whose storage removal also failed, when both steps failed
   */
  constructor({
    cause,
    folder,
    name,
    storageLeft,
  }: {
    readonly cause: unknown;
    readonly folder: string;
    readonly name: string;
    readonly storageLeft?: FailedStep;
  },) {
    super(
      [
        `removing the folder of VM ${name} did not finish: libvirt defines no machine named ${VM_PREFIX}${name}, and the folder ${folder} is still there`,
        `the step that failed is the folder removal, the last step of a destroy, which deletes everything this host kept under the machine's name`,
        `what may be left: the folder, and everything still inside it, which is its domain XML, the machine's metadata, and any files in its shared folder`,
        `next: run \`mvm --backend libvirt destroy ${name}\` again, which removes the folder now that libvirt holds nothing of the machine, or delete it by hand with \`rm --recursive --force -- ${folder}\``,
        ...((storageLeft === undefined)
          ? []
          : [
            'libvirt also reported that it could not remove the machine\'s storage, so a volume the definition named may be left outside this folder, and its answer follows',
            ...commandAnswer(storageLeft,),
          ]),
        ...callAnswer({
          failure: cause,
          label: 'the operating system\'s answer',
          work: `removing ${folder}`,
        },),
      ].join('\n',),
      { cause, },
    );
    this.name = 'FolderLeftError';
    this.folder = folder;
  }
}

//endregion Errors
