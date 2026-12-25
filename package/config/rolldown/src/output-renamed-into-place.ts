/**
 The one wiring every flavor's config uses to put a build's files in place by renaming them there, so no file of the
 last build that this one makes again is ever absent. `atomic-output-dir.ts` holds the plugin that does the renaming.

 @module
 */

import { resolve, } from 'node:path';

import {
  atomicOutputDirectoryPlugin,
  stagingDirectoryFor,
} from './atomic-output-dir.ts';

import type {
  OutputOptions,
  Plugin,
} from 'rolldown';

/**
 Have a build put its files in place by renaming them there.

 The one wiring every flavor shares: the bundler writes into a staging directory beside the output directory with its own
 cleaning off, and {@link atomicOutputDirectoryPlugin} moves each file into place. The `cleanDir` the config asked for
 decides only whether the files this build did not make are removed once the new ones are there.

 @param output - output options as the config means them, `dir` naming the directory the files belong in

 @param stagingFolder - folder of its own inside the staging directory, for a build that shares its output directory with
 sibling configs

 @returns output options to hand the bundler, and the plugin to add to its plugins

 @example
 ```ts
 const placed = outputRenamedIntoPlace({ output: { dir: 'dist/client', cleanDir: true, }, },);
 defineConfig({ input: ['./src/client.ts',], plugins: [placed.plugin,], output: placed.output, },);
 ```
 */
export function outputRenamedIntoPlace({
  output,
  stagingFolder,
}: {
  readonly output: OutputOptions & { readonly dir: string; };
  readonly stagingFolder?: string;
},): {
  readonly output: OutputOptions;
  readonly plugin: Plugin;
} {
  /**
   Directory the build's files must be reachable at when it settles.

   Absolute, because the staging directory is judged against it and a rename reaches only paths of one filesystem.
   */
  const finalDirectory = resolve(output.dir,);
  /**
   What names the staging folder, to the plugin and to the staging directory alike.
   */
  const staged = {
    finalDirectory,
    ...stagingFolder === undefined ? {} : { stagingFolder, },
  };
  return {
    output: {
      ...output,
      dir: stagingDirectoryFor(staged,),
      cleanDir: false,
    },
    plugin: atomicOutputDirectoryPlugin({
      ...staged,
      removeStaleFiles: output.cleanDir === true,
    },),
  };
}
