/**
 The plugin packages a checkout holds, and what each one asks Pi to load.

 A checkout of this repository holds one folder per plugin package below `package/pi-plugin`, and each package's `package.json` says
 which entry Pi loads. Reading that is the first thing a refresh does, before it reads the commit or claims the work
 (`./bringing-the-built-files-of-the-pi-plugins-up-to-date.ts`).

 A checkout of another shape holds no such folder and owes no built file, so a folder that is not there is an answer rather than a
 failure. Every other answer is left to the caller, which is where a start's promise that this work never refuses it is kept.

 @module
 */

import type { Dirent, } from 'node:fs';
import {
  readFile,
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { errorCodeOf, } from './error-code-of.ts';
import {
  builtFilesOfPluginFolder,
  type PiPluginBuiltFile,
  PluginManifestUnreadableError,
  PI_PLUGIN_FOLDER_PARTS,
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
 What reading a checkout's folder of plugin packages answered.
 */
export type PluginPackagesOfACheckout = {
  /**
   The plugins that owe a build, in the order their folders were read.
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
 Reads what a folder holds, answering no entries when the folder is not there.

 A checkout of another shape has no folder of plugin packages and owes no built file, so a run must start there and say nothing
 about plugins. Every other answer is a fault the caller reports, which is what keeps a start from being refused by this work.

 @param packagesFolder - the folder every plugin package sits in

 @returns its entries, or nothing when it is not there

 @example
 ```ts
 const { entries } = await entriesOf({ packagesFolder: '/repo/package/pi-plugin', },);
 ```
 */
async function entriesOf({ packagesFolder, }: { readonly packagesFolder: string },): Promise<FolderEntries> {
  try {
    return { entries: await readdir(
      packagesFolder,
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
 Reads the built file of every plugin of a checkout, the lines naming the folders whose manifest cannot be read, and whether the
 folder of plugin packages was there at all.

 @param mainCheckout - the checkout whose packages are the plugins Pi loads

 @returns the plugins that owe a build, the lines naming the ones no reader could read, and whether that folder was there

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
   The folder every plugin package sits in.
   */
  const packagesFolder = join(
    mainCheckout,
    ...PI_PLUGIN_FOLDER_PARTS,
  );
  /**
   Every entry of that folder, which holds one folder per package, or nothing at all when the checkout has no such folder.
   */
  const { entries, } = await entriesOf({ packagesFolder, },);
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

//endregion What one checkout holds
