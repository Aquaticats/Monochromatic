/**
 Bringing the built files Pi loads up to date before a start, so a change that merged into `main` is what the next Pi run loads.

 Pi loads each plugin from a file a build writes, and nothing rebuilds that file when a merge changes the sources it was made from
 (`./built-files-of-the-pi-plugins.ts`; `../README.md`, "The built files Pi loads"). So this reads the commit the main checkout stands
 at, and when it is not the commit the last refresh recorded, it builds every plugin package that owes a build.

 Four things make that safe to do at a start:

 - A package's own rolldown config already moves each emitted file into place by rename
   (`package/config/rolldown/src/atomic-output-dir.ts`), so a Pi that starts while a build runs loads one whole file, the previous
   build's or this one's, and never half of either.
 - One refresh at a time is claimed through a file under the checkout's `.cache`
   (`./the-record-and-the-claim-of-a-pi-plugins-refresh.ts`), so twenty starts that meet after one merge build once. The claim is an
   ordering, not a safety property: two refreshes of the same sources write the same bytes, so a claim taken over from a holder that
   died costs the work twice and never a wrong file.
 - A build that fails changes nothing: the file that was there stays, the start goes ahead, and one line says which plugin and the
   command that mends it by hand. A start is never refused by this work: a checkout with no folder of packages owes no built file, and
   every failure this work did not expect ends in one line naming it.
 - Every state this work cannot bring a file up to date in ends in one line naming the plugin, why, and what the run will load: a commit
   no reader could read, a working tree that holds changes no commit covers, an install that was not made from the checkout's lock file,
   a manifest no reader could read, a build that failed, and a refresh another start was still doing at the bound
   (`README.md`, "Every state the refresh cannot mend ends in one line").

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { errorCodeOf, } from './error-code-of.ts';
import type { RunCommand, } from './run-command.ts';
import {
  type PiPluginBuiltFile,
  INSTALLED_LOCK_FILE_PARTS,
  LOCK_FILE_NAME,
  WORKSPACE_FILE_NAME,
  lineOfAClaimThatCouldNotBeMade,
  lineOfACommitThatCouldNotBeRead,
  lineOfAWorkingTreeThatCouldNotBeRead,
  lineOfAWorkingTreeWithChanges,
  lineOfAnInstallThatDoesNotMatchTheLock,
  lineOfARefreshThatStopped,
  lineOfAnUnreadableRecord,
  stampIsCurrentFor,
} from './built-files-of-the-pi-plugins.ts';
import { pluginPackagesOfACheckout, } from './reading-the-plugin-packages-of-a-checkout.ts';
import {
  CLAIM_WAIT_SECONDS,
  claimTheRefresh,
  fingerprintOf,
  keepTheStamp,
  removeAClaimNobodyHolds,
  stampIn,
} from './the-record-and-the-claim-of-a-pi-plugins-refresh.ts';
import {
  refreshWithTheClaimHeld,
  waitForAnotherStartsRefresh,
} from './building-every-pi-plugin-that-owes-a-build.ts';

//region Constants

/**
 How many bytes of a refused git call's complaint a line keeps, which is enough for the first thing git said.
 */
const COMPLAINT_CHARACTERS = 240;

/**
 The paths, below the checkout, whose changes make a build of this repository read code no commit holds: every source a bundle is
 inlined from is a package, which sits below `package/`, and the two root files decide which workspace and which third-party versions
 produce it.
 */
const PATHS_A_BUNDLE_IS_MADE_FROM: readonly string[] = [
  'package',
  LOCK_FILE_NAME,
  WORKSPACE_FILE_NAME,
];

//endregion Constants

//region What the refresh answers

/**
 One plugin's built file as it stands on disk: what it holds, and which plugin it belongs to.

 The fingerprint is what a record carries, so comparing it with the record tells a file this repository built from one replaced,
 deleted or built by hand since.
 */
type PluginFilePrint = {
  /**
   The plugin the file belongs to.
   */
  readonly plugin: PiPluginBuiltFile;

  /**
   The hash of what the file holds, which is empty when no file is there.
   */
  readonly fingerprint: string;
};

/**
 What one refresh did, in the words a start prints and the lists a test reads.
 */
