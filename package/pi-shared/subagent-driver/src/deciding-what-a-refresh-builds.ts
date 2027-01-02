/**
 What one start's refresh must build, decided from the checkout's record, the bytes its built files hold now, the commit the checkout
 stands at, and the two states a build there must refuse: a working tree that holds changes no commit covers, and an install that was
 not made from the checkout's lock file.

 This is the whole of the judgement, kept apart from the claiming and the building
 (`./bringing-the-built-files-of-the-pi-plugins-up-to-date.ts`), so a reader can see what a start decides without reading what it then
 does, and so the two states that must say why nothing was built live in one place.

 @module
 */

import type { RunCommand, } from './run-command.ts';
import {
  type BuiltFilesStamp,
  type PiPluginBuiltFile,
  lineOfAWorkingTreeThatCouldNotBeRead,
  lineOfAWorkingTreeWithChanges,
  lineOfAnInstallThatDoesNotMatchTheLock,
  lineOfAnUnreadableRecord,
  stampIsCurrentFor,
} from './built-files-of-the-pi-plugins.ts';
import type { WorkspacePackage, } from './a-workspace-package-of-a-manifest.ts';
import {
  changedBundleSourcePaths,
  installDiffersFromTheLock,
  workingTreeChangesIn,
} from './reading-the-main-checkout-before-a-refresh.ts';
import {
  changedInputsOf,
  pluginsWhoseInputsChanged,
} from './the-paths-a-pi-plugin-is-built-from.ts';
import {
  fingerprintOf,
  keepTheStamp,
  stampIn,
} from './the-record-and-the-claim-of-a-pi-plugins-refresh.ts';
import { builtFileStampsOf, } from './the-record-of-the-last-refresh-of-the-pi-plugins.ts';

//region What a start decides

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
 What this start must do with the built files.
 */
export type RefreshDecision = {
  /**
   The lines this start owes a reader before anything is built, in the order a reader needs them.
   */
  readonly lines: readonly string[];

  /**
   The plugins to build, which is empty when nothing is to be built.
   */
  readonly build: readonly PiPluginBuiltFile[];

  /**
   Whether every built file is the one this commit would produce, as far as the record and the disk can say.
   */
  readonly current: boolean;
};

/**
 The plugins whose built file is not the one the record says it left, which is a file no commit explains and so one no comparison of
 commits can bring up to date.

 @param plugins - the plugins the checkout owes a build for

 @param recorded - what the checkout's record says, which holds no stamp when the folder holds none

 @returns the plugins whose file differs from the record's, in the order the plugins were read

 @example
 ```ts
 const behind = await pluginsBehindTheRecord({ plugins, recorded, },);
 ```
 */
async function pluginsBehindTheRecord({
  plugins,
  recorded,
}: {
  readonly plugins: readonly PiPluginBuiltFile[];
  readonly recorded: { readonly stamp?: BuiltFilesStamp };
},): Promise<readonly PiPluginBuiltFile[]> {
  /**
   What every plugin's built file holds on disk now, read at once because each answer is one hash of one file.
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
   The stamp the record holds, when it holds one.
   */
  const { stamp, } = recorded;
  if (stamp === undefined) {
    return [];
  }
  return fingerprints
    .filter(function differsFromTheRecord(print: PluginFilePrint,): boolean {
      return stamp.files[print.plugin
        .name] !== print.fingerprint;
    },)
    .map(function pluginOf(print: PluginFilePrint,): PiPluginBuiltFile {
      return print.plugin;
    },);
}

/**
 Says whether the built files' metadata stamps differ from the ones the record holds.

 @param left - the stamps the record holds, absent when it holds none

 @param right - the stamps the built files give now

 @returns whether a record written with the right stamps would differ from the left ones

 @example
 ```ts
 const differ = stampsDiffer({ left: {}, right: {}, });
 ```
 */
function stampsDiffer({
  left,
  right,
}: {
  readonly left?: Readonly<Record<string, string>>;
  readonly right: Readonly<Record<string, string>>;
},): boolean {
  if (left === undefined) {
    return true;
  }
  /**
   The plugin names the record stamps.
   */
  const leftNames = Object.keys(left,);
  /**
   The plugin names the current stamps cover.
   */
  const rightNames = Object.keys(right,);
  if (leftNames.length !== rightNames.length) {
    return true;
  }
  return leftNames.some(function differs(name,) {
    return left[name] !== right[name];
  },);
}

/**
 Decides what this start must build, and says why nothing is built when nothing is.

 @param mainCheckout - the checkout whose built files Pi loads

 @param run - how a command is run

 @param plugins - the plugins the checkout owes a build for

 @param unreadable - the lines naming the manifests no reader could read

 @param head - the commit the checkout stands at

 @param workspacePackages - every workspace package of the checkout, keyed by its manifest name, which a changed path is followed
 through to the plugins built from it

 @returns the lines this start owes a reader, the plugins to build, and whether every file is the one this commit would produce

 @throws whatever a record or a command answers that this work did not expect, which the caller reports as one line

 @example
 ```ts
 const decision = await decideWhatTheRefreshBuilds({
   mainCheckout: '/repo',
   run,
   plugins,
   unreadable: [],
   head: 'cafef00d',
   workspacePackages,
 },);
 ```
 */
