/**
 Finds every `lint.types` task whose sources import a workspace package by name through a manifest export into that
 package's built folder, without any step of the task writing it first.

 A type check reads the declaration files the export names, so a clean checkout or a concurrent rebuild leaves the module
 absent with `TS2307` unless the type-check task builds that package first.

 @module
 */

import { readdir, readFile, } from 'node:fs/promises';
import {
  join,
  posix,
} from 'node:path';

import { importedSpecifiersIn, } from './import-specifiers-in-a-test-file-fixture.ts';
import type { Checkout, } from './what-each-pants-target-writes-and-runs-fixture.ts';

/** Name, folder and exports of one workspace package manifest. */
type PackageManifest = {
  readonly folder: string;
  readonly name: string;
  readonly exports: Readonly<Record<string, unknown>>;
};

/** Leading path segments of a package folder, as in `package/<category>/<name>`. */
const PACKAGE_FOLDER_SEGMENTS = 3;

/**
 Whether a parsed JSON value is an object with named fields.

 @param value - parsed JSON value

 @returns whether fields can be read by name
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 Declaration targets an export entry names, preferring its `types` condition.

 @param entry - one export map value

 @returns target strings relative to the package folder
 */
function typeTargetsOf(entry: unknown,): readonly string[] {
  if ((typeof entry) === 'string') return [entry,];
  if (!isRecord(entry,)) return [];
  if ('types' in entry) return typeTargetsOf(entry.types,);
  return Object.values(entry,)
    .flatMap(typeTargetsOf,);
}

/**
 Workspace package manifests under `package/<category>/<name>` that name the package and its exports.

 @param root - checkout folder

 @returns the manifests
 */
async function packageManifestsOf({ root, }: { readonly root: string; },): Promise<readonly PackageManifest[]> {
  /** Folder holding every package category. */
  const packagesRoot = join(
    root,
    'package',
  );
  /** Category folders under `package/`. */
  const categories = await readdir(
    packagesRoot,
    { withFileTypes: true, },
  );
  /** Manifests found so far. */
  const manifests: PackageManifest[] = [];
  for (const category of categories) {
    if ((!category.isDirectory()) || category.name.startsWith('.',)) continue;
    /** Packages inside this category folder. */
    const packageEntries = await readdir(
      join(
        packagesRoot,
        category.name,
      ),
      { withFileTypes: true, },
    );
    for (const packageEntry of packageEntries) {
      if ((!packageEntry.isDirectory()) || packageEntry.name.startsWith('.',)) continue;
      /** Repository-relative package folder. */
      const folder = `package/${category.name}/${packageEntry.name}`;
      /** Manifest read result. */
      const [manifestFile,] = await Promise.allSettled([readFile(
        join(
          root,
          folder,
          'package.json',
        ),
        'utf8',
      ),]);
      if (manifestFile.status !== 'fulfilled') continue;
      /** Parsed manifest value. */
      const parsed: unknown = JSON.parse(manifestFile.value,);
      if (!isRecord(parsed,)) continue;
      /** Manifest name and exports fields. */
      const {
        name,
        exports: exportsField,
      } = parsed;
      if (((typeof name) !== 'string') || (!isRecord(exportsField,))) continue;
      manifests.push({
        folder,
        name,
        exports: exportsField,
      },);
    }
  }
  return manifests;
}

/**
 Built paths a package export for one bare import specifier names.

 @param manifest - manifest of the package the specifier names

 @param specifier - bare workspace package specifier

 @returns repository-relative built paths
 */
function builtPathsOfImport({
  manifest,
  specifier,
}: {
  readonly manifest: PackageManifest;
  readonly specifier: string;
},): readonly string[] {
  if ((specifier !== manifest.name) && (!specifier.startsWith(`${manifest.name}/`,))) return [];
  /** Export key of the specifier, `.` for the package root. */
  const subpath = specifier === manifest.name ? '.' : `./${specifier.slice(
    manifest.name.length + '/'.length,
  )}`;
  /** Wildcard export key matching the subpath, when no exact key matches. */
  const wildcard = Object.keys(manifest.exports,)
    .find(function matchesWildcard(key,) {
      return key.endsWith('/*',) && subpath.startsWith(key.slice(
        0,
        -'*'.length,
      ),);
    },);
  /** Export map entry the specifier names. */
  const entry = manifest.exports[subpath] ?? (wildcard === undefined ? undefined : manifest.exports[wildcard]);
  if (entry === undefined) return [];
  /** Built paths named by the entry. */
  const paths: string[] = [];
  for (let target of typeTargetsOf(entry,)) {
    if (!target.includes('/dist/',) && !target.startsWith('./dist/',)) continue;
    if ((wildcard !== undefined) && target.includes('*',)) {
      target = target.replace(
        '*',
        subpath.slice(wildcard.length - '*'.length,),
      );
    }
    paths.push(posix.normalize(posix.join(
      manifest.folder,
      target,
    ),),);
  }
  return paths;
}

/**
 Package folder of a repository-relative path under `package/`.

 @param path - repository-relative path

 @returns its package folder
 */