export type PiPluginsRefresh = {
  /**
   The lines to print, in the order a reader needs them: the records and manifests that cannot be read, the files rebuilt, the
   rebuilds that failed, the working tree or install this start would not build, and the claim this start stopped waiting for.
   */
  readonly lines: readonly string[];

  /**
   The plugins whose built file this refresh changed, in the order their folders were read.
   */
  readonly rebuilt: readonly string[];

  /**
   The plugins whose build failed, in the order their folders were read.
   */
  readonly failed: readonly string[];

  /**
   Whether every built file this checkout owes is the one its commit would produce, as far as this refresh could tell: false when a
   build failed, when a working tree or install would have put another state into the files, or when the refresh stopped on something
   it did not expect. A caller that stops on a file older than `main` reads this, and a start never does, because a start goes ahead
   whatever this says.
   */
  readonly current: boolean;

  /**
   The commit the main checkout stood at, or no commit when git did not answer one, which is what a person running this by hand needs
   to be told.
   */
  readonly head?: string;
};

//endregion What the refresh answers

//region The main checkout

/**
 The first thing a refused command said, cut to the bytes a line keeps.

 @param answered - what the command answered

 @returns what a reader needs of why it refused

 @example
 ```ts
 const reason = complaintOf({ answered, },);
 ```
 */
function complaintOf({ answered, }: {
  readonly answered: {
    readonly status: number;
    readonly stdout: string;
    readonly stderr: string;
  };
},): string {
  /**
   The first line of either stream that holds anything, which is where git puts the reason.
   */
  const first = `${answered.stderr}\n${answered.stdout}`.split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .find(function holdsSomething(line: string,): boolean {
      return line.length > 0;
    },);
  return (first ?? `git exited with status ${String(answered.status,)}`).slice(
    0,
    COMPLAINT_CHARACTERS,
  );
}

/**
 The commit the main checkout stands at.

 @param run - how a command is run

 @param mainCheckout - the checkout whose commit is asked for

 @returns the commit, or why git named none

 @example
 ```ts
 const { head } = await headOf({ run, mainCheckout: '/repo', },);
 ```
 */
async function headOf({
  run,
  mainCheckout,
}: {
  readonly run: RunCommand;
  readonly mainCheckout: string;
},): Promise<{ readonly head?: string; readonly problem?: string }> {
  /**
   What git answered.
   */
  const answered = await run({
    command: 'git',
    words: [
      'rev-parse',
      'HEAD',
    ],
    folder: mainCheckout,
  },);
  /**
   The commit it named, which is the whole of what is wanted.
   */
  const head = answered.stdout
    .trim();
  if ((answered.status === 0) && (head.length > 0)) {
    return { head, };
  }
  return { problem: complaintOf({ answered, },), };
}

/**
 Says whether a commit changed any source a bundle of this repository is made from.

 The paths are the packages, because every source a bundle inlines is under one of them, and the two files that decide which workspace
 and which bundler produce it: a newer bundler alone changes the bytes of every bundle while no source moved, which is how five
 plugins' built files changed on 2026-11-30 with no file of their own newer than the file Pi loaded
 (`../../doc/troubleshooting/a-merged-change-to-a-pi-plugin-is-not-loaded-because-pi-loads-a-built-file-nothing-rebuilds.md`).

 @param run - how a command is run

 @param mainCheckout - the checkout whose commits are compared

 @param recorded - what the checkout's record said, which holds no commit when the folder holds no record

 @param to - the commit the checkout stands at now

 @returns whether anything a bundle is made from changed, which a comparison that cannot be made answers yes to

 @example
 ```ts
 const moved = await bundleSourcesChanged({ run, mainCheckout: '/repo', recorded, to: 'cafef00d', },);
 ```
 */
async function bundleSourcesChanged({
  run,
  mainCheckout,
  recorded,
  to,
}: {
  readonly run: RunCommand;
  readonly mainCheckout: string;
  readonly recorded: { readonly stamp?: { readonly head: string } };
  readonly to: string;
},): Promise<boolean> {
  /**
   The commit the last refresh brought the built files to, when there is a record of one.
   */
  const from = recorded.stamp
    ?.head;
  if (from === undefined) {
    return true;
  }
  /**
   What git answered about the two commits.
   */
  const answered = await run({
    command: 'git',
    words: [
      'diff',
      '--name-only',
      from,
      to,
      '--',
      ...PATHS_A_BUNDLE_IS_MADE_FROM,
    ],
    folder: mainCheckout,
  },);
  if (answered.status !== 0) {
    return true;
  }
  /**
   The paths that changed, one per line.
   */
  const changed = answered.stdout
    .trim();
  return changed.length > 0;
}

