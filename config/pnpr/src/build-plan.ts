import {
  readFile,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  isJsonRecord,
} from './json-shape.ts';

//region How a package builds in CI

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
     The package declares a `build` target in its `BUILD`, so `pants --no-pantsd export-codegen //<dir>:build` builds it.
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
      `${directory}/package.json points at built files (${entries.join(', ',)}), but ${directory}/BUILD `
        + 'declares no build target, so packing the sources would publish a tarball without them. '
        + `Resolve it one way: add a build target to ${directory}/BUILD (package/logger/core/BUILD is a model), `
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
 await fileExists({ path: '/repo/package/logger/core/BUILD' });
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
 Whether the package's committed `BUILD` declares a `build` target.

 @param packageDirectory - Absolute package directory.

 @returns `true` when the target file holds a target named `build`.

 @example
 ```ts
 await buildFileDeclaresBuild({ packageDirectory: '/repo/package/logger/core' });
 ```
 */
async function buildFileDeclaresBuild({ packageDirectory, }: { readonly packageDirectory: string; },): Promise<boolean> {
  /**
   The package's committed Pants target file.
   */
  const buildFile = join(
    packageDirectory,
    'BUILD',
  );
  if (!(await fileExists({ path: buildFile, },)))
    return false;
  /**
   Committed Pants target text.
   */
  const buildText = await readFile(
    buildFile,
    'utf8',
  );
  return buildText.split('\n',)
    .some(function declaresBuild(line,) {
      return line.trim() === 'name="build",';
    },);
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

 The package's `BUILD` declares whether a build target exists; Pants runs it for the package.

 @param packageDirectory - Absolute package directory.

 @param directory - Repository-relative package directory, for diagnostics.

 @returns `task` when `BUILD` declares `build`, `none` when it declares none and the manifest names no built files.

 @throws {@link BuiltFilesWithoutBuildTaskError} when the manifest points at built files and `BUILD` declares no build target.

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
  if (await buildFileDeclaresBuild({ packageDirectory, },)) {
    moduleLogger.debug(`${directory}: BUILD declares build`,);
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
  moduleLogger.debug(`${directory}: no build target in BUILD`,);
  return { kind: 'none', };
}

//endregion How a package builds in CI
