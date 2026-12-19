import {
  basename,
  extname,
  resolve,
} from 'node:path';

import {
  defineConfig,
  type OutputOptions,
  type Plugin,
  type RolldownOptions,
  VERSION,
} from 'rolldown';
import { dts, } from 'rolldown-plugin-dts';

import {
  atomicOutputDirectoryPlugin,
  stagingDirectoryFor,
} from './atomic-output-dir.ts';
import { binShebangPlugin, } from './bin-shebang.ts';
import { browserslistTargets, } from './browserslist-targets.ts';
import { bundleImportResolutionPlugin, } from './bundle-import-resolution.ts';
import { checkoutBundlerPlugin, } from './checkout-bundler.ts';
import { copiedAssetsPlugin, } from './copied-assets.ts';
import {
  anchoredExternal,
  packageExternals,
} from './package-externals.ts';
import {
  familyDependencies,
  familyEntrySpecifier,
} from './package-family.ts';
import { shebangExecutablePlugin, } from './shebang-executable.ts';
import { theCommandNamesAStaleBuiltCopyPlugin, } from './the-command-names-a-stale-built-copy.ts';
import { theCommandRunsTheSourceBesideItPlugin, } from './the-command-runs-the-source-beside-it.ts';

export {
  type CopiedAsset,
  CopiedAssetReadError,
  copiedAssetsPlugin,
} from './copied-assets.ts';
export {
  STALE_BUILT_COPY_MARKER,
  theCommandNamesAStaleBuiltCopyPlugin,
} from './the-command-names-a-stale-built-copy.ts';
export {
  COMMAND_RUNS_THE_SOURCE_BESIDE_IT_MARKER,
  theCommandRunsTheSourceBesideItPlugin,
} from './the-command-runs-the-source-beside-it.ts';

//region Internal helpers re-exported for built-artifact tests

export {
  ATOMIC_OUTPUT_DIRECTORY_PLUGIN_NAME,
  atomicOutputDirectoryPlugin,
  stagingDirectoryFor,
} from './atomic-output-dir.ts';
export {
  binShebangPlugin,
  binTargetPaths,
  injectNodeShebang,
  type PackageManifestBin,
  readBinTargetPaths,
} from './bin-shebang.ts';
export {
  type BrowserslistImport,
  browserslistTargets,
  type BrowserslistTargetsOptions,
} from './browserslist-targets.ts';
export {
  BUNDLE_IMPORT_RESOLUTION_PLUGIN_NAME,
  bundleImportResolutionPlugin,
  isDeclarationFile,
  packageNameFromSpecifier,
  RELINK_WORKSPACE_PACKAGES_COMMAND,
} from './bundle-import-resolution.ts';
export {
  CHECKOUT_BUNDLER_PLUGIN_NAME,
  checkoutBundlerPlugin,
} from './checkout-bundler.ts';
export { rebuildCommandOf, } from './the-command-names-a-stale-built-copy-build-task.ts';
export {
  anchoredExternal,
  type BundlePattern,
  matchesBundlePattern,
  type PackageManifestDependencies,
  packageExternals,
} from './package-externals.ts';
export {
  familyDependencies,
  familyEntrySpecifier,
} from './package-family.ts';
export { shebangExecutablePlugin, } from './shebang-executable.ts';

//endregion Internal helpers re-exported for built-artifact tests

//region Resolved targets and bundle-inclusion lists

/**
 Resolved Browserslist targets shared by Node builds, via
 {@link browserslistTargets}.
 */
const target = await browserslistTargets({ runtime: 'node', },);

/**
 Bundle-inclusion patterns for Node builds:
 workspace source plus the ESM-only utility historically inlined
 so committed plugin bundles stay dependency-free.
 */
export const NODE_ALWAYS_BUNDLE: readonly string[] = [
  '@monochromatic-dev/**',
  'nano-spawn',
];

/**
 Bare names kept external even when undeclared:
 pi extension peers are provided by the pi runtime at load time,
 and bundling them duplicates the pi API causing CJS/ESM
 "exports is not defined" errors.
 */
export const NODE_ALWAYS_EXTERNAL: readonly string[] = [
  '@earendil-works/pi-coding-agent',
  'typebox',
  '@earendil-works/pi-ai',
];

//endregion Resolved targets and bundle-inclusion lists

//region Externals: manifest dependencies and pi runtime peers

/**
 Build the Node flavor external list for a custom bundle-inclusion set.
 
 Combines manifest-derived externals with the pi runtime peers kept
 external even when undeclared.
 
 @param alwaysBundle - Patterns whose matching dependencies must stay inline.
 
 @returns Regex list for rolldown's `external` input option.
 
 @example
 ```ts
 // TODO: deprecate Optique
 external: await nodeExternal({ alwaysBundle: ['\@monochromatic-dev/**', '\@optique/**',], },),
 ```
 */
