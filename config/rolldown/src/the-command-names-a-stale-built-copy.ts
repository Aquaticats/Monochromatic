/**
 Makes each command entry chunk of a published package name the stale copy it runs when its source has moved.

 A published package cannot point `bin` at TypeScript source: Node refuses TypeScript under `node_modules`,
 and the private registry's publisher refuses a package whose every command names source
 (`package/config/pnpr/README.md`). Its command therefore keeps starting a built copy.
 The build records a digest of the package's own source modules in that copy, and the copy compares
 the digest with the source files beside it at start. The comparison is silent when the package was
 installed without its source, and otherwise warns on standard error, naming the built file and the
 build task that refreshes it, while the command goes on with the old copy.

 @module
 */

import {
  join,
  resolve,
  sep,
} from 'node:path';

import type {
  Plugin,
} from 'rolldown';

import { readBinTargetPaths, } from './bin-shebang.ts';
import { rebuildCommandOf, } from './the-command-names-a-stale-built-copy-build-task.ts';
import {
  codeWithGuard,
  guardCodeFor,
} from './the-command-names-a-stale-built-copy-guard-code.ts';
import {
  sourceDigestOf,
  sourceInputsOfModules,
  sourceSpecifierFromBuiltFile,
} from './the-command-names-a-stale-built-copy-source-inputs.ts';

export { STALE_BUILT_COPY_MARKER, } from './the-command-names-a-stale-built-copy-guard-code.ts';

//region Constants and types

/**
 Build output folder every Node flavor writes.
 */
const DEFAULT_OUTPUT_DIR = 'dist/final/node';

/**
 Fields of one emitted chunk this plugin reads.
 */
type BuiltBundleEntry = {
  readonly type?: string;
  code?: string;
  readonly moduleIds?: readonly string[];
};

/**
 One emitted command chunk paired with its output file name.
 */
type GuardedChunk = {
  readonly fileName: string;
  readonly entry: BuiltBundleEntry;
};

//endregion Constants and types

//region Reading chunks

/**
 Says whether a bundle entry is a chunk this plugin may guard.

 @param entry - one value of the emitted bundle, of unknown shape

 @returns whether the entry is a chunk

 @example
 ```ts
 const isChunk = isChunkEntry(bundle['cli.mjs']);
 ```
 */
function isChunkEntry(entry: unknown,): entry is BuiltBundleEntry {
  if (((typeof entry) !== 'object') || (entry === null))
    return false;
  return ((entry as { readonly type?: string; }).type === 'chunk');
}

/**
 Names the module ids of every chunk the build emitted.

 @param bundle - emitted bundle, keyed by output file name

 @returns every module id any chunk bundled

 @example
 ```ts
 const ids = moduleIdsOfBundle({ bundle });
 ```
 */
function moduleIdsOfBundle({ bundle, }: { readonly bundle: Readonly<Record<string, unknown>>; },): readonly string[] {
  /**
   Module ids collected from every chunk.
   */
  const moduleIds: string[] = [];
  for (const entry of Object.values(bundle,)) {
    if (!isChunkEntry(entry,))
      continue;
    for (const moduleId of entry.moduleIds ?? [])
      moduleIds.push(moduleId,);
  }
  return moduleIds;
}

//endregion Reading chunks

/**
 Guards every bin-targeted entry chunk of a Node build with the start-time stale-copy warning.

 The manifest's `bin` names the built command, so the shared shebang plugin has already added a
 shebang where the chunk lacks one; the guard goes after it. When the chunk's package source is
 beside the build, the command compares the digest the build recorded with the source at start;
 when the package was installed without its source, the guard reads none and stays silent.

 @param outputDir - build output directory relative to the package folder

 @param packageDir - package folder, absolute or relative to the build's working folder

 @param rebuildCommand - command the warning names; derived from the workspace root when omitted

 @returns rolldown plugin prepending the stale-copy guard to bin-targeted chunk code

 @throws Error during `generateBundle` when a bin chunk bundled no file of its own package, or when no workspace root stands above `packageDir` and no rebuild command was given

 @example
 ```ts
 const config = nodeConfig({ extraPlugins: [theCommandNamesAStaleBuiltCopyPlugin()] });
 ```
 */
