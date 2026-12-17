/**
 Writes a launcher in place of each command entry chunk a Node build emits, so a
 `node_modules/.bin` shim an older install wrote still reaches the TypeScript source beside the build.

 The manifest's `bin` names the source and a fresh install writes a shim that reaches it directly.
 A shim written before that change still names the built path the manifest used to name, so the build
 writes a launcher there too: a shebang, comments, and one import of the source. Nothing executes an
 older copy through such a file, and the package's build task refreshes it.

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  dirname,
  isAbsolute,
  join,
  relative,
  resolve,
} from 'node:path';

import type { Plugin, } from 'rolldown';

import { injectNodeShebang, } from './bin-shebang.ts';

//region Constants and types

/**
 Comment the build writes into every launcher, which a control reads to tell a launcher from a bundle.
 */
export const COMMAND_RUNS_THE_SOURCE_BESIDE_IT_MARKER = 'monochromatic:the-command-runs-the-source-beside-it';

/**
 Shebang every launcher starts with, because a kernel runs the file through its own interpreter.
 */
const NODE_SHEBANG = '#!/usr/bin/env node';

/**
 Manifest file that names the files a command starts.
 */
const PACKAGE_MANIFEST_FILE = 'package.json';

/**
 Fields of one emitted bundle entry this plugin reads.
 */
type BuiltBundleEntry = {
  readonly type?: string;
  code?: string;
  readonly exports?: readonly string[];
  readonly facadeModuleId?: string;
};

/**
 Manifest shape this plugin reads.
 */
type PackageManifest = {
  readonly bin?: unknown;
  readonly publishConfig?: unknown;
};

/**
 One command target declared by a manifest field.
 */
type DeclaredCommandTarget = {
  /**
   Command key, or empty string for a string-shaped field.
   */
  readonly command: string;
  /**
   Absolute path the target names.
   */
  readonly target: string;
};

//endregion Constants and types

//region Reading a manifest and a chunk

/**
 Says whether a bundle entry is a chunk this plugin may replace.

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
  return ((entry as BuiltBundleEntry).type === 'chunk');
}

/**
 Reads the parsed manifest object from the package folder.

 @param packageDir - absolute package folder

 @returns parsed manifest object

 @throws Error when the manifest is not a JSON object

 @example
 ```ts
 const manifest = await readManifest({ packageDir: '/repo/package/x/cli' });
 ```
 */
async function readManifest({ packageDir, }: { readonly packageDir: string; },): Promise<PackageManifest> {
  /**
   Manifest text read from disk.
   */
  const manifestText = await readFile(
    join(
      packageDir,
      PACKAGE_MANIFEST_FILE,
    ),
    'utf8',
  );
  /**
   Parsed manifest, untrusted until narrowed.
   */
  const manifest: unknown = JSON.parse(manifestText,);
  if (((typeof manifest) !== 'object') || (manifest === null))
    throw new Error(`${join(
      packageDir,
      PACKAGE_MANIFEST_FILE,
    )} must parse to an object`,);
  return manifest as PackageManifest;
}

/**
 Resolves one manifest bin-shaped field to its command targets.

 @param value - value of a `bin` or `publishConfig.bin` field

 @param field - dotted field name used in diagnostics

 @param packageDir - absolute package folder

 @returns absolute target paths in declaration order

 @throws Error when the field is not a string, an object, or holds a non-string target

 @example
 ```ts
 const targets = declaredCommandTargets({ value: { cli: 'src/cli.ts' }, field: 'bin', packageDir: '/repo/package/x/cli' });
 ```
 */
function declaredCommandTargets({
  value,
  field,
  packageDir,
}: {
  readonly value: unknown;
  readonly field: string;
  readonly packageDir: string;
},): readonly DeclaredCommandTarget[] {
  if (value === undefined)
    return [];
  if ((typeof value) === 'string')
    return [{
      command: '',
      target: resolve(
        packageDir,
        value,
      ),
    },];
  if (((typeof value) !== 'object') || (value === null) || Array.isArray(value,))
    throw new Error(`${join(
      packageDir,
      PACKAGE_MANIFEST_FILE,
    )} ${field} must be a string or an object`,);
  return Object.entries(value,)
    .map(function toCommandTarget([command, target,],): DeclaredCommandTarget {
      if ((typeof target) !== 'string')
        throw new Error(`${join(
          packageDir,
          PACKAGE_MANIFEST_FILE,
        )} ${field} targets must be strings`,);
      return {
        command,
        target: resolve(
          packageDir,
          target,
        ),
      };
    },);
}

/**
 Finds the published built target paired with a source command.

 @param sourceCommand - command declaration from `bin`

 @param publishedCommands - command declarations from `publishConfig.bin`

 @returns absolute published target path, absent when no paired target exists

 @example
 ```ts
 const target = publishedTargetFor({ sourceCommand, publishedCommands });
 ```
 */