export async function nodeExternal({ alwaysBundle, }: {
  readonly alwaysBundle: readonly string[];
},): Promise<RegExp[]> {
  return [
    ...await packageExternals({ alwaysBundle, },),
    ...NODE_ALWAYS_EXTERNAL.map(function toMatcher(name: string,): RegExp {
      return anchoredExternal(name,);
    },),
  ];
}

//endregion Externals: manifest dependencies and pi runtime peers

//region Shared build pieces: plugins, options and output

/**
 Plugins shared by every Node build:
 Oxc declarations,
 executable bits for shebang outputs,
 and Node shebang injection for bin-targeted chunks.
 */
const basePlugins = [
  bundleImportResolutionPlugin(),
  dts({ generator: 'oxc', },),
  shebangExecutablePlugin(),
];

/**
 Shared raw-rolldown options for Node platform builds, without an input.
 
 Bundles workspace dependencies (`@monochromatic-dev/*`) into the output
 so built artifacts are self-contained and work outside the monorepo
 (e.g. Claude Code plugins installed via marketplace).
 
 Selects Oxc declaration generation explicitly;
 the tsgo backend cannot emit declarations for workspace source inlined from
 outside the entry package's tsconfig project
 (see `doc/troubleshooting/rolldown-plugin-dts-typescript-7-generator.md`).
 */
const baseOptions: RolldownOptions = {
  platform: 'node',
  experimental: {
    importAttributes: true,
  },
  external: await nodeExternal({ alwaysBundle: NODE_ALWAYS_BUNDLE, },),
  transform: { target: [...target,], },
  plugins: basePlugins,
};

/**
 Shared output options for Node builds, without a directory.
 
 `entryFileNames`/`chunkFileNames` force `.mjs` because raw rolldown has no
 `fixedExtension`; `rolldown-plugin-dts` derives `.d.mts` from the template.
 */
const baseOutput = {
  format: 'es' as const,
  entryFileNames: '[name].mjs',
  chunkFileNames: '[name]-[hash].mjs',
  minify: {
    compress: true,
    // Mangle breaks func.name and makes output difficult for users to audit.
    mangle: false,
    codegen: true,
  },
};

//endregion Shared build pieces: plugins, options and output

//region One-package Node builds: input narrowing and config

/**
 Narrow a flavor input union to its list form.
 
 @param value - Input paths as a list or a named-entry record.
 
 @returns Whether value is the list form.
 
 @example
 ```ts
 isInputList(['./src/index.ts']);
 ```
 */
function isInputList(
  value: readonly string[] | Readonly<Record<string, string>>,
): value is readonly string[] {
  return Array.isArray(value,);
}

/**
 Build one Node flavor config with overridable input and output directory.
 
 Bin-targeted entry chunks get `#!/usr/bin/env node` injected at byte 0
 through {@link binShebangPlugin}, so built CLIs cannot fall through to `/bin/sh`.
 
 The build writes into a staging directory beside its output directory and renames each
 file into place ({@link atomicOutputDirectoryPlugin}), so no path under the output
 directory is absent or half written at any instant of a build, and the files a build
 no longer emits are removed once the new ones are in place. The consumer's
 `output.cleanDir` decides that last step and nothing else: leaving it on (the default)
 keeps the end state a cleaned output directory had, and turning it off leaves a sibling
 build's files alone.
 
 @param input - Source input paths; defaults to the package index.
 
 @param outputDir - Output directory; committed Claude Code plugin bundles
   override this to `bundle/node` (see `doc/decision/gitignore-negations.md`).
 
 @param outputOverrides - Shallow output-option overrides for consumers
   needing e.g. `minify: false` or `codeSplitting: false`.
 
 @param external - Replacement external list from {@link nodeExternal} for
   consumers with custom bundle-inclusion patterns.
 
 @param extraPlugins - Plugins appended after the shared ones, such as
   {@link copiedAssetsPlugin} for data files the built output must carry.
 
 @returns Node flavor rolldown config for one self-contained build.
 
 @example
 ```ts
 // rolldown.node.config.ts
 import { nodeConfig, } from '\@monochromatic-dev/config-rolldown/.node.ts';
 export default nodeConfig({ outputDir: 'bundle/node', },);
 ```
 */
