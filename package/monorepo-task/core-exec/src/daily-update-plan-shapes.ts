/**
 The shapes a group, a step and a command have, the bounds their commands run under, and the builders of those commands.

 Rationale: `doc/planning/toolchain-always-latest.md` ("The daily update") explains why the order is what it is and why
 each group lands or fails as a unit; the groups themselves are built in `daily-update-plan.ts` beside this file.

 @module
 */

import {
  pantsCommandLineOf,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';

/**
 Milliseconds in one second.
 */
export const MILLISECONDS_PER_SECOND = 1_000;

/**
 Seconds in one minute.
 */
const SECONDS_PER_MINUTE = 60;

/**
 Milliseconds in one minute.
 */
const MILLISECONDS_PER_MINUTE: number = MILLISECONDS_PER_SECOND * SECONDS_PER_MINUTE;

/**
 Minutes a lock re-resolution may run.
 Measured at under one minute (`doc/planning/toolchain-always-latest.md`, "Measured run"); the bound only stops a hung registry.
 */
const RESOLVE_MINUTES = 15;

/**
 Minutes an install, dependency update, catalog tightening or file sync may run.
 The measured longest was under one minute on warm caches; a cold toolchain download is the case this bound covers.
 */
const INSTALL_MINUTES = 45;

/**
 Minutes the writing of the Gradle checksum files on a rented machine may take: at each of two providers up to fifteen of
 waiting for room and the run, measured at 494 seconds on 2026-12-25 with nothing prepared.
 */
const RENTED_CHECKSUM_WRITE_MINUTES = 60;

/**
 Longest the writing of the Gradle checksum files may run, in milliseconds.
 */
export const RENTED_CHECKSUM_WRITE_TIMEOUT_MS: number = RENTED_CHECKSUM_WRITE_MINUTES * MILLISECONDS_PER_MINUTE;

/**
 Repository-relative path of the step that writes the Gradle checksum files on a rented machine.
 */
export const GRADLE_CHECKSUMS_STEP_PROGRAM =
  'package/monorepo-task/core-exec/src/write-gradle-checksums-on-a-rented-machine.ts';

/**
 The program that installs the highest Android NDK of GitHub's machines when this computer has another.
 */
export const ANDROID_NDK_PROGRAM = 'package/monorepo-task/core-exec/src/give-the-android-sdk-githubs-highest-ndk.ts';

/**
 Repository-relative path of the step that moves Git branch catalog revisions to their branches' newest commit.
 */
export const UPDATE_CATALOG_BRANCH_REVISIONS_PROGRAM =
  'package/monorepo-task/core-exec/src/update-catalog-branch-revisions.ts';

/**
 Longest a lock re-resolution may run, in milliseconds.
 */
export const RESOLVE_TIMEOUT_MS: number = RESOLVE_MINUTES * MILLISECONDS_PER_MINUTE;

/**
 Longest an install, a dependency update, a catalog tightening or a file sync may run, in milliseconds.
 */
export const INSTALL_TIMEOUT_MS: number = INSTALL_MINUTES * MILLISECONDS_PER_MINUTE;

/**
 Which repository-relative paths a group or step covers: whole paths, and paths that end in a suffix.
 */
export type PathSelector = {
  /**
   Paths covered exactly, for example `pnpm-lock.yaml`.
   */
  readonly exact: readonly string[];
  /**
   Suffixes whose paths are covered at any depth, for example `/Cargo.lock`.
   */
  readonly suffixes: readonly string[];
};

/**
 One command the update runs, through Pants for a task or directly for a tool the update starts itself.
 */
export type UpdateCommand = {
  /**
   Words of the command, kept for the log and for the failure message.
   */
  readonly label: string;
  /**
   Program and arguments, spawned without a shell.
   */
  readonly argv: readonly string[];
  /**
   Longest the command may run before it is stopped, in milliseconds.
   */
  readonly timeoutMs: number;
  /**
   Whether this command lays the dependency tree down from the lock on disk, so a step that fails after it ran leaves an
   install the files a restore writes back no longer name. `pnpm install` in its plain and frozen forms does,
   `pnpm install --lockfile-only` writes the lock alone, and no toolchain install of this repository's tools does.
   */
  readonly installsDependencies?: boolean;
  /**
   Whether this command can hold a tool whose lookup failed and end with its own held status instead of a failure, so
   the step lands the lock it wrote and names the tools it held. Only a plain `chromapm update` does this
   (`THE_UPDATE_HELD_TOOLS_EXIT_CODE` in `daily-update-update-report.ts`).
   */
  readonly holdsTools?: boolean;
  /**
   Whether a failure of this command is the echo of a hold this step already took: the command that installs refuses a
   plan the held tools left ahead of the lock, and says so in words of its own (see
   `installSaysThePlanIsAhead` in `daily-update-run-steps.ts`).
   */
  readonly refusesAPlanAheadOfTheLock?: boolean;
  /**
   Path of the lock whose failed tool rows go back to the old lock's rows when this command reports failed rows: a
   repository-relative path, or an absolute path for a lock outside the repository. Present only on a command whose
   failures can be held per tool (`chromapm install`).
   */
  readonly putsFailedToolsBackIn?: string;
  /**
   Whether this command updates dependencies and holds every package a `patchedDependencies` entry keys to one exact
   version at that version for the run, so pnpm does not refuse the update over a patch the move would leave unused.
   */
  readonly holdsPatchedVersions?: boolean;
  /**
   How far from the start of its step, in milliseconds, the instant lies that pnpm judges time-dependent policy as of
   when it runs this command: `0` is the start itself and a negative number an instant before it. Absent for a command
   that is given no instant. {@link atStepStart} turns it into the argument.
   */
  readonly referenceTimeFromStepStartMs?: number;
};

/**
 One step: commands that succeed or fail together.
 */
export type UpdateStep = {
  /**
   Name used in the log, the notification and the commit body.
   */
  readonly name: string;
  /**
   Commands in order; the first failure ends the step.
   */
  readonly commands: readonly UpdateCommand[];
  /**
   Whether a failure of this step still lets the group's later steps run.
   A soft step restores its own files and is reported; a hard step restores the whole group and ends it.
   */
  readonly soft: boolean;
  /**
   Files this step may change, restored after a failure.
   */
  readonly touches: PathSelector;
};

/**
 What a group does when a resolution its steps run is refused over peer dependencies: which file declares the family's
 versions, which file records the version that resolution was resolved from, which file keeps what the run held back, and
 the command that re-records the declarations in the lock once a hold is lifted.
 */
export type PeerHold = {
  /**
   The catalog file whose default catalog a hold writes the held version into, for the length of one retry.
   */
  readonly declarations: string;
  /**
   The lock whose catalog record says which version the family last resolved to.
   */
  readonly lock: string;
  /**
   The file this machine's holds are written down in, outside the files the group commits.
   */
  readonly record: string;
  /**
   The command that makes the lock record the declarations again, which a hold's catalog value leaves out of step.
   */
  readonly refresh: UpdateCommand;
};

/**
 A group: the steps whose files land in one commit, or fail to land together.
 */
export type UpdateGroup = {
  /**
   Name used in the log and the notification.
   */
  readonly name: string;
  /**
   Subject of the commit that lands the group; empty for a group whose files are outside the repository.
   */
  readonly commitSubject: string;
  /**
   Files the group may change and commit.
   */
  readonly owns: PathSelector;
  /**
   Absolute paths outside the repository that the group changes and restores on failure but never commits.
   */
  readonly externalFiles: readonly string[];
  /**
   The external file whose absence means this machine has nothing for the group to do, and the one line the run says
   when it is absent. Such a group runs no step and reports `unchanged`; its absence is not a failure, because a machine
   that never had the toolchain the group maintains owes it nothing.
   */
  readonly absentMeansNothingToDo?: {
    /**
     Absolute path of the file whose absence says there is nothing to do here.
     */
    readonly path: string;
    /**
     One line for the journal, naming the missing file and what makes one.
     */
    readonly line: string;
  };
  /**
   Steps in the order they run.
   */
  readonly steps: readonly UpdateStep[];
  /**
   How a step holds a family back when pnpm refuses its resolution over peers, for a group whose steps run pnpm.
   */
  readonly peerHold?: PeerHold;
};

/**
 Whether a selector covers a repository-relative path.

 @param selector - the selector

 @param repositoryPath - repository-relative path

 @returns true when the path is listed or ends with a listed suffix

 @example
 ```ts
 selects({ selector: { exact: ['a',], suffixes: ['/b',], }, repositoryPath: 'x/b', },); // true
 ```
 */
export function selects({
  selector,
  repositoryPath,
}: {
  readonly selector: PathSelector;
  readonly repositoryPath: string;
},): boolean {
  return selector.exact
    .includes(repositoryPath,)
    || selector.suffixes
      .some(function endsWithSuffix(suffix,) {
        return repositoryPath.endsWith(suffix,);
      },);
}

/**
 Builds a command that runs one program directly, with the checkout folders the daily update put first on search path.

 @param words - program and arguments to start

 @param timeoutMs - longest the command may run

 @param label - command line a person reads, defaulting to the words themselves

 @returns the command

 @example
 ```ts
 programCommand({ words: ['cargo-shadow', 'update',], timeoutMs: INSTALL_TIMEOUT_MS, },);
 ```
 */
export function programCommand({
  words,
  timeoutMs,
  label = words.join(' ',),
}: {
  readonly words: readonly string[];
  readonly timeoutMs: number;
  readonly label?: string;
},): UpdateCommand {
  return {
    label,
    argv: [...words,],
    timeoutMs,
  };
}

/**
 A command as a step that starts now runs it: one that asks for a fixed reference time gets it as its last argument.

 The instant is taken when the step starts and never when the plan is built. Every step before it has resolved its
 versions by then, and a version that was old enough for the release age when it was resolved is old enough at any later
 instant. The plan of 2026-12-25 held the instant it was built at, half an hour before the update resolved, so the proof
 refused a version that had turned a day old in between.

 @param command - the command the plan holds

 @param stepStart - when its step starts

 @returns the command to run

 @example
 ```ts
 atStepStart({ command, stepStart: new Date(), },);
 ```
 */
export function atStepStart({
  command,
  stepStart,
}: {
  readonly command: UpdateCommand;
  readonly stepStart: Date;
},): UpdateCommand {
  if (command.referenceTimeFromStepStartMs === undefined)
    return command;
  /**
   The instant pnpm judges time-dependent policy as of.
   */
  const referenceTime = new Date(stepStart.getTime() + command.referenceTimeFromStepStartMs,).toISOString();
  /**
   The setting pnpm reads it from.
   */
  const argument = `--config.referenceTime=${referenceTime}`;
  return {
    ...command,
    label: `${command.label} ${argument}`,
    argv: [
      ...command.argv,
      argument,
    ],
  };
}

/**
 Builds a command that runs one task target through Pants under the repository environment.

 @param task - task reference, for example `chromapm:update`

 @param timeoutMs - longest the task may run

 @returns the command

 @example
 ```ts
 pantsTask({ task: 'chromapm:update', timeoutMs: RESOLVE_TIMEOUT_MS, },);
 ```
 */
export function pantsTask({
  task,
  timeoutMs,
}: {
  readonly task: string;
  readonly timeoutMs: number;
},): UpdateCommand {
  return programCommand({
    words: [
      'pants',
      ...pantsExportCodegenArgsOf({ task, },),
    ],
    timeoutMs,
    label: pantsCommandLineOf({ task, },),
  },);
}

/**
 The command that puts the machine's install back in step with the lock a failed step's files were put back from.

 Built through {@link programCommand} how every other install the plan runs is, so it runs with the checkout folders the
 daily update puts first on search path, including the pnpm shadow that supplies the store directory.

 @example
 ```ts
 await effects.runCommand(INSTALL_AGAIN_FROM_THE_RESTORED_LOCK,);
 ```
 */
export const INSTALL_AGAIN_FROM_THE_RESTORED_LOCK: UpdateCommand = programCommand({
  words: [
    'pnpm',
    'install',
  ],
  timeoutMs: INSTALL_TIMEOUT_MS,
},);
