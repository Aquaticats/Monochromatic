/**
 Pure filtering functions for pnpm output.

 The monorepo has intentional cyclic workspace dependencies among the shared
 build config, test harness, and small utility modules used by that harness.
 A loop among development dependencies alone does no harm here, so a cycle
 warning is suppressed when every loop it names passes through a development
 dependency, read from each member package's own manifest. A loop that keeps no
 development dependency, and a warning naming a package whose manifest cannot be
 read, passes through.

 pnpm writes the cycle warning to standard output (verified empirically),
 so the CLI wrapper applies this filter to both streams.
 */

import {
  lstat,
  readFile,
  readdir,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

//region Types

/**
 The manifest fields the cycle rule reads from one member package.
 */
export type CyclePackageManifest = {
  /**
   Package name the manifest declares.
   */
  readonly name?: string;
  /**
   Development dependency names the manifest declares.
   */
  readonly devDependencies?: Readonly<Record<string, string>>;
};

/**
 Manifest lookup a warning is judged against, keyed by absolute package folder.
 */
export type CycleManifestLookup = ReadonlyMap<string, CyclePackageManifest>;

//endregion

//region Warning parsing

/**
 Warning prefixes pnpm has written before the cycle sentence.

 The first is pnpm 12's plain prefix, captured from `pnpm install --lockfile-only
 --frozen-lockfile` on 2026-12-16; the second is the older formatted prefix the
 package's first filter was written against.
 */
const CYCLE_WARNING_PREFIXES = [
  '[WARN] There are cyclic workspace dependencies: ',
  '\u2009WARN\u2009 There are cyclic workspace dependencies: ',
] as const;

/**
 Paragraph-separating character between two loops in one pnpm cycle warning.
 */
const LOOP_SEPARATOR = ';';

/**
 Member-separating character inside one loop of a pnpm cycle warning.
 */
const MEMBER_SEPARATOR = ',';

/**
 Directory segment every workspace package path contains.
 */
const PACKAGE_SEGMENT = 'package/';

//endregion

//region Workspace manifests

/**
 Name of the workspace file that marks the repository root.
 */
const WORKSPACE_FILE = 'pnpm-workspace.yaml';

/**
 Whether a decoded JSON value is an object with named members.

 @param value - decoded JSON value

 @returns whether member lookup is safe on the value

 @example
 ```ts
 isJsonObject({ name: 'x' }); // true
 ```
 */
function isJsonObject(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 Read a manifest as a cycle lookup value, empty when the manifest is unreadable or not an object.

 @param path - absolute path of the manifest

 @returns manifest fields the cycle rule reads

 @example
 ```ts
 await cycleManifestAt('/repo/package/a/b/package.json');
 ```
 */
async function cycleManifestAt(path: string,): Promise<CyclePackageManifest> {
  try {
    /**
     Value decoded from the manifest text.
     */
    const decoded: unknown = JSON.parse(
      await readFile(
        path,
        'utf8',
      ),
    );
    if (!isJsonObject(decoded,))
      return {};
    /**
     Package name the manifest declares, when it is a string.
     */
    const {name} = decoded;
    /**
     Development dependency field the manifest declares, when it is an object.
     */
    const {devDependencies} = decoded;
    /**
     Development dependency names gathered from the field.
     */
    const names: Record<string, string> = {};
    if (isJsonObject(devDependencies,)) {
      for (const [dependencyName, specifier,] of Object.entries(devDependencies,)) {
        if ((typeof specifier) === 'string')
          names[dependencyName] = specifier;
      }
    }
    return {
      ...((typeof name) === 'string' ? { name, } : {}),
      devDependencies: names,
    };
  }
  catch (error) {
    if (!isAbsentPathError(error,))
      process.stderr
        .write(`task-pnpm: could not read ${path}: ${caughtValueText(error,)}\n`,);
    return {};
  }
}

/**
 Whether an error says a path does not exist.

 @param error - caught value to inspect

 @returns whether the path is simply absent

 @example
 ```ts
 isAbsentPathError({ code: 'ENOENT' }); // true
 ```
 */
function isAbsentPathError(error: unknown,): boolean {
  return ((typeof error) === 'object')
    && (error !== null)
    && ('code' in error)
    && (error.code === 'ENOENT');
}

/**
 Walk up from a starting folder to the folder holding `pnpm-workspace.yaml`.

 @param start - absolute folder to begin at

 @returns holder whose `root` member is present when the file was found

 @example
 ```ts
 await repositoryRootAbove({ start: '/repo/package/a/b' }); // { root: '/repo' }
 ```
 */
async function repositoryRootAbove({
  start,
}: {
  readonly start: string;
},): Promise<{ readonly root?: string }> {
  /**
   Folder being tested for the workspace file.
   */
  const state = { directory: start, };
  for (;;) {
    try {
      /**
       File information of the workspace marker.
       */
      /* oxlint-disable-next-line eslint/no-await-in-loop -- the walk tries one ancestor at a time: the next folder is this one's parent, known only after this attempt. */
      const marker = await lstat(join(
        state.directory,
        WORKSPACE_FILE,
      ),);
      if (marker.isFile())
        return { root: state.directory, };
    }
    catch (error) {
      if (!isAbsentPathError(error,))
        throw error;
    }
    /**
     Parent folder of the folder under test.
     */
    const parent = dirname(state.directory,);
    if (parent === state.directory)
      return {};
    state.directory = parent;
  }
}

/**
 Read every workspace package manifest under `package/*\/*` into a cycle lookup.

 @returns manifest lookup keyed by absolute package folder

 @example
 ```ts
 await workspaceCycleManifests();
 ```
 */
async function workspaceCycleManifests(): Promise<CycleManifestLookup> {
  /**
   Root found above this module, absent when no workspace marker exists.
   */
  const { root, } = await repositoryRootAbove({
    start: import.meta.dirname,
  },);
  /**
   Lookup being filled, keyed by absolute package folder.
   */
  const manifests = new Map<string, CyclePackageManifest>();
  if (root === undefined)
    return manifests;
  /**
   Package folders to read manifests from.
   */
  const packageDirectories = await (async function packageFolders(): Promise<readonly string[]> {
    try {
      /**
       Category folders under `package/`.
       */
      const categories = await readdir(
        join(
          root,
          'package',
        ),
        { withFileTypes: true, },
      );
      /**
       Package folders under each category, in category order.
       */
      const perCategory = await Promise.all(categories.filter(function isCategory(category,) {
        return category.isDirectory();
      },)
        .map(async function foldersIn(category,): Promise<readonly string[]> {
          /**
           Package folders under one category folder.
           */
          const names = await readdir(
            join(
              root,
              'package',
              category.name,
            ),
            { withFileTypes: true, },
          );
          return names.filter(function isFolder(entry,) {
            return entry.isDirectory();
          },)
            .map(function folderOf(entry,) {
              return join(
                root,
                'package',
                category.name,
                entry.name,
              );
            },);
        },),);
      return perCategory.flat();
    }
    catch (error) {
      process.stderr
        .write(`task-pnpm: could not list ${root}/package: ${caughtValueText(error,)}\n`,);
      return [];
    }
  })();
  /**
   Manifest reads of every package folder, in parallel.
   */
  const entries = await Promise.all(packageDirectories.map(async function readEntry(directory,) {
    return [
      directory,
      await cycleManifestAt(join(
        directory,
        'package.json',
      ),),
    ] as const;
  },));
  for (const [directory, manifest,] of entries)
    manifests.set(
      directory,
      manifest,
    );
  return manifests;
}

/**
 Manifest lookup loaded from the repository that holds this module.
 */
const workspaceManifests = await workspaceCycleManifests();

//endregion

//region Loop parsing

/**
 One parsed cycle warning: the loops it names, each one's member package folders.

 @param line - one line of pnpm output

 @returns holder whose `loops` member is present when the line is a cycle warning
 */
function cycleLoopsOf(line: string,): { readonly loops?: readonly (readonly string[])[] } {
  /**
   Prefix that matched this warning line, absent when the line is not one.
   */
  const prefix = CYCLE_WARNING_PREFIXES.find(function isPrefix(candidate,) {
    return line.startsWith(candidate,);
  },);
  if (prefix === undefined)
    return {};
  /**
   Text after the warning prefix, holding semicolon-separated loops.
   */
  const suffix = line.slice(prefix.length,);
  /**
   Every loop the warning names, split at semicolons.
   */
  const loops: string[][] = [];
  for (const rawLoop of suffix.split(LOOP_SEPARATOR,)) {
    /**
     Trimmed member paths of one loop.
     */
    const members: string[] = [];
    for (const rawMember of rawLoop.split(MEMBER_SEPARATOR,)) {
      /**
       Member path without surrounding whitespace.
       */
      const member = rawMember.trim();
      if (member === '')
        return {};
      if (!member.includes(PACKAGE_SEGMENT,))
        return {};
      members.push(member,);
    }
    if (members.length === 0)
      return {};
    loops.push(members,);
  }
  if (loops.length === 0)
    return {};
  return { loops, };
}

/**
 Whether one loop passes through a development dependency between two of its member packages.

 @param members - absolute package folders named as one loop

 @param manifests - manifest lookup to read the member manifests from

 @returns whether some member declares another member in `devDependencies`
 */
function loopPassesThroughDevelopmentDependency({
  members,
  manifests,
}: {
  readonly members: readonly string[];
  readonly manifests: CycleManifestLookup;
},): boolean {
  /**
   Names of every package in the loop.
   */
  const memberNames = new Set<string>();
  for (const member of members) {
    /**
     Manifest of the member package, absent when it could not be read.
     */
    const manifest = manifests.get(member,);
    if (manifest?.name === undefined)
      return false;
    memberNames.add(manifest.name,);
  }
  for (const member of members) {
    /**
     Manifest of the member package.
     */
    const manifest = manifests.get(member,);
    if (manifest === undefined)
      return false;
    for (const dependencyName of Object.keys(manifest.devDependencies ?? {},)) {
      if (dependencyName === manifest.name)
        continue;
      if (memberNames.has(dependencyName,))
        return true;
    }
  }
  return false;
}

/**
 Tests whether a line is a cycle warning whose every loop passes through a development dependency.

 @param line - one line of pnpm output

 @param manifests - manifest lookup; the repository's own workspace manifests when omitted

 @returns whether the warning should be suppressed

 @example
 ```ts
 isAllowedCycleWarning({
  line: ' WARN  There are cyclic workspace dependencies: /repo/package/a/core, /repo/package/b/core',
});
 ```
 */
export function isAllowedCycleWarning({
  line,
  manifests = workspaceManifests,
}: {
  readonly line: string;
  readonly manifests?: CycleManifestLookup
},): boolean {
  /**
   Loops parsed from the warning line, absent when the line is not one.
   */
  const { loops, } = cycleLoopsOf(line,);
  if (loops === undefined)
    return false;
  return loops.every(function loopIsAllowed(members,) {
    return loopPassesThroughDevelopmentDependency({
      members,
      manifests,
    },);
  },);
}

/**
 Filters pnpm output, removing only cycle warnings whose every loop passes through a development dependency.

 @param output - raw pnpm standard output or standard error content

 @param manifests - manifest lookup; the repository's own workspace manifests when omitted

 @returns filtered output with allowed cycle warnings removed

 @example
 ```ts
 filterPnpmOutput({ output: 'other warning\n', });
 ```
 */
export function filterPnpmOutput({
  output,
  manifests = workspaceManifests,
}: {
  readonly output: string;
  readonly manifests?: CycleManifestLookup
},): string {
  if (output.length === 0)
    return '';
  /**
   Source output split per line so each warning can be judged independently.
   */
  const lines = output.split('\n',);
  /**
   Lines that survive the cycle-warning filter.
   */
  const kept = lines.filter(function keepLine(line,) {
    return !isAllowedCycleWarning({
      line,
      manifests,
    },);
  },);
  return kept.join('\n',);
}

//endregion