function packageFolderOf(path: string,): string {
  return path.split('/',)
    .slice(
      0,
      PACKAGE_FOLDER_SEGMENTS,
    )
    .join('/',);
}

/**
 Whether any step a target runs writes one built path.

 @param checkout - checkout targets with what each runs and writes

 @param taskAddress - target address to start from

 @param builtPath - repository-relative built path

 @returns whether a step writes the path
 */
function taskBuildsPath({
  checkout,
  taskAddress,
  builtPath,
}: {
  readonly checkout: Checkout;
  readonly taskAddress: string;
  readonly builtPath: string;
},): boolean {
  return (checkout.run
    .get(taskAddress,)
    ?? []).some(function writes(step,) {
    return (checkout.written
      .get(step.address,)
      ?? []).some(function holds(glob,) {
      return posix.matchesGlob(
        builtPath,
        glob,
      );
    },);
  },);
}

/**
 Build target address the finding suggests, preferring the package's `:build` target.

 @param checkout - checkout targets with what each runs and writes

 @param builtPath - repository-relative built path

 @returns target address without the leading `//`
 */
function buildAddressOf({
  checkout,
  builtPath,
}: {
  readonly checkout: Checkout;
  readonly builtPath: string;
},): string | undefined {
  /** Package folder owning the built path. */
  const folder = packageFolderOf(builtPath,);
  /** Whole-package build address when the package declares one. */
  const wholeBuild = `${folder}:build`;
  if (checkout.targets.has(wholeBuild,)
    && taskBuildsPath({
      checkout,
      taskAddress: wholeBuild,
      builtPath,
    },))
    return wholeBuild;
  return [...checkout.written.entries(),]
    .find(function writesPath([address, globs,],) {
      return globs.some(function holds(glob,) {
        return posix.matchesGlob(
          builtPath,
          glob,
        );
      },) && address.startsWith(`${folder}:`,);
    },)?.[0];
}

/**
 Every `lint.types` task whose sources import another workspace package's built export without any step of the task
 writing it first.

 @param checkout - checkout targets with what each runs and writes

 @param root - checkout folder

 @param sourceFiles - tracked TypeScript source files under package `src` folders

 @returns one sentence for each task, built path and first source file that reads it
 */
export async function typeCheckTasksWhoseBuiltImportsTheyDoNotBuild({
  checkout,
  root,
  sourceFiles,
}: {
  readonly checkout: Checkout;
  readonly root: string;
  readonly sourceFiles: readonly string[];
},): Promise<readonly string[]> {
  /** Manifests keyed by package name, longest names first for prefix matching. */
  const manifests = new Map((await packageManifestsOf({ root, },))
    .toSorted(function longestNameFirst(
      left,
      right,
    ) {
      return right.name.length - left.name.length;
    },)
    .map(function entryOf(manifest,) {
      return [manifest.name, manifest,] as const;
    },),);
  /** Findings keyed by task and built path. */
  const found = new Map<string, string>();
  for (const sourceFile of sourceFiles) {
    /** Parts of the source file's repository-relative path. */
    const parts = sourceFile.split('/',);
    if ((parts.length <= PACKAGE_FOLDER_SEGMENTS) || (parts[0] !== 'package') || (parts[2] === '')) continue;
    /** Package folder the source file belongs to. */
    const folder = parts.slice(
      0,
      PACKAGE_FOLDER_SEGMENTS,
    )
      .join('/',);
    /** Type-check task of the source file's package. */
    const task = checkout.targets
      .get(`${folder}:lint.types`,);
    if (task === undefined) continue;
    /** Source file's text. */
    const text = await readFile(
      join(
        root,
        sourceFile,
      ),
      'utf8',
    );
    for (const specifier of importedSpecifiersIn(text,)) {
      if (specifier.startsWith('.',)) continue;
      /** Manifest of the workspace package the specifier names. */
      const manifest = [...manifests.entries(),]
        .find(function matchesName([name,],) {
          return (specifier === name) || specifier.startsWith(`${name}/`,);
        },)?.[1];
      if (manifest === undefined) continue;
      for (const builtPath of builtPathsOfImport({
        manifest,
        specifier,
      },)) {
        // A package's own build in its type check is held by the test task guard, not this cross-package one.
        if (builtPath.startsWith(`${folder}/`,)) continue;
        if (taskBuildsPath({
          checkout,
          taskAddress: task.address,
          builtPath,
        },)) continue;
        /** Key of this task and built path. */
        const key = `${task.address} ${builtPath}`;
        if (found.has(key,)) continue;
        /** Build address the finding suggests, when a target writes the path. */
        const buildAddress = buildAddressOf({
          checkout,
          builtPath,
        },);
        /** What to add to the task for that build. */
        const suggestion = buildAddress === undefined
          ? 'add a step that builds it'
          : `add "//${buildAddress}", to its execution_dependencies`;
        found.set(
          key,
          `${task.address} does not build ${builtPath} read by ${sourceFile}; ${suggestion}`,
        );
      }
    }
  }
  return [...found.values(),];
}
