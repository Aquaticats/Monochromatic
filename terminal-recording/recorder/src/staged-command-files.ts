/**
 Building the container paths of the command files a package's recording stages.

 A replay masks line and column positions only in these files, never in other
 staged files or in messages that merely contain numbers.
 */

import {
  posix,
} from 'node:path';

import {
  INVENTED_IDENTITY,
} from './environment-arguments.ts';
import {
  packageNameOf,
} from './package-manifest-dependencies.ts';
import type {
  ReplayManifest,
} from './replay-manifest.ts';
import {
  stagedCommandNames,
} from './staged-command-names.ts';

/**
 Folder inside the recording container holding commands staged on `PATH`.
 */
const STAGED_COMMAND_BIN_DIRECTORY = '/recording/input/bin';

/**
 Container paths of the command files staged for a package's recording.

 @param manifest - validated recordings manifest

 @param packageDirectory - host package folder whose manifest names an installed package

 @returns absolute container paths of the staged command files

 @example
 ```ts
 const files = await stagedCommandFilesOf({
   manifest: { command: 'demo', entry: 'dist/cli.mjs', build: [] },
   packageDirectory: 'package/demo/cli',
 });
 // ['/recording/input/bin/demo']
 ```
 */
export async function stagedCommandFilesOf({
  manifest,
  packageDirectory,
}: {
  readonly manifest: ReplayManifest;
  readonly packageDirectory: string;
},): Promise<readonly string[]> {
  if (manifest.installInHome === true) {
    /**
     Package name from the installed package manifest.
     */
    const packageName = await packageNameOf(packageDirectory,);
    /**
     Installed home path of the built entry.
     */
    const installedEntry = posix.join(
      INVENTED_IDENTITY.home,
      'node_modules',
      packageName,
      manifest.entry,
    );
    return [installedEntry,];
  }
  /**
   Staged command names under the input bin folder.
   */
  const names = stagedCommandNames({
    commandName: manifest.command,
    ...manifest.aliases === undefined ? {} : { commandAliases: manifest.aliases, },
  },);
  return names.map(function stagedCommandFile(name,): string {
    return posix.join(
      STAGED_COMMAND_BIN_DIRECTORY,
      name,
    );
  },);
}