function publishedTargetFor({
  sourceCommand,
  publishedCommands,
}: {
  readonly sourceCommand: DeclaredCommandTarget;
  readonly publishedCommands: readonly DeclaredCommandTarget[];
},): string | undefined {
  return publishedCommands
    .find(function matchesCommand(candidate,) {
      return candidate.command === sourceCommand.command;
    },)?.target;
}

/**
 Folds a path's Windows separators to the manifest's forward slashes.

 @param path - path to normalize

 @returns path with forward slashes

 @example
 ```ts
 forwardSlashPath('src\\cli.ts');
 // 'src/cli.ts'
 ```
 */
function forwardSlashPath(path: string,): string {
  return path.replaceAll(
    '\\',
    '/',
  );
}

/**
 Reports whether a path names TypeScript source Node can run by stripping its types.

 @param path - absolute path to check

 @returns whether the path ends in a TypeScript source extension, not a declaration extension

 @example
 ```ts
 isTypeScriptSource('/repo/package/x/cli/src/cli.ts');
 // true
 ```
 */
function isTypeScriptSource(path: string,): boolean {
  /**
   Declaration endings that hold type metadata rather than runnable source.
   */
  const declarationEndings = [
    '.d.ts',
    '.d.mts',
    '.d.cts',
  ] as const;
  if (declarationEndings.some(function isDeclarationEnding(ending,) {
    return path.endsWith(ending,);
  },))
    return false;
  return [
    '.ts',
    '.mts',
    '.cts',
    '.tsx',
  ].some(function hasSourceEnding(ending,) {
    return path.endsWith(ending,);
  },);
}

//endregion Reading a manifest and a chunk

//region Writing a launcher

/**
 Path an import specifier takes from a built file to a source file.

 @param builtFile - emitted file's path below the package folder

 @param sourceFile - source file's path below the package folder

 @returns relative specifier beginning with a dot, with forward slashes

 @example
 ```ts
 const specifier = sourceSpecifierFor({ builtFile: 'dist/final/node/cli.mjs', sourceFile: 'src/cli.ts' });
 // '../../../src/cli.ts'
 ```
 */
function sourceSpecifierFor({
  builtFile,
  sourceFile,
}: {
  readonly builtFile: string;
  readonly sourceFile: string;
},): string {
  /**
   Relative path from the built file's folder to the source file.
   */
  const relativePath = forwardSlashPath(relative(
    dirname(builtFile,),
    sourceFile,
  ),);
  return relativePath.startsWith('.',) ? relativePath : `./${relativePath}`;
}

/**
 The whole text of the launcher written in place of a command chunk.

 A chunk that exported names re-exports the source's named exports, so a test importing the old
 built path still reads the same names. A chunk with no exports loads the source for its side
 effects alone and sets the process's script argument to that source first, so a source guarded by
 `import.meta.main` or by a direct-launch comparison runs when the launcher starts.

 @param specifier - import specifier the launcher uses to reach the source

 @param exportedNames - names the emitted chunk exported

 @returns shebang, marker comment, comments, and the source import, and no bundled program

 @example
 ```ts
 const text = launcherTextFor({ specifier: '../../../src/cli.ts', exportedNames: [] });
 ```
 */
function launcherTextFor({
  specifier,
  exportedNames,
}: {
  readonly specifier: string;
  readonly exportedNames: readonly string[];
},): string {
  /**
   Body the launcher runs instead of a bundled program.
   */
  const body = exportedNames.length === 0
    ? `import { fileURLToPath as __monochromaticLauncherFileURLToPath } from 'node:url';
process.argv[1] = __monochromaticLauncherFileURLToPath(new URL('${specifier}', import.meta.url));
await import('${specifier}');`
    : `export * from '${specifier}';${
      exportedNames.includes('default',)
        ? `\nexport { default } from '${specifier}';`
        : ''
    }`;
  return `${NODE_SHEBANG}
/* ${COMMAND_RUNS_THE_SOURCE_BESIDE_IT_MARKER} */
// This file is not the command: it runs the TypeScript source beside this build, so a
// build can never be older than the code a person runs. It is here because a
// node_modules/.bin shim written by an install older than the manifest's bin still names
// this path; run the package's build task to refresh it.
${body}
`;
}

//endregion Writing a launcher

/**
 Replaces each bin-targeted command chunk of a Node build with a launcher for its TypeScript source
 and emits the bundled program its `publishConfig.bin` target runs from a packed archive.

 The manifest's `bin` names the source file, so the chunk's facade module is that source and this
 plugin rewrites the chunk emitted from it. The shared shebang plugin leaves such a chunk alone
 because its manifest target is no longer the emitted path; the launcher carries its own shebang,
 and the executable-bit plugin still marks the written file runnable. Every command source stays in
 the build's input, so the chunk is still emitted under the path an older shim names and its
 declaration file is still produced. When `publishConfig.bin` names a built file, this plugin also
 emits that bundled program so a registry install runs a built copy, never a launcher.

 @param outputDir - build output directory relative to the package folder

 @param packageDir - package folder, absolute or relative to the build's working folder

 @returns rolldown plugin rewriting bin-source entry chunks before they are written

 @example
 ```ts
 const config = nodeConfig({ input: ['./src/cli.ts'], extraPlugins: [theCommandRunsTheSourceBesideItPlugin()] });
 ```
 */
