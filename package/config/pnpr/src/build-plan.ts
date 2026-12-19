import {
  readFile,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import {
  parseTomlEdit,
  tomlHas,
  TomlEditError,
} from '@monochromatic-dev/toml-edit-core/ts';

import {
  isJsonRecord,
} from './json-shape.ts';

//region How a package builds in a mise-free CI

/**
 Logger root for build planning.
 */
const moduleLogger = tagged({ tag: 'pnpr-build-plan', },);

/**
 Package-root directories whose files a build writes, not checked-in sources: `dist/` for bundled
 packages and `bundle/` for the committed Claude Code plugin bundles.
 */
const BUILT_OUTPUT_DIRECTORIES: ReadonlySet<string> = new Set([
  'bundle',
  'dist',
],);

/**
 Manifest fields whose values name shipped files or directories.
 */
const MANIFEST_PATH_FIELDS = [
  'bin',
  'browser',
  'exports',
  'files',
  'main',
  'module',
  'typings',
  'types',
] as const;

/**
 How one package builds before `pnpm pack`.
 */
export type BuildPlan =
  | {
    /**
     The package declares `build` in its `mise.toml`, so `pants --no-pantsd export-codegen //<dir>:build` builds it.
     */
    readonly kind: 'task';
  }
    | {
    /**
     The package declares no build and its manifest names no built files, so its sources pack as-is.
     */
      readonly kind: 'none';
    };

/**
 Error for a package whose `mise.toml` the TOML parser rejects.

 The publish job reads that file only to learn whether the package has a build, so unreadable file
 contents leave the answer unknown; packing without the build its manifest points at would publish a
 tarball whose `exports` resolve to nothing.
 */
export class MiseTomlParseError extends Error {
  /**
   Creates the error naming the unreadable file and the parser's own message.

   @param directory - Repository-relative package directory.

   @param cause - Failure the TOML parser reported.

   @example
   ```ts
   throw new MiseTomlParseError({ directory: 'package/zip-writer/core', cause: error });
   ```
   */
  constructor(
    {
      directory,
      cause,
    }: {
      readonly directory: string;
      readonly cause: unknown;
    },
  ) {
    super(
      `${directory}/mise.toml is not valid TOML, so pnpr cannot tell whether the package declares a build task: `
        + `${caughtValueText(cause,)}. Fix that file's syntax.`,
      { cause, },
    );
    this.name = 'MiseTomlParseError';
  }
}

/**
 Error for a package whose manifest points at built files but declares no build task to write them.

 Packing the package as it lies would publish a tarball whose entries resolve to nothing.
 */
export class BuiltFilesWithoutBuildTaskError extends Error {
  /**
   Creates the error naming the package directory, its built entries, and every way to resolve it.

   @param directory - Repository-relative package directory.

   @param entries - Manifest entry paths under a built output directory.

   @example
   ```ts
   throw new BuiltFilesWithoutBuildTaskError({ directory: 'package/example/core', entries: ['./dist/index.mjs'] });
   ```
   */
  constructor(
    {
      directory,
      entries,
    }: {
      readonly directory: string;
      readonly entries: readonly string[];
    },
  ) {
    super(
      `${directory}/package.json points at built files (${entries.join(', ',)}), but ${directory}/mise.toml `
        + 'declares no build task, so packing the sources would publish a tarball without them. '
        + `Resolve it one way: add a build task to ${directory}/mise.toml (package/logger/core/mise.toml is a model), `
        + 'point the manifest at checked-in files if the package needs no build, '
        + 'or add the package to PNPR_EXCLUDED_PACKAGES in package/config/pnpr/src/generated-config-settings.ts.',
    );
    this.name = 'BuiltFilesWithoutBuildTaskError';
  }
}

/**
 Collects the string leaves a manifest value holds.

 @param value - Value of a manifest path field, possibly nested maps or arrays.

 @returns Every string leaf in declaration order.

 @example
 ```ts
 entryPathStrings({ '.': './dist/index.mjs' });
 ```
 */
function entryPathStrings(value: unknown,): readonly string[] {
  if ((typeof value) === 'string')
    return [value,];
  if (Array.isArray(value,))
    return value.flatMap(entryPathStrings,);
  if (isJsonRecord(value,))
    return Object.values(value,)
      .flatMap(entryPathStrings,);
  return [];
}

/**
 Whether a manifest path lies under a directory a build writes.

 @param path - Path from a manifest entry field.

 @returns `true` when the path's first directory segment is a built output directory.

 @example
 ```ts
 isBuiltOutputEntry('./dist/final/node/index.mjs');
 ```
 */
function isBuiltOutputEntry(path: string,): boolean {
  /**
   Path without a leading `./` prefix.
   */
  const normalized = path.startsWith('./',) ? path.slice(2,) : path;
  /**
   First directory segment of the path, or the whole path when it names a root file.
   */
  const firstSegment = normalized.includes('/',)
    ? normalized.slice(
      0,
      normalized.indexOf('/',),
    )
    : normalized;
  return BUILT_OUTPUT_DIRECTORIES.has(firstSegment,);
}

/**
 Built output entries a manifest names.

 @param manifest - Parsed package manifest.

 @returns Unique entry paths under a built output directory.

 @example
 ```ts
 builtEntriesOfManifest({ exports: { '.': './dist/index.mjs' } });
 ```
 */
function builtEntriesOfManifest(manifest: Readonly<Record<string, unknown>>,): readonly string[] {
  /**
   Built entries in manifest field order.
   */
  const built = MANIFEST_PATH_FIELDS.flatMap(function fieldPaths(field,) {
    return entryPathStrings(manifest[field],);
  },)
    .filter(isBuiltOutputEntry,);
  return [...new Set(built,),];
}

/**
 Whether a path is absent, rethrowing every other filesystem failure.

 @param path - File to look for.

 @returns `true` when the file exists.

 @throws Error when the lookup fails for a reason other than the file being absent.

 @example
 ```ts
 await fileExists({ path: '/repo/package/logger/core/mise.toml' });
 ```
 */
async function fileExists({ path, }: { readonly path: string; },): Promise<boolean> {
  try {
    await stat(path,);
    return true;
  }
  catch (error) {
    if (isJsonRecord(error,) && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 Whether the package's `mise.toml` declares a `build` task, read as TOML rather than as text.

 @param packageDirectory - Absolute package directory.

 @param directory - Repository-relative package directory, for diagnostics.

 @returns `true` when the file's `tasks` table holds a `build` key, written any way TOML allows.

 @throws {@link MiseTomlParseError} when the file is not valid TOML.

 @example
 ```ts
 await miseFileDeclaresBuild({ packageDirectory: '/repo/package/logger/core', directory: 'package/logger/core' });
 ```
 */
async function miseFileDeclaresBuild(
  {
    packageDirectory,
    directory,
  }: {
    readonly packageDirectory: string;
    readonly directory: string;
  },
): Promise<boolean> {
  /**
   The package's local task file.
   */
  const miseFile = join(
    packageDirectory,
    'mise.toml',
  );
  if (!(await fileExists({ path: miseFile, },)))
    return false;
  /**
   Local task file text.
   */
  const miseToml = await readFile(
    miseFile,
    'utf8',
  );
  try {
    /**
     The file as a document tree; only the presence of one key is read from it.
     */
    const edit = parseTomlEdit({ source: miseToml, },);
    return tomlHas({
      edit,
      path: [
        'tasks',
        'build',
      ],
    },);
  }
  catch (error) {
    if (error instanceof TomlEditError) {
      throw new MiseTomlParseError({
        directory,
        cause: error,
      },);
    }
    throw error;
  }
}

/**
 Built output entries the package's manifest names.

 @param packageDirectory - Absolute package directory.

 @param directory - Repository-relative package directory, for diagnostics.

 @returns Built entry paths, or an empty list when the package has no manifest.

 @throws Error when `package.json` is not valid JSON or not a JSON object.

 @example
 ```ts
 await manifestBuiltEntries({ packageDirectory: '/repo/package/example/core', directory: 'package/example/core' });
 ```
 */
async function manifestBuiltEntries(
  {
    packageDirectory,
    directory,
  }: {
    readonly packageDirectory: string;
    readonly directory: string;
  },
): Promise<readonly string[]> {
  /**
   The package's manifest file.
   */
  const manifestPath = join(
    packageDirectory,
    'package.json',
  );
  if (!(await fileExists({ path: manifestPath, },)))
    return [];
  /**
   Manifest as parsed, untrusted until narrowed to an object.
   */
  const manifest: unknown = JSON.parse(await readFile(
    manifestPath,
    'utf8',
  ),);
  if (!isJsonRecord(manifest,))
    throw new Error(`${directory}/package.json is not a JSON object`,);
  return builtEntriesOfManifest(manifest,);
}

/**
 Decides how a package builds before it is packed.

 The package's `mise.toml` declares whether a build task exists; Pants runs the generated target for it.

 @param packageDirectory - Absolute package directory.

 @param directory - Repository-relative package directory, for diagnostics.

 @returns `task` when `mise.toml` declares `build`, `none` when it declares none and the manifest names no built files.

 @throws {@link BuiltFilesWithoutBuildTaskError} when the manifest points at built files and `mise.toml` declares no build task.

 @throws {@link MiseTomlParseError} when `mise.toml` is not valid TOML.

 @example
 ```ts
 await planPackageBuild({ packageDirectory: '/repo/package/logger/core', directory: 'package/logger/core' });
 ```
 */
export async function planPackageBuild(
  {
    packageDirectory,
    directory,
  }: {
    readonly packageDirectory: string;
    readonly directory: string;
  },
): Promise<BuildPlan> {
  if (await miseFileDeclaresBuild({
    packageDirectory,
    directory,
  },)) {
    moduleLogger.debug(`${directory}: mise.toml declares build`,);
    return { kind: 'task', };
  }
  /**
   Manifest entries under built output directories, which need a build task.
   */
  const builtEntries = await manifestBuiltEntries({
    packageDirectory,
    directory,
  },);
  if (builtEntries.length > 0)
    throw new BuiltFilesWithoutBuildTaskError({
      directory,
      entries: builtEntries,
    },);
  moduleLogger.debug(`${directory}: no build task in mise.toml`,);
  return { kind: 'none', };
}

//endregion How a package builds in a mise-free CI
