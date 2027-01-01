/**
 The plugin packages a checkout holds, and what each one asks Pi to load.

 Pi loads a plugin from the folder a settings entry names, and the folder says what to load in its own `package.json`
 (`pi.extensions`; the installed `@earendil-works/pi-coding-agent`, `dist/core/extensions/loader.js`, `resolveExtensionEntries`). This
 repository keeps its packages below `package/`, so a checkout's plugin packages are the packages below `package/` whose manifest names
 a built entry, wherever in that folder they lie: `package/pi-plugin/statusline` and `package/search-fetch/pi-plugin` alike. Reading
 those manifests, and not one folder's listing, is what decides which files a refresh owes, because a plugin Pi loads from a folder the
 refresh never reads is one whose built file no start brings up to date.

 Reading the account's Pi settings would name the same folders, and this does not: a checkout's manifests are the checkout's own record
 of what it publishes to Pi, they answer the same question for a checkout other than the account's, and no file of the account's
 configuration is opened on a start's path.

 A checkout of another shape holds no `package/` folder and owes no built file, so a folder that is not there is an answer rather than a
 failure. Every other answer is left to the caller, which is where a start's promise that this work never refuses it is kept.

 @module
 */

import type { Dirent, } from 'node:fs';
import {
  readFile,
  readdir,
} from 'node:fs/promises';
import {
  join,
  relative,
  sep,
} from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { errorCodeOf, } from './error-code-of.ts';
import {
  type WorkspacePackage,
  workspacePackageOfManifest,
} from './a-workspace-package-of-a-manifest.ts';
import {
  builtFilesOfPluginFolder,
  type PiPluginBuiltFile,
  MANIFEST_FILE_NAME,
  PluginManifestUnreadableError,
  PLUGIN_SEARCH_ROOT_PARTS,
  lineOfAnUnreadableManifest,
} from './built-files-of-the-pi-plugins.ts';

//region Constants

/**
 The codes the operating system answers a path that is not there, which is a checkout of another shape: the path is missing, or its
 parent is not a folder. Every other answer is a fault the caller reports rather than one this module reads as an empty folder.
 */
const ABSENT_FOLDER_CODES: ReadonlySet<string> = new Set<string>([
  'ENOENT',
  'ENOTDIR',
]);

/**
 The names of the folders a walk of `package/` never enters, because they hold installed dependencies or another tool's state and never
 a package of this repository.
 */
const FOLDERS_A_WALK_SKIPS: ReadonlySet<string> = new Set<string>(['node_modules',],);

/**
 How many folders below `package/` a walk enters before it stops, measured from the search root, which only keeps a damaged tree from
 walking forever: the folders a walk enters are decided by where a manifest is, not by depth, because a package of this repository sits
 two folders down (`package/<category>/<name>`) and nothing says a deeper one could not, while a package's own `src/` tree holds
 thousands of folders no package sits in.
 */
const SEARCH_DEPTH = 6;

//endregion Constants

//region What one checkout holds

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
 What reading one folder's manifest answered: what Pi loads from it, and the workspace package record when its manifest named one.
 */
type FolderAnswer = {
  /**
   What this folder asked Pi to load, or the line naming its unreadable manifest.
   */
  readonly answer: ManifestAnswer;

  /**
   The workspace package the manifest declared, absent when the manifest named none or could not be read.
   */
  readonly workspacePackage?: WorkspacePackage;
};

/**
 What reading a checkout's plugin packages answered.
 */
export type PluginPackagesOfACheckout = {
  /**
   The plugins that owe a build, in the order of the folders they sit in.
   */
  readonly plugins: readonly PiPluginBuiltFile[];

  /**
   The lines naming the manifests no reader could read, in the order their folders were read.
   */
  readonly lines: readonly string[];

  /**
   Whether the folder of plugin packages was there at all, which says whether this checkout owes any built file.
   */
  readonly folderIsThere: boolean;

  /**
   Every workspace package the walk read, keyed by its manifest name, which a plugin's input folders are followed through.
   */
  readonly workspacePackages: ReadonlyMap<string, WorkspacePackage>;
};

/**
 What reading a folder answered: the entries it holds, or nothing when it is not there.
 */
type FolderEntries = {
  /**
   Every entry the folder holds, absent when the folder is not there.
   */
  readonly entries?: readonly Dirent[];
};

/**
 One folder a walk still has to read, and how far below the search root it lies.
 */
type FolderToRead = {
  /**
   The folder's own path.
   */
  readonly folder: string;

  /**
   How many folders below the search root it lies, which bounds the walk.
   */
  readonly depth: number;
};

/**
 Reads what a folder holds, answering no entries when the folder is not there.

 A checkout of another shape has no folder of plugin packages and owes no built file, so a run must start there and say nothing
 about plugins. Every other answer is a fault the caller reports, which is what keeps a start from being refused by this work.

 @param folder - the folder to read

 @returns its entries, or nothing when it is not there

 @example
 ```ts
 const { entries } = await entriesOf({ folder: '/repo/package', },);
 ```
 */