export function nodeConfig(
  {
    input = ['./src/index.ts',],
    outputDir = 'dist/final/node',
    outputOverrides = {},
    external,
    extraPlugins = [],
  }: {
    readonly input?: readonly string[] | Readonly<Record<string, string>>;
    readonly outputDir?: string;
    readonly outputOverrides?: OutputOptions;
    readonly external?: readonly RegExp[];
    readonly extraPlugins?: readonly Plugin[];
  } = {},
): RolldownOptions {
  /**
   Output options this config carries: the shared ones, then the consumer's overrides.
   */
  const output: OutputOptions = {
    ...baseOutput,
    dir: outputDir,
    cleanDir: true,
    ...outputOverrides,
  };
  /**
   Directory the build's files must be reachable at when it settles, which an override moves.

   Absolute, because the staging directory is judged against it and a rename reaches only
   paths of one filesystem.
   */
  const finalDirectory = resolve(
    output.dir ?? outputDir,
  );
  return defineConfig({
    ...baseOptions,
    ...external === undefined ? {} : { external: [...external,], },
    input: isInputList(input,) ? [...input,] : { ...input, },
    plugins: [
      ...basePlugins,
      binShebangPlugin({ outputDir, },),
      theCommandRunsTheSourceBesideItPlugin({ outputDir, },),
      ...(outputDir === 'dist/final/node'
        ? [theCommandNamesAStaleBuiltCopyPlugin({ outputDir, }),]
        : []),
      // Its rename into the output directory is the build's final act of writing, ordered
      // after every other plugin's `writeBundle` hook.
      atomicOutputDirectoryPlugin({
        finalDirectory,
        removeStaleFiles: output.cleanDir === true,
      },),
      ...extraPlugins,
    ],
    output: {
      ...output,
      dir: stagingDirectoryFor({ finalDirectory, },),
      // The staging directory is this build's alone and `buildStart` clears it, so the
      // bundler never has to delete a file of the output directory.
      cleanDir: false,
    },
  },);
}

//endregion One-package Node builds: input narrowing and config

//region Family library builds

/**
 Build a library member of a package family: its family siblings stay
 imports, emitted against each sibling's built entry, while everything else
 follows {@link nodeConfig}.

 Family members check classes by identity across package boundaries, so a
 process must load each member from one file; see
 `src/package-family.ts` for why inlining siblings breaks that.

 The build refuses to run under a bundler other than the version this
 checkout installs; see `src/checkout-bundler.ts`.

 @param familyPrefix - package-name prefix every member of the family shares
 
 @param packageDir - directory holding the building package's package.json; defaults to the build cwd
 
 @param input - source input paths; defaults to the package index
 
 @param outputOverrides - shallow output-option overrides, as {@link nodeConfig} takes them

 @param extraPlugins - plugins appended after the shared ones, such as {@link copiedAssetsPlugin} for a data file the
   member's built module reads beside itself

 @returns Node flavor rolldown config for the library build

 @example
 ```ts
 // rolldown.node.config.ts
 export default await familyLibraryNodeConfig({ familyPrefix: '\@monochromatic-dev/translation-repair-', },);
 ```
 */
export async function familyLibraryNodeConfig({
  familyPrefix,
  packageDir = process.cwd(),
  input = ['./src/index.ts',],
  outputOverrides = {},
  extraPlugins = [],
}: {
  readonly familyPrefix: string;
  readonly packageDir?: string;
  readonly input?: readonly string[] | Readonly<Record<string, string>>;
  readonly outputOverrides?: OutputOptions;
  readonly extraPlugins?: readonly Plugin[];
},): Promise<RolldownOptions> {
  /**
   Family members the building package depends on.
   */
  const family = new Set(await familyDependencies({
    packageDir,
    familyPrefix,
  },),);
  return nodeConfig({
    input,
    external: [
      ...await nodeExternal({ alwaysBundle: NODE_ALWAYS_BUNDLE, },),
      ...[...family,].map(function toMatcher(name: string,): RegExp {
        return anchoredExternal(name,);
      },),
    ],
    outputOverrides: {
      paths: function emittedSpecifier(id: string,): string {
        return familyEntrySpecifier({
          id,
          family,
        },);
      },
      ...outputOverrides,
    },
    // A FAMILY BUILD REFUSES ANOTHER CHECKOUT'S BUNDLER (`checkout-bundler.ts`):
    // family runners print a pipeline digest over their built files, which names
    // a reproducible build only when this checkout's own bundler made them. A
    // family config lists this library build first, and the bundler stops a
    // list at its first failed build, so the refusal also stops the runner
    // builds listed after it.
    extraPlugins: [
      checkoutBundlerPlugin({ installedVersion: VERSION, },),
      ...extraPlugins,
    ],
  },);
}

//endregion Family library builds

//region Default and per-entry configs

/**
 Default single-input Node build config via {@link nodeConfig}.
 
 Single-input builds are already self-contained: with one input there is
 nothing to hoist into a shared chunk. Multi-entry plugins must use
 {@link perEntryNodeConfig} instead so each entry stays self-contained.
 
 @example
 ```ts
 // rolldown.node.config.ts
 export { default, } from '\@monochromatic-dev/config-rolldown/.node.ts';
 ```
 */