/**
 How many paths the checkout's working tree holds changes for under the folders a bundle is made from, which a build would put into the
 files every Pi on the machine loads.

 A build reads the working tree and not the commit, so uncommitted source in the main checkout reaches every bundle the next refresh
 makes while the record says the files are the commit's. This counts them instead, and a start that finds any does not build.

 @param run - how a command is run

 @param mainCheckout - the checkout whose working tree is read

 @returns how many paths the checkout reports as changed, or why it did not answer

 @example
 ```ts
 const { changedPaths } = await workingTreeChangesIn({ run, mainCheckout: '/repo', },);
 ```
 */
async function workingTreeChangesIn({
  run,
  mainCheckout,
}: {
  readonly run: RunCommand;
  readonly mainCheckout: string;
},): Promise<{ readonly changedPaths?: number; readonly problem?: string }> {
  /**
   What git answered about the working tree.
   */
  const answered = await run({
    command: 'git',
    words: [
      'status',
      '--porcelain',
      '--',
      ...PATHS_A_BUNDLE_IS_MADE_FROM,
    ],
    folder: mainCheckout,
  },);
  if (answered.status !== 0) {
    return { problem: complaintOf({ answered, },), };
  }
  return {
    changedPaths: answered.stdout.split('\n',)
      .filter(function holdsSomething(line: string,): boolean {
        return line.trim()
          .length
          > 0;
      },).length,
  };
}

/**
 Reads a file the refresh compares, answering nothing when it is not there.

 @param path - the file to read

 @returns what it holds, or nothing when the operating system says it is not there

 @throws whatever a reader answers that is neither the text nor a path that is not there, which the caller reports as a stop

 @example
 ```ts
 const text = await textIfThere({ path: '/repo/pnpm-lock.yaml', },);
 ```
 */
async function textIfThere({ path, }: { readonly path: string },): Promise<string | undefined> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    if (errorCodeOf(error,) !== 'ENOENT') {
      throw error;
    }
    return undefined;
  }
}

/**
 Says whether the dependencies installed in a checkout were installed from the lock file the checkout holds.

 pnpm writes the lock file it installed into `node_modules/.pnpm/lock.yaml`, so the two files differing is the state a merge that moved
 the lock and landed before the install leaves: a build then reads the previous install's versions and records the new commit as
 current, and nothing after the install builds again.

 @param mainCheckout - the checkout whose install and lock are compared

 @returns whether they differ, which a checkout holding no install at all answers no to because nothing was installed from anything

 @throws whatever reading either file answers other than a path that is not there, which the caller reports as a stop

 @example
 ```ts
 const differs = await installDiffersFromTheLock({ mainCheckout: '/repo', },);
 ```
 */
async function installDiffersFromTheLock({ mainCheckout, }: { readonly mainCheckout: string },): Promise<boolean> {
  /**
   The lock file the checkout holds.
   */
  const checkedOut = await textIfThere({ path: join(
    mainCheckout,
    LOCK_FILE_NAME,
  ), },);
  /**
   The lock file pnpm last installed from.
   */
  const installed = await textIfThere({ path: join(
    mainCheckout,
    ...INSTALLED_LOCK_FILE_PARTS,
  ), },);
  if ((checkedOut === undefined) || (installed === undefined)) {
    return false;
  }
  return checkedOut !== installed;
}

//endregion The main checkout

//region Bringing them up to date

/**
 Brings the built files of this repository's plugins up to the commit the main checkout stands at, and says what it did.

 A start calls this before it asks Pi whether it loads what its settings name, so the question is asked of the files this start would
 load. Nothing here refuses a start: a checkout whose commit cannot be read, a checkout with no folder of plugin packages, a build that
 fails, a refresh another start holds and every failure this work did not expect all end in a line or in silence, and the run goes on.

 @param mainCheckout - the checkout whose built files Pi loads

 @param run - how a command is run

 @param waitBetweenLooks - how the wait between two looks at another start's refresh is made, which a test shortens

 @param claimWaitMilliseconds - how long a start waits for another start's refresh, which a test shortens

 @returns the lines to print, the plugins whose file changed or could not be rebuilt, and whether every file is the one this commit
 would produce

 @example
 ```ts
 const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({ mainCheckout: '/repo', run, },);
 ```
 */