async function entriesOf({ folder, }: { readonly folder: string },): Promise<FolderEntries> {
  try {
    return { entries: await readdir(
      folder,
      { withFileTypes: true, },
    ), };
  }
  catch (error) {
    if (!ABSENT_FOLDER_CODES.has(errorCodeOf(error,),)) {
      throw error;
    }
    return {};
  }
}

/**
 The folder a checkout's plugin packages are found below, as a line or a record names it: forward slashes, whatever the platform's own
 separator is.

 @param mainCheckout - the checkout the folder belongs to

 @param folder - a package folder of that checkout

 @returns the package's folder below the checkout

 @example
 ```ts
 const name = nameOfPluginFolder({ mainCheckout: '/repo', folder: '/repo/package/pi-plugin/statusline', },);
 ```
 */
function nameOfPluginFolder({
  mainCheckout,
  folder,
}: {
  readonly mainCheckout: string;
  readonly folder: string;
},): string {
  return relative(
    mainCheckout,
    folder,
  )
    .split(sep,)
    .join('/',);
}

/**
 Reads what one plugin folder asks Pi to load, and answers a line instead when no reader can read its manifest.

 @param mainCheckout - the checkout the folder belongs to, which the line of an unreadable manifest names

 @param folder - the package folder

 @param manifestText - the text of that folder's `package.json`

 @returns the plugin this folder owes a build for, or the answer that it owes none or that its manifest cannot be read

 @throws whatever a reader answers that is neither a manifest it cannot read nor one it can, which the caller reports

 @example
 ```ts
 const answer = await manifestAnswerOf({ mainCheckout: '/repo', folder, manifestText, },);
 ```
 */
function manifestAnswerOf({
  mainCheckout,
  folder,
  manifestText,
}: {
  readonly mainCheckout: string;
  readonly folder: string;
  readonly manifestText: string;
},): ManifestAnswer {
  try {
    /**
     What this manifest asked Pi to load, when that is a file a build writes.
     */
    const built = builtFilesOfPluginFolder({
      name: nameOfPluginFolder({
        mainCheckout,
        folder,
      },),
      folder,
      manifestText,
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
        folder,
        reason: caughtValueText(error,),
      },),
    };
  }
}

/**
 What a manifest holds, or why this process may not read it.

 A manifest that is there and cannot be read is told apart from one that is not there by the operating system's own answer, and both
 leave the walk with a line rather than a folder it treats as one of another shape.

 @param folder - the package folder whose manifest is read

 @param manifestName - the name of the file to read, which the folder's own listing gave

 @returns the text, or why it could not be read

 @example
 ```ts
 const { text } = await textOfAManifest({ folder: '/repo/package/pi-plugin/x', manifestName: 'package.json', },);
 ```
 */
async function textOfAManifest({
  folder,
  manifestName,
}: {
  readonly folder: string;
  readonly manifestName: string;
},): Promise<{
  readonly text?: string;
  readonly problem?: string;
}> {
  try {
    return { text: await readFile(
      join(
        folder,
        manifestName,
      ),
      'utf8',
    ), };
  }
  catch (error) {
    return { problem: caughtValueText(error,), };
  }
}

/**
 Reads one folder's manifest and answers what Pi would load from it, or a line when no reader can read the manifest at all.

 A manifest this process may not read is one whose plugin it cannot name, so the answer is a line and not a folder the walk treats as one
 of another shape: "no manifest" and "a manifest I may not read" are told apart by the operating system's own answer.

 @param mainCheckout - the checkout the folder belongs to

 @param folder - the package folder whose manifest is read

 @param manifestName - the name of the file to read, which the folder's own listing gave

 @returns the plugin the folder owes a build for, or the answer that it owes none or that its manifest cannot be read

 @example
 ```ts
 const answer = await answerOfFolder({ mainCheckout: '/repo', folder, manifestName: 'package.json', },);
 ```
 */
async function answerOfFolder({
  mainCheckout,
  folder,
  manifestName,
}: {
  readonly mainCheckout: string;
  readonly folder: string;
  readonly manifestName: string;
},): Promise<FolderAnswer> {
  /**
   What the manifest holds, or why this process may not read it.
   */
  const read = await textOfAManifest({
    folder,
    manifestName,
  },);
  if (read.text === undefined) {
    return {
      answer: {
        kind: 'unreadable',
        line: lineOfAnUnreadableManifest({
          folder,
          reason: read.problem ?? 'the reader gave no reason',
        },),
      },
    };
  }
  /**
   The package folder below the checkout, which the workspace package record carries.
   */
  const folderName = nameOfPluginFolder({
    mainCheckout,
    folder,
  },);
  /**
   The workspace package the manifest declares, absent when it names none.
   */
  const { workspacePackage, } = workspacePackageOfManifest({
    folder: folderName,
    manifestText: read.text,
  },);
  return {
    answer: manifestAnswerOf({
      mainCheckout,
      folder,
      manifestText: read.text,
    },),
    ...(workspacePackage === undefined ? {} : { workspacePackage, }),
  };
}