export async function decideWhatTheRefreshBuilds({
  mainCheckout,
  run,
  plugins,
  unreadable,
  head,
  workspacePackages,
}: {
  readonly mainCheckout: string;
  readonly run: RunCommand;
  readonly plugins: readonly PiPluginBuiltFile[];
  readonly unreadable: readonly string[];
  readonly head: string;
  readonly workspacePackages: ReadonlyMap<string, WorkspacePackage>;
},): Promise<RefreshDecision> {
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
  if (plugins.length === 0) {
    // A checkout whose package folder names no plugin owes no built file: the walk answered with no plugin at all, so there is nothing
    // to claim, build or record, and no reader is told a file is out of date when no file was owed. Before this branch the answer was
    // `current: false` with no line, which made a by-hand refresh of such a checkout exit 1 while printing that every file was current.
    return {
      lines: said,
      build: [],
      current: true,
    };
  }
  /**
   The plugins whose file the record does not name, which a build brings up to date whatever the commit says.
   */
  const behindTheRecord = await pluginsBehindTheRecord({
    plugins,
    recorded: record,
  },);
  /**
   Whether the record names the commit the checkout stands at, which says that nothing a bundle is made from moved since the last
   refresh.
   */
  const recordNamesTheCommit = stampIsCurrentFor({
    recorded: record,
    head,
  },);
  if (recordNamesTheCommit && (behindTheRecord.length === 0)) {
    /**
     The metadata stamps of the built files now, so a later start can ask its cheap question from the record without walking.
     */
    const stamps = await builtFileStampsOf({
      mainCheckout,
      plugins,
    },);
    /**
     The record's stamp.
     */
    const { stamp: recorded } = record;
    if (recorded !== undefined) {
      /**
       The stamps the record held and the fingerprints it names.
       */
      const {
        stamps: recordedStamps,
        files,
      } = recorded;
      /**
       Whether the stamps differ from the record's.
       */
      const differ = stampsDiffer({
        ...(recordedStamps === undefined ? {} : { left: recordedStamps, }),
        right: stamps,
      },);
      if (differ) {
        await keepTheStamp({
          mainCheckout,
          stamp: {
            head,
            refreshedAt: new Date().toISOString(),
            files,
            stamps,
          },
        },);
      }
    }
    return {
      lines: said,
      build: [],
      current: true,
    };
  }
  /**
   The paths a commit changed since that record, or nothing when every plugin must be treated as stale; a record naming this commit
   has no changed path.
   */
  const changedSinceRecord = recordNamesTheCommit
    ? {}
    : await changedBundleSourcePaths({
      run,
      mainCheckout,
      recorded: record,
      to: head,
    },);
  /**
   The plugins a changed path touches, or every plugin when the comparison could not say which paths moved.
   */
  const staleForChanges = recordNamesTheCommit
    ? []
    : ((changedSinceRecord.paths === undefined)
      ? plugins
      : pluginsWhoseInputsChanged({
        plugins,
        changedPaths: changedSinceRecord.paths,
        workspacePackages,
      },));
  /**
   The names of the plugins whose inputs changed or whose built file differs from the record, so none is built twice.
   */
  const toBuildNames: ReadonlySet<string> = new Set<string>([
    ...staleForChanges.map(function nameOf(plugin: PiPluginBuiltFile,): string {
      return plugin.name;
    },),
    ...behindTheRecord.map(function nameOf(plugin: PiPluginBuiltFile,): string {
      return plugin.name;
    },),
  ],);
  /**
   The plugins this start builds, in the order the checkout's folders were read.
   */
  const toBuild = plugins.filter(function isToBuild(plugin: PiPluginBuiltFile,): boolean {
    return toBuildNames.has(plugin.name,);
  },);
  if (toBuild.length === 0) {
    // A commit that touched no input a plugin is built from is recorded and nothing is built, so the next start asks nothing about
    // it.
    /**
     The metadata stamps of the built files now, which the record carries for a start's cheap question.
     */
    const stamps = await builtFileStampsOf({
      mainCheckout,
      plugins,
    },);
    await keepTheStamp({
      mainCheckout,
      stamp: {
        head,
        refreshedAt: new Date().toISOString(),
        files: record.stamp
          ?.files
          ?? {},
        stamps,
      },
    },);
    return {
      lines: said,
      build: [],
      current: true,
    };
  }
  /**
   The paths the checkout's working tree holds changes for, which a build there would put into every file it writes from them.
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
      build: [],
      current: false,
    };
  }
  /**
   How many of them a build of these plugins reads. The main checkout usually holds somebody's unfinished files somewhere under
   `package/`, and a plugin is not made from an article of the website.
   */
  const changedPaths = changedInputsOf({
    plugins: toBuild,
    changedPaths: workingTree.paths ?? [],
    workspacePackages,
  },)
    .length;
  /**
   The commit the record names, which the lines below report as what the files this start loads were built for.
   */
  const recordedHead = record.stamp
    ?.head;
  if (changedPaths > 0) {
    return {
      lines: [
        ...said,
        lineOfAWorkingTreeWithChanges({
          mainCheckout,
          changedPaths,
          ...(recordedHead === undefined ? {} : { recorded: recordedHead }),
        },),
      ],
      build: [],
      current: false,
    };
  }
  if (await installDiffersFromTheLock({ mainCheckout, },)) {
    return {
      lines: [
        ...said,
        lineOfAnInstallThatDoesNotMatchTheLock({
          mainCheckout,
          ...(recordedHead === undefined ? {} : { recorded: recordedHead }),
        },),
      ],
      build: [],
      current: false,
    };
  }
  return {
    lines: said,
    build: toBuild,
    current: false,
  };
}

//endregion What a start decides