export function theCommandRunsTheSourceBesideItPlugin({
  outputDir = 'dist/final/node',
  packageDir = process.cwd(),
}: {
  readonly outputDir?: string;
  readonly packageDir?: string;
} = {},): Plugin {
  /**
   Absolute package folder the manifest's relative targets resolve against.
   */
  const packageRoot = resolve(packageDir,);
  return {
    name: 'monochromatic:the-command-runs-the-source-beside-it',

    /**
     Rewrites every chunk emitted from a bin target that names TypeScript source and emits the
     published built copy `publishConfig.bin` names.

     @param bundle - emitted bundle, keyed by output file name
     */
    async generateBundle(
      _options: unknown,
      bundle: Record<string, unknown>,
    ): Promise<void> {
      /**
       Parsed package manifest read for this build.
       */
      const manifest = await readManifest({ packageDir: packageRoot, },);
      /**
       Source commands the manifest's bin names, keeping only TypeScript source.
       */
      const sourceCommands = declaredCommandTargets({
        value: manifest.bin,
        field: 'bin',
        packageDir: packageRoot,
      },)
        .filter(function isSource(commandTarget,) {
          return isTypeScriptSource(commandTarget.target,);
        },);
      if (sourceCommands.length === 0)
        return;
      /**
       Published command targets from `publishConfig.bin`, when present.
       */
      const publishedCommands = declaredCommandTargets({
        value: ((typeof manifest.publishConfig) === 'object') && (manifest.publishConfig !== null)
          ? (manifest.publishConfig as { readonly bin?: unknown; }).bin
          : undefined,
        field: 'publishConfig.bin',
        packageDir: packageRoot,
      },);
      /**
       Absolute directory this build writes under.
       */
      const outputRoot = resolve(
        packageRoot,
        outputDir,
      );
      /**
       Published file names already emitted in this build.
       */
      const emittedPublishedFileNames = new Set<string>();
      for (const [fileName, entry,] of Object.entries(bundle,)) {
        if (!isChunkEntry(entry,))
          continue;
        /**
         Absolute path of the module this chunk is the entry for, absent for a shared chunk.
         */
        const facade = ((typeof entry.facadeModuleId) === 'string')
          ? resolve(entry.facadeModuleId,)
          : undefined;
        if ((facade === undefined) || (!sourceCommands.some(function isSource(commandTarget,) {
          return commandTarget.target === facade;
        },)))
          continue;
        /**
         Bundled program before this plugin replaces its entry chunk with a launcher.
         */
        const bundledCode = entry.code ?? '';
        /**
         Source commands this emitted chunk stands for.
         */
        const commandsForChunk = sourceCommands.filter(function matchesFacade(commandTarget,) {
          return commandTarget.target === facade;
        },);
        for (const sourceCommand of commandsForChunk) {
          /**
           Absolute built copy path `publishConfig.bin` names for this command, if any.
           */
          const publishedTarget = publishedTargetFor({
            sourceCommand,
            publishedCommands,
          },);
          if (publishedTarget === undefined)
            continue;
          /**
           Published target's path below the build output directory.
           */
          const publishedRelative = relative(
            outputRoot,
            publishedTarget,
          );
          if (publishedRelative.startsWith('..',) || isAbsolute(publishedRelative,))
            continue;
          /**
           Published target's emitted file name in the bundle.
           */
          const publishedFileName = forwardSlashPath(publishedRelative,);
          if ((publishedFileName === '') || (publishedFileName === fileName))
            throw new Error(`${join(
              packageRoot,
              PACKAGE_MANIFEST_FILE,
            )} publishConfig.bin for ${sourceCommand.command} names ${publishedRelative}, the same path this build writes the launcher to`,);
          if ((bundle[publishedFileName] !== undefined) || emittedPublishedFileNames.has(publishedFileName,))
            throw new Error(`${join(
              packageRoot,
              PACKAGE_MANIFEST_FILE,
            )} publishConfig.bin for ${sourceCommand.command} names ${publishedRelative}, which another emitted file already uses`,);
          emittedPublishedFileNames.add(publishedFileName,);
          this.emitFile({
            type: 'prebuilt-chunk',
            fileName: publishedFileName,
            code: injectNodeShebang(bundledCode,),
            exports: [...entry.exports ?? [],],
          },);
        }
        entry.code = launcherTextFor({
          specifier: sourceSpecifierFor({
            builtFile: join(
              outputDir,
              fileName,
            ),
            sourceFile: forwardSlashPath(relative(
              packageRoot,
              facade,
            ),),
          },),
          exportedNames: entry.exports ?? [],
        },);
      }
    },
  };
}