/**
 Reads the built file of every plugin of a checkout, the lines naming the folders whose manifest cannot be read, and whether the
 folder of plugin packages was there at all.

 The walk reads every `package.json` below `package/`, and each one that names a built entry is a plugin Pi loads, wherever in that
 folder it lies.

 @param mainCheckout - the checkout whose packages are the plugins Pi loads

 @returns the plugins that owe a build, in the order of their folders' names, the lines naming the ones no reader could read, and
 whether that folder was there

 @throws whatever reading the folder answers that is neither an entry nor a folder that is not there, which the caller reports

 @example
 ```ts
 const packages = await pluginPackagesOfACheckout({ mainCheckout: '/repo', },);
 ```
 */
export async function pluginPackagesOfACheckout({
  mainCheckout,
}: {
  readonly mainCheckout: string;
},): Promise<PluginPackagesOfACheckout> {
  /**
   The folder every package of this repository sits in.
   */
  const searchRoot = join(
    mainCheckout,
    ...PLUGIN_SEARCH_ROOT_PARTS,
  );
  /**
   The folders this walk still has to read, which starts at the search root and grows by the folders below each one read.
   */
  const toRead: FolderToRead[] = [{
    folder: searchRoot,
    depth: 0,
  },];
  /**
   What every manifest read so far answered, in the order the folders were read.
   */
  const answers: ManifestAnswer[] = [];
  /**
   Every workspace package read so far, keyed by its manifest name, which a plugin's input folders are followed through.
   */
  const workspacePackages = new Map<string, WorkspacePackage>();
  /**
   How many folders below the search root the walk entered, which tells a checkout of this shape from one of another.
   */
  const walked: { folders: number } = { folders: 0, };
  while (toRead.length > 0) {
    /**
     The next folder to read.
     */
    const next = toRead.pop();
    if (next === undefined) {
      break;
    }
    /**
     What it holds, or nothing when it is not there.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- a folder is read, then its manifest, then the folders beside it: the walk has one order and each step needs the one before; see doc/lint/sequential-awaits.md
    const { entries, } = await entriesOf({ folder: next.folder, },);
    if (entries === undefined) {
      continue;
    }
    walked.folders += 1;
    /**
     The manifest it holds, when it holds one.
     */
    const manifest = entries.find(function isTheManifest(entry: Dirent,): boolean {
      return entry.isFile() && (entry.name === MANIFEST_FILE_NAME);
    },);
    if (manifest !== undefined) {
      /* oxlint-disable eslint/no-await-in-loop -- a folder is read, then its manifest, then the folders beside it: the walk has one order and each step needs the one before; see doc/lint/sequential-awaits.md */
      /**
       What this folder's manifest answered about Pi and about the workspace package it declares.
       */
      const folderAnswer = await answerOfFolder({
        mainCheckout,
        folder: next.folder,
        manifestName: manifest.name,
      },);
      /* oxlint-enable eslint/no-await-in-loop */
      answers.push(folderAnswer.answer,);
      if (folderAnswer.workspacePackage !== undefined) {
        /**
         The workspace package this folder declared.
         */
        const { workspacePackage, } = folderAnswer;
        workspacePackages.set(
          workspacePackage.name,
          workspacePackage,
        );
      }
      // A folder that holds a manifest is a package, and what lies below a package is its sources: a walk that entered them would read
      // thousands of folders that hold no package and make every start pay for them.
      continue;
    }
    if (next.depth >= SEARCH_DEPTH) {
      continue;
    }
    for (const entry of entries) {
      if (!entry.isDirectory()) {
        continue;
      }
      if (FOLDERS_A_WALK_SKIPS.has(entry.name,)
        || entry.name
          .startsWith('.',)) {
        continue;
      }
      toRead.push({
        folder: join(
          next.folder,
          entry.name,
        ),
        depth: next.depth + 1,
      },);
    }
  }
  return {
    // Sorted by the folder each plugin sits in, so two starts read the same list in the same order whatever order the file system
    // hands a folder's entries back in, and the line and the record a reader compares do not move under them.
    plugins: answers
      .flatMap(function pluginOf(answer: ManifestAnswer,): readonly PiPluginBuiltFile[] {
        return answer.kind === 'plugin' ? [answer.plugin,] : [];
      },)
      .toSorted(function byName(
        left: PiPluginBuiltFile,
        right: PiPluginBuiltFile,
      ): number {
        return left.name
          .localeCompare(right.name,);
      },),
    lines: answers
      .flatMap(function lineOf(answer: ManifestAnswer,): readonly string[] {
        return answer.kind === 'unreadable' ? [answer.line,] : [];
      },),
    folderIsThere: walked.folders > 0,
    workspacePackages,
  };
}

//endregion What one checkout holds
