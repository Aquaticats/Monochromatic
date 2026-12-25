/**
 Puts a build's output in place by renaming it there, never by deleting it first.
 `output-renamed-into-place.ts` is how every flavor's config asks for it.

 Rolldown's `output.cleanDir` deletes every file of the output directory at the start of its
 write phase, and writes each one again after the render phase,
 so every path under that directory is absent for the whole phase
 (issue 6668:
 an `mvm` started in that window ended with
 `Error: Cannot find module '<checkout>/package/mvm/cli/dist/final/node/cli.mjs'`,
 and `package/mvm/cli/dist/final/node/cli.mjs` is what the `node_modules/.bin/mvm` shim an
 older install wrote runs).
 A file written in place also shows a reader its first bytes before its last ones.

 This plugin takes the cleaning away from the bundler and does the replacement itself:
 each build writes into a staging directory of its own beside the output directory,
 and one rename per file moves each into place, so the name a reader opens always resolves
 to one whole file,
 either the previous build's or this build's.
 What no build emits any more is removed after the new files are in place,
 which keeps the end state `cleanDir` produced:
 the consumer turns that removal off the same way it turned `cleanDir` off.

 @module
 */

import {
  mkdir,
  rm,
} from 'node:fs/promises';

import {
  moveFilesIntoPlace,
  removeFilesNotKept,
} from './move-files-into-place.ts';
import { removeStagingOfEndedBuilds, } from './staging-directory-of-one-build.ts';

import type {
  NormalizedOutputOptions,
  Plugin,
} from 'rolldown';

//region The plugin's name

/**
 Name this plugin carries, which a test or a consumer names when it looks for the plugin.
 */
export const ATOMIC_OUTPUT_DIRECTORY_PLUGIN_NAME = 'monochromatic:atomic-output-directory';

//endregion The plugin's name

//region The emitted bundle

/**
 Fields of one emitted entry this plugin reads.
 */
type EmittedEntry = {
  readonly type?: string;
  readonly isEntry?: boolean;
};

/**
 The emitted bundle, keyed by output-directory-relative file name.
 */
type EmittedBundle = Readonly<Record<string, EmittedEntry>>;

/**
 Names of the chunks that are build entries rather than shared chunks.

 @param bundle - The emitted bundle

 @returns File names a reader may import directly

 @example
 ```ts
 entryFileNames({ bundle: { 'cli.mjs': { type: 'chunk', isEntry: true } } });
 ```
 */
function entryFileNames({ bundle, }: {
  readonly bundle: EmittedBundle;
},): ReadonlySet<string> {
  return new Set(Object.entries(bundle,)
    .filter(function isEntryChunk([, entry,]: readonly [
      string,
      EmittedEntry,
    ],): boolean {
      return (entry.type === 'chunk') && (entry.isEntry === true);
    },)
    .map(function nameOf([fileName,]: readonly [
      string,
      EmittedEntry,
    ],): string {
      return fileName;
    },));
}

//endregion The emitted bundle

//region The plugin

/**
 Rolldown plugin that writes nothing over an existing output file and deletes nothing before it
 has the file to put there.

 The build's `output.dir` points at a directory of its own (`staging-directory-of-one-build.ts`); this plugin renames each
 emitted file from there into the output directory in `writeBundle`, so every path the directory holds resolves to
 one whole file at every instant of a build.

 @param finalDirectory - Directory the build's files must be reachable at when it settles

 @param stagingDirectory - Directory the bundler writes this build's files into

 @param removeStaleFiles - Whether files this build did not emit are removed afterwards, which a
 consumer asked for by leaving the output directory cleaning on

 @returns Rolldown plugin staging the build's output and renaming it into place

 @example
 ```ts
 const finalDirectory = '/repo/package/x/dist/final/node';
 plugins: [atomicOutputDirectoryPlugin({
   finalDirectory,
   stagingDirectory: stagingDirectoryFor({ finalDirectory }),
   removeStaleFiles: true,
 })];
 ```
 */
export function atomicOutputDirectoryPlugin({
  finalDirectory,
  stagingDirectory,
  removeStaleFiles,
}: {
  readonly finalDirectory: string;
  readonly stagingDirectory: string;
  readonly removeStaleFiles: boolean;
},): Plugin {
  return {
    name: ATOMIC_OUTPUT_DIRECTORY_PLUGIN_NAME,

    /**
     Make this build's staging directory, empty, and remove those of builds that ended without moving theirs.
     */
    async buildStart(): Promise<void> {
      await rm(
        stagingDirectory,
        {
          force: true,
          recursive: true,
        },
      );
      await mkdir(
        stagingDirectory,
        { recursive: true, },
      );
      await removeStagingOfEndedBuilds({ finalDirectory, },);
    },

    writeBundle: {
      // `writeBundle` hooks run as one parallel batch, and the shared executable-bit plugin
      // chmods a staged file in its own hook; a rename that raced it would leave that file
      // without the bit or fail the build. The `post` group runs once the plain hooks have
      // settled, which makes this rename the build's final act of writing.
      order: 'post',

      /**
       Rename this build's files into the output directory.

       @param bundle - The emitted bundle, which names the files the move takes

       @throws Error when a staged file cannot be renamed into place
       */
      async handler(
        _options: NormalizedOutputOptions,
        bundle: EmittedBundle,
      ): Promise<void> {
        /**
         Every file name this build emitted.
         */
        const fileNames = Object.keys(bundle,);
        /**
         File names whose chunk a reader imports directly.
         */
        const entries = entryFileNames({ bundle, },);
        // Shared chunks and assets go first and entry chunks last, so a reader that opens an entry
        // while the move runs finds the files its imports name already in place.
        await moveFilesIntoPlace({
          from: stagingDirectory,
          into: finalDirectory,
          names: fileNames,
          movedLast: function isEntry(fileName: string,): boolean {
            return entries.has(fileName,);
          },
        },);
        if (removeStaleFiles) {
          await removeFilesNotKept({
            folder: finalDirectory,
            kept: new Set(fileNames,),
          },);
        }
        await rm(
          stagingDirectory,
          {
            force: true,
            recursive: true,
          },
        );
      },
    },
  };
}

//endregion The plugin