export async function bringTheBuiltFilesOfThePiPluginsUpToDate({
  mainCheckout,
  run,
  waitBetweenLooks,
  claimWaitMilliseconds = CLAIM_WAIT_SECONDS * MILLISECONDS_PER_SECOND,
}: {
  readonly mainCheckout: string;
  readonly run: RunCommand;
  readonly waitBetweenLooks?: () => Promise<void>;
  readonly claimWaitMilliseconds?: number;
},): Promise<PiPluginsRefresh> {
  try {
    return await refreshTheBuiltFiles({
      mainCheckout,
      run,
      claimWaitMilliseconds,
      ...(waitBetweenLooks === undefined ? {} : { waitBetweenLooks, }),
    },);
  }
  catch (error) {
    // A start must never be refused by this work, so a folder, a record, a claim or a build that answers with something this module
    // did not expect ends in one line naming it, and in a refresh no caller may read as current.
    return {
      lines: [lineOfARefreshThatStopped({
        mainCheckout,
        reason: caughtValueText(error,),
      },),],
      rebuilt: [],
      failed: [],
      current: false,
    };
  }
}

/**
 One refresh as it runs when nothing goes wrong: the reading, the recording, the claiming and the building, in the order a start needs
 them.

 @param mainCheckout - the checkout whose built files Pi loads

 @param run - how a command is run

 @param waitBetweenLooks - how the wait between two looks at another start's refresh is made, when a test shortens it

 @param claimWaitMilliseconds - how long a start waits for another start's refresh

 @returns what the refresh did

 @throws whatever a folder, a record, a claim or a build throws, which `bringTheBuiltFilesOfThePiPluginsUpToDate` answers as one line

 @example
 ```ts
 const refresh = await refreshTheBuiltFiles({ mainCheckout: '/repo', run, claimWaitMilliseconds: 0, },);
 ```
 */