export function theCommandNamesAStaleBuiltCopyPlugin({
  outputDir = DEFAULT_OUTPUT_DIR,
  packageDir = process.cwd(),
  rebuildCommand,
}: {
  readonly outputDir?: string;
  readonly packageDir?: string;
  readonly rebuildCommand?: string;
} = {},): Plugin {
  /**
   Absolute package folder, which the guard's source list is taken against.
   */
  const packageRoot = resolve(packageDir,);
  return {
    name: 'monochromatic:the-command-names-a-stale-built-copy',

    /**
     Adds the guard to every entry chunk the manifest's `bin` names.

     @param bundle - emitted bundle, keyed by output file name

     @throws Error when a bin chunk bundled no own source file or when the rebuild command cannot be derived
     */
    async generateBundle(
      _options: unknown,
      bundle: Record<string, unknown>,
    ): Promise<void> {
      /**
       Absolute paths the manifest's bin names.
       */
      const binTargets = new Set((await readBinTargetPaths({ packageDir: packageRoot, }))
        .map(function toAbsolute(target,) {
          return resolve(
            packageRoot,
            target,
          );
        },),);
      if (binTargets.size === 0)
        return;
      /**
       Absolute directory this build writes under.
       */
      const outputRoot = resolve(
        packageRoot,
        outputDir,
      );
      if (![...binTargets,].some(function isUnderOutputRoot(target,) {
        return target.startsWith(`${outputRoot}${sep}`,);
      },))
        return;
      /**
       Command the warning tells a person to run; derived once when it was not supplied.
       */
      const taskCommand = rebuildCommand ?? await rebuildCommandOf({ packageDir: packageRoot, });
      /**
       Package source files every chunk the build emitted bundled, which one guard covers.
       */
      const inputs = await sourceInputsOfModules({
        moduleIds: moduleIdsOfBundle({ bundle, },),
        packageDir: packageRoot,
      },);
      /**
       Emitted command chunks paired with their file names, whose code the guard replaces.
       */
      const guardedChunks = Object.entries(bundle,)
        .flatMap(function toGuarded([fileName, entry,]): readonly GuardedChunk[] {
          if (!isChunkEntry(entry,))
            return [];
          if (!binTargets.has(resolve(
            packageRoot,
            outputDir,
            fileName,
          ),))
            return [];
          return [{
            fileName,
            entry,
          },];
        },);
      /**
       Guard text for each command chunk, built before any chunk is changed.
       */
      const guards = await Promise.all(guardedChunks.map(async function guardOf({
        fileName,
      }: { readonly fileName: string; },) {
        /**
         Built file's path below the package folder.
         */
        const builtFile = join(
          outputDir,
          fileName,
        );
        if (inputs.length === 0) {
          throw new Error(
            `the build emitted the command chunk ${builtFile} with no source file of ${packageRoot} in it, so no stale copy could be named when it runs`,
          );
        }
        /**
         Source specifiers relative to the built file, in the same order as the inputs.
         */
        const specifiers = inputs.map(function toSpecifier(absoluteFile,) {
          return sourceSpecifierFromBuiltFile({
            builtFile,
            packageDir: packageRoot,
            absoluteFile,
          },);
        },);
        /**
         Digest over the source inputs, which the guard compares with the source at start.
         */
        const { digest, } = await sourceDigestOf({
          absoluteFiles: inputs,
          specifiers,
        },);
        return guardCodeFor({
          specifiers,
          digest,
          rebuildCommand: taskCommand,
        },);
      },),);
      for (const [index, chunk,] of guardedChunks.entries()) {
        /**
         Emitted chunk the guard is written into.
         */
        const { entry, } = chunk;
        /**
         Code the bundler emitted before the guard.
         */
        const currentCode = entry.code ?? '';
        entry.code = codeWithGuard({
          code: currentCode,
          guard: guards[index] ?? '',
        },);
      }
    },
  };
}
