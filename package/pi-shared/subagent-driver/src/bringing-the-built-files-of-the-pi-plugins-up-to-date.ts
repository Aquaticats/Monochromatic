/**
 Bringing the built files Pi loads up to date before a start, so a change that merged into `main` is what the next Pi run loads.

 Pi loads each plugin from a file a build writes, and nothing rebuilds that file when a merge changes the sources it was made from
 (`./built-files-of-the-pi-plugins.ts`; `../README.md`, "The built files Pi loads"). So this reads the commit the main checkout stands
 at, and when it is not the commit the last refresh recorded, it builds every plugin package that owes a build.

 Three things make that safe to do at a start:

 - A package's own rolldown config already moves each emitted file into place by rename
   (`package/config/rolldown/src/atomic-output-dir.ts`), so a Pi that starts while a build runs loads one whole file, the previous
   build's or this one's, and never half of either.
 - One refresh at a time is claimed through a file under the checkout's `.cache`
   (`./the-record-and-the-claim-of-a-pi-plugins-refresh.ts`), so twenty starts that meet after one merge build once. The claim is an
   ordering, not a safety property: two refreshes of the same sources write the same bytes, so a claim taken over from a holder that
   died costs the work twice and never a wrong file.
 - A build that fails changes nothing: the file that was there stays, the start goes ahead, and one line says which plugin and the
   command that mends it by hand. A start is never refused by this work: a checkout with no folder of plugin packages owes no built
   file, and every failure this work did not expect ends in one line naming it.

 @module
 */