const _default_1: RolldownOptions = nodeConfig();
export default _default_1;

/**
 Name of the folder one per-entry config stages its files in inside the shared staging
 directory.

 The entry's file name without its extension is the name of the chunk that entry emits, so two
 configs fold to one folder exactly when they emit one output file and were already replacing
 each other's bundle. Naming the folder this way keeps rolldown's own watch message readable,
 which reads `√ Rebuilt dist/final/.node.building/index/index.mjs in ...`.

 @param entry - Source input path one config builds

 @returns Directory name of this config's staged files

 @example
 ```ts
 stagingFolderFor({ entry: './src/index.ts' });
 // 'index'
 ```
 */
function stagingFolderFor({ entry, }: {
  readonly entry: string;
},): string {
  /**
   Entry's file name, which the emitted chunk is named after.
   */
  const fileName = basename(entry,);
  /**
   Suffix the chunk name drops.
   */
  const extension = extname(fileName,);
  return extension === '' ? fileName : fileName.slice(
    0,
    -extension.length,
  );
}

/**
 Build each input as its own single-input bundle.
 
 A single build with multiple inputs hoists code shared between those
 inputs into a separate chunk whose filename carries a content hash.
 Because these dist bundles are committed and published, that hash churns
 the filename on every content change and leaks an internal chunk into the
 published plugin. Building one input per config removes the shared chunk
 entirely: the shared code inlines into each entry, so every output file is
 self-contained with a stable name.
 
 `cleanDir` stays off for every per-entry config because raw rolldown's
 clean is per-config and not watch-safe: any config cleaning the shared
 `dist/final/node` would delete sibling outputs.
 
 What a config writes goes into a staging folder of its own inside the output directory's
 sibling staging directory, and each emitted file is renamed into place
 ({@link atomicOutputDirectoryPlugin}), so every path under the output directory resolves to
 one whole file at every instant of a build: the previous build's, or this one's. A folder per
 config is what keeps that rename safe when configs share the directory: a config that staged
 into a sibling's folder would clear and rename that sibling's files.
 
 Nothing here removes a file an earlier build emitted and no config emits any more, so a stale
 bundle stays in the output directory until something deletes it. No task of this
 repository cleans that directory today.
 
 @param entries - Source input paths, one self-contained bundle emitted per path.

 @param outputDir - Shared output directory; committed Claude Code plugin
   bundles override this to `bundle/node`.

 @returns One single-input rolldown config per entry.

 @example
 ```ts
 // rolldown.node.config.ts
 import { perEntryNodeConfig, } from '\@monochromatic-dev/config-rolldown/.node.ts';
 export default perEntryNodeConfig({ entries: ['./src/index.ts', './src/filter.ts',], },);
 ```
 */
export function perEntryNodeConfig(
  {
    entries,
    outputDir = 'dist/final/node',
  }: {
    readonly entries: readonly string[];
    readonly outputDir?: string;
  },
): RolldownOptions[] {
  /**
   Directory every config's files must be reachable at when it settles.

   Absolute, because the staging directory is judged against it and a rename reaches only
   paths of one filesystem.
   */
  const finalDirectory = resolve(outputDir,);
  return defineConfig(entries.map(function toSingleEntryConfig(entry: string,): RolldownOptions {
    /**
     Folder this config stages its files in, inside the staging directory it shares with every
     other config writing `finalDirectory`.
     */
    const stagingFolder = stagingFolderFor({ entry, },);
    return {
      ...baseOptions,
      input: [entry,],
      plugins: [
        ...basePlugins,
        binShebangPlugin({ outputDir, },),
        theCommandRunsTheSourceBesideItPlugin({ outputDir, },),
        ...(outputDir === 'dist/final/node'
          ? [theCommandNamesAStaleBuiltCopyPlugin({ outputDir, }),]
          : []),
        atomicOutputDirectoryPlugin({
          finalDirectory,
          stagingFolder,
          // Every config of this list writes the same output directory, so a removal of what
          // this build did not emit would delete the files its sibling configs emitted.
          removeStaleFiles: false,
        },),
      ],
      output: {
        ...baseOutput,
        dir: stagingDirectoryFor({
          finalDirectory,
          stagingFolder,
        },),
        cleanDir: false,
      },
    };
  },),);
}

//endregion Default and per-entry configs

//region Consumer-facing config types

/**
 Consumer-facing alias for Node flavor config values, so package configs
 can annotate their exported const without depending on rolldown directly.
 */
export type NodeFlavorConfig = RolldownOptions;

/**
 Consumer-facing alias for per-entry Node flavor config arrays.
 */
export type NodeFlavorConfigs = RolldownOptions[];

//endregion Consumer-facing config types