async function refreshTheBuiltFiles({
  mainCheckout,
  run,
  waitBetweenLooks,
  claimWaitMilliseconds,
}: {
  readonly mainCheckout: string;
  readonly run: RunCommand;
  readonly waitBetweenLooks?: () => Promise<void>;
  readonly claimWaitMilliseconds: number;
},): Promise<PiPluginsRefresh> {
  /**
   Every plugin that owes a build, the lines naming the manifests no reader could read, and whether the folder of packages was there at
   all.
   */
  const {
    plugins,
    lines: unreadable,
    folderIsThere,
  } = await pluginPackagesOfACheckout({ mainCheckout, },);
  /**
   The commit the checkout stands at, without which no refresh knows what it would bring the files to.
   */
  const { head, problem: headProblem, } = await headOf({
    run,
    mainCheckout,
  },);
  if (!folderIsThere) {
    // A checkout of another shape owes no built file, so there is nothing to claim, build or record, and a start says nothing: a line
    // per start about plugins a checkout never had is one a reader learns to skip. The commit is still read, so the command a person
    // runs by hand can say that nothing was owed at it.
    return {
      lines: [],
      rebuilt: [],
      failed: [],
      current: true,
      ...(head === undefined ? {} : { head }),
    };
  }
  if (head === undefined) {
    // A commit no reader could read leaves nothing to compare, so a start says so rather than loading whatever is there in silence:
    // the state used to end in an empty answer, and the test asserted the silence.
    return {
      lines: [
        ...unreadable,
        lineOfACommitThatCouldNotBeRead({
          mainCheckout,
          reason: headProblem ?? 'git named no commit and gave no reason',
        },),
      ],
      rebuilt: [],
      failed: [],
      current: false,
    };
  }
  /**
   What the checkout's record says, and the line naming one that cannot be read.
   */
  const record = await stampIn({ mainCheckout, },);
  /**
   The lines this start already owes a reader.
   */
  const said = record.unreadable === undefined
    ? unreadable
    : [
      ...unreadable,
      lineOfAnUnreadableRecord({
        mainCheckout,
        reason: record.unreadable,
      },),
    ];
  /**
   What every plugin's built file holds on disk now, which the record's fingerprints are compared with so a file replaced, deleted or
   built by hand at the recorded commit is noticed.
   */
  const fingerprints = await Promise.all(plugins.map(async function printOf(plugin: PiPluginBuiltFile,) {
    /**
     What the file at the plugin's built path holds.
     */
    const read = await fingerprintOf({ path: plugin.builtFile, },);
    return {
      plugin,
      fingerprint: read.fingerprint,
    };
  },),);
  /**
   The plugins whose file is not the one the record says it left, which is a file no commit explains and so one no comparison of
   commits can bring up to date.
   */
  const behindTheRecord = fingerprints.filter(function differsFromTheRecord(print: PluginFilePrint,): boolean {
    if (record.stamp === undefined) {
      return false;
    }
    return record.stamp.files[print.plugin.name] !== print.fingerprint;
  },).map(function pluginOf(print: PluginFilePrint,): PiPluginBuiltFile {
    return print.plugin;
  },);
  if (stampIsCurrentFor({
    recorded: record,
    head,
  },) && (behindTheRecord.length === 0)) {
    return {
      lines: said,
      rebuilt: [],
      failed: [],
      current: true,
      head,
    };
  }
  /**
   Whether anything a bundle is made from moved since that record, which a record naming this commit answers no to.
   */
  const moved = stampIsCurrentFor({
    recorded: record,
    head,
  },) ? false : await bundleSourcesChanged({
    run,
    mainCheckout,
    recorded: record,
    to: head,
  },);
  if (!moved && (behindTheRecord.length === 0)) {
    await keepTheStamp({
      mainCheckout,
      stamp: {
        head,
        refreshedAt: new Date().toISOString(),
        files: record.stamp
          ?.files
          ?? {},
      },
    },);
    return {
      lines: said,
      rebuilt: [],
      failed: [],
      current: true,
      head,
    };
  }
  /**
   How many paths the checkout's working tree holds changes for, which a build there would put into every file it writes.
   */
  const workingTree = await workingTreeChangesIn({
    run,
    mainCheckout,
  },);
  if (workingTree.problem !== undefined) {
    return {
      lines: [
        ...said,
        lineOfAWorkingTreeThatCouldNotBeRead({
          mainCheckout,
          reason: workingTree.problem,
        },),
      ],
      rebuilt: [],
      failed: [],
      current: false,
      head,
    };
  }
  if ((workingTree.changedPaths ?? 0) > 0) {
    return {
      lines: [
        ...said,
        lineOfAWorkingTreeWithChanges({
          mainCheckout,
          changedPaths: workingTree.changedPaths ?? 0,
          ...(record.stamp === undefined ? {} : { recorded: record.stamp.head }),
        },),
      ],
      rebuilt: [],
      failed: [],
      current: false,
      head,
    };
  }
  if (await installDiffersFromTheLock({ mainCheckout, },)) {
    return {
      lines: [
        ...said,
        lineOfAnInstallThatDoesNotMatchTheLock({
          mainCheckout,
          ...(record.stamp === undefined ? {} : { recorded: record.stamp.head }),
        },),
      ],
      rebuilt: [],
      failed: [],
      current: false,
      head,
    };
  }
  /**
   Whether this start is the one that refreshes, and the claim to give back when it is.
   */
  const claimed = await claimTheRefresh({ mainCheckout, },);
  if (claimed.claim === undefined) {
    if (claimed.problem !== undefined) {
      return {
        lines: [
          ...said,
          lineOfAClaimThatCouldNotBeMade({
            mainCheckout,
            reason: claimed.problem,
          },),
        ],
        rebuilt: [],
        failed: [],
        current: false,
        head,
      };
    }
    await removeAClaimNobodyHolds({ mainCheckout, },);
    return await waitForAnotherStartsRefresh({
      mainCheckout,
      head,
      ...(waitBetweenLooks === undefined ? {} : { waitBetweenLooks, }),
      claimWaitMilliseconds,
      lines: said,
    },);
  }
  /**
   The claim this start refreshes under, which disposes when this function ends.
   */
  await using claim = claimed.claim;
  return await refreshWithTheClaimHeld({
    mainCheckout,
    run,
    head,
    plugins,
    build: moved ? plugins : behindTheRecord,
    unreadable: said,
  },);
}

//endregion Bringing them up to date