import type { Dirent, } from 'node:fs';
import {
  readFile,
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { errorCodeOf, } from './error-code-of.ts';
import type { RunCommand, } from './run-command.ts';
import {
  builtFilesOfPluginFolder,
  type PiPluginBuiltFile,
  PluginManifestUnreadableError,
  PI_PLUGIN_FOLDER_PARTS,
  lineOfAClaimThatCouldNotBeMade,
  lineOfARefreshThatStopped,
  lineOfAnUnreadableManifest,
  lineOfAnUnreadableRecord,
  stampIsCurrentFor,
} from './built-files-of-the-pi-plugins.ts';
import {
  CLAIM_WAIT_SECONDS,
  claimTheRefresh,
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
 The codes the operating system answers a path that is not there, which is a checkout of another shape: its parent is missing, or its
 parent is not a folder. Every other answer is a fault this module reports rather than one it reads as an empty folder.
 */
const ABSENT_FOLDER_CODES: ReadonlySet<string> = new Set<string>([
  'ENOENT',
  'ENOTDIR',
]);

//endregion Constants

//region What the refresh answers

/**
 What one refresh did, in the words a start prints and the lists a test reads.
 */
export type PiPluginsRefresh = {
  /**
   The lines to print, in the order a reader needs them: the records and manifests that cannot be read, the files rebuilt, the
   rebuilds that failed, and the claim this start stopped waiting for.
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
   build failed or the refresh stopped on something it did not expect. A caller that stops on a file older than `main` reads this,
   and a start never does, because a start goes ahead whatever this says.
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
 What one plugin folder asked Pi to load, which is either a built file this repository owes or a line saying no reader could read the
 manifest.
 */
type ManifestAnswer =
  | {
    readonly kind: 'plugin';
    readonly plugin: PiPluginBuiltFile
  }
    | { readonly kind: 'no-build' }
    | {
      readonly kind: 'unreadable';
      readonly line: string
    };

/**
 The built file of every plugin of this repository, the folders whose manifest cannot be read, and whether the folder of plugin
 packages was there at all.

 @param mainCheckout - the checkout whose packages are the plugins Pi loads

 @returns the plugins that owe a build, the lines naming the ones no reader could read, and whether that folder was there

 @example
 ```ts
 const { plugins, lines, folderIsThere } = await pluginBuiltFilesIn({ mainCheckout: '/repo', },);
 ```
 */
async function pluginBuiltFilesIn({ mainCheckout, }: { readonly mainCheckout: string },): Promise<{
  readonly plugins: readonly PiPluginBuiltFile[];
  readonly lines: readonly string[];
  readonly folderIsThere: boolean;
}> {
  /**
   The folder every plugin package sits in.
   */
  const packagesFolder = join(
    mainCheckout,
    ...PI_PLUGIN_FOLDER_PARTS,
  );
  /**
   Every entry of that folder, which holds one folder per package, or nothing at all when the checkout has no such folder.
   */
  const entries = await entriesOf({ packagesFolder, },);
  if (entries === undefined) {
    return {
      plugins: [],
      lines: [],
      folderIsThere: false,
    };
  }
  /**
   Each package folder's answer, read at once because each answer is one small file and the answer for one folder owes nothing to
   another's.
   */
  const answers = await Promise.all(
    entries
      .filter(function isAFolder(entry,): boolean {
        return entry.isDirectory();
      },)
      .map(async function readOneFolder(entry,): Promise<ManifestAnswer> {
        /**
         The folder this package's own files live in.
         */
        const folder = join(
          packagesFolder,
          entry.name,
        );
        try {
          /**
           What this manifest asked Pi to load, when that is a file a build writes.
           */
          const built = builtFilesOfPluginFolder({
            name: entry.name,
            folder,
            manifestText: await readFile(
              join(
                folder,
                'package.json',
              ),
              'utf8',
            ),
          },);
          /**
           The package this folder owes a build for, when it owes one.
           */
          const plugin = built.at(0,);
          return plugin === undefined ? { kind: 'no-build', } : {
            kind: 'plugin',
            plugin,
          };
        }
        catch (error) {
          if (!(error instanceof PluginManifestUnreadableError)) {
            throw error;
          }
          return {
            kind: 'unreadable',
            line: lineOfAnUnreadableManifest({
              mainCheckout,
              name: entry.name,
              reason: caughtValueText(error,),
            },),
          };
        }
      },),
  );
  return {
    plugins: answers.flatMap(function pluginOf(answer: ManifestAnswer,): readonly PiPluginBuiltFile[] {
      return answer.kind === 'plugin' ? [answer.plugin,] : [];
    },),
    lines: answers.flatMap(function lineOf(answer: ManifestAnswer,): readonly string[] {
      return answer.kind === 'unreadable' ? [answer.line,] : [];
    },),
    folderIsThere: true,
  };
}

/**
 Reads what a folder holds, answering nothing when the folder is not there.

 A checkout of another shape has no folder of plugin packages and owes no built file, so a run must start there and say nothing
 about plugins. Every other answer is a fault the caller reports, which is what keeps a start from being refused by this work.

 @param packagesFolder - the folder every plugin package sits in

 @returns its entries, or nothing when it is not there

 @example
 ```ts
 const entries = await entriesOf({ packagesFolder: '/repo/package/pi-plugin', },);
 ```
 */
async function entriesOf({ packagesFolder, }: { readonly packagesFolder: string },): Promise<readonly Dirent[] | undefined> {
  try {
    return await readdir(
      packagesFolder,
      { withFileTypes: true, },
    );
  }
  catch (error) {
    if (!ABSENT_FOLDER_CODES.has(errorCodeOf(error,),)) {
      throw error;
    }
    return undefined;
  }
}

/**
 The commit the main checkout stands at.

 @param run - how a command is run

 @param mainCheckout - the checkout whose commit is asked for

 @returns the commit, or no commit when git did not answer one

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
},): Promise<{ readonly head?: string }> {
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
  return (answered.status === 0) && (head.length > 0) ? { head, } : {};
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
      'package',
      'pnpm-lock.yaml',
      'pnpm-workspace.yaml',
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
   Every plugin that owes a build, the lines naming the manifests no reader could read, and whether the folder of plugin packages was
   there at all.
   */
  const {
    plugins,
    lines: unreadable,
    folderIsThere,
  } = await pluginBuiltFilesIn({ mainCheckout, },);
  /**
   The commit the checkout stands at, without which no refresh knows what it would bring the files to.
   */
  const { head, } = await headOf({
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
    return {
      lines: unreadable,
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
  if (stampIsCurrentFor({
    recorded: record,
    head,
  },)) {
    return {
      lines: said,
      rebuilt: [],
      failed: [],
      current: true,
      head,
    };
  }
  /**
   Whether anything a bundle is made from moved since that record.
   */
  const moved = await bundleSourcesChanged({
    run,
    mainCheckout,
    recorded: record,
    to: head,
  },);
  if (!moved) {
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
    unreadable: said,
  },);
}

//endregion Bringing them up to date
