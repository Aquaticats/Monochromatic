import {
  glob,
  readFile,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
} from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { isJsonRecord, } from './json-shape.ts';
import type { WorkspaceEntry, } from './registry-read.ts';

//region Workspace packages a package's built files load

/**
 Logger root for dependency reads.
 */
const moduleLogger = tagged({ tag: 'pnpr-dependencies', },);

/**
 Manifest fields whose workspace packages must publish first, because installers resolve them.
 `devDependencies` are left out:
 installers never fetch them,
 each build task resolves its own development inputs from the workspace,
 and the first CI run (34913557042) showed dev edges fold nearly every package into one cycle,
 so one failing config package blocked the whole workspace.
 */
const DEPENDENCY_FIELDS = [
  'dependencies',
  'peerDependencies',
  'optionalDependencies',
] as const;

/**
 Manifest fields a package's own sources may reach a workspace package through.
 */
const SOURCE_DEPENDENCY_FIELDS = [
  ...DEPENDENCY_FIELDS,
  'devDependencies',
] as const;

/**
 Files a build writes that Node loads, in the folders a package ships built files from.
 */
const BUILT_SCRIPTS = '{bundle,dist}/**/*.{cjs,js,mjs}';

/**
 A package's own TypeScript: what its tests are written in.
 */
const OWN_SOURCES = '{*.ts,src/**/*.ts}';

/**
 Folder every workspace package lies under.
 */
const PACKAGES_FOLDER = 'package/';

/**
 Lists workspace dependency names across dependency fields.

 @param entry - Workspace package.

 @param workspace - Workspace packages by name.

 @param fields - Manifest fields to read, the runtime ones unless given.

 @returns Names of workspace packages the entry depends on.

 @example
 ```ts
 workspaceDependencyNames({ entry, workspace });
 ```
 */
export function workspaceDependencyNames(
  {
    entry,
    workspace,
    fields = DEPENDENCY_FIELDS,
  }: {
    readonly entry: WorkspaceEntry;
    readonly workspace: ReadonlyMap<string, WorkspaceEntry>;
    readonly fields?: readonly string[];
  },
): readonly string[] {
  return fields.flatMap(function namesIn(field,) {
    /**
     One dependency map from the manifest.
     */
    const dependencies = entry.manifest[field];
    return isJsonRecord(dependencies,)
      ? Object.keys(dependencies,)
        .filter(function inWorkspace(name,) {
          return workspace.has(name,);
        },)
      : [];
  },);
}

/**
 Text of every file of one package that a pattern matches, empty when none does.

 @param packageDirectory - Absolute package directory.

 @param pattern - Glob relative to it.

 @returns The files' contents, joined.

 @example
 ```ts
 await textOf({ packageDirectory: '/repo/package/kv-store/memoize', pattern: BUILT_SCRIPTS });
 ```
 */
async function textOf(
  {
    packageDirectory,
    pattern,
  }: {
    readonly packageDirectory: string;
    readonly pattern: string;
  },
): Promise<string> {
  /**
   Matching files, relative to the package.
   */
  const paths = await Array.fromAsync(glob(
    pattern,
    { cwd: packageDirectory, },
  ),);
  return (await Promise.all(paths.map(async function readOne(path,) {
    return await readFile(
      join(
        packageDirectory,
        path,
      ),
      'utf8',
    );
  },),)).join('\n',);
}

/**
 Whether built text names a package as something to load: the name in quotes, alone or ahead of a subpath.

 @param text - Built scripts.

 @param name - Package name.

 @returns Whether some quoted specifier starts with the name.

 @example
 ```ts
 namesPackage({ text: 'import { x } from "@scope/a/sub";', name: '@scope/a' });
 // => true
 ```
 */
function namesPackage(
  {
    text,
    name,
  }: {
    readonly text: string;
    readonly name: string;
  },
): boolean {
  return [
    '"',
    "'",
  ].some(function quotedWith(quote,) {
    return text.includes(`${quote}${name}${quote}`,) || text.includes(`${quote}${name}/`,);
  },);
}

/**
 The dependencies a package's sources reach by a relative path into their build,
 such as `../../../logger/core/dist/` in a test that starts a program of its own.

 @param entry - Workspace package.

 @param repositoryRoot - Repository root holding the packages.

 @param workspace - Workspace packages by name.

 @returns Those packages.

 @example
 ```ts
 await reachedByPath({ entry, repositoryRoot: '/repo', workspace });
 ```
 */
async function reachedByPath(
  {
    entry,
    repositoryRoot,
    workspace,
  }: {
    readonly entry: WorkspaceEntry;
    readonly repositoryRoot: string;
    readonly workspace: ReadonlyMap<string, WorkspaceEntry>;
  },
): Promise<readonly WorkspaceEntry[]> {
  /**
   The package's own sources.
   */
  const text = await textOf({
    packageDirectory: join(
      repositoryRoot,
      entry.directory,
    ),
    pattern: OWN_SOURCES,
  },);
  return workspaceDependencyNames({
    entry,
    workspace,
    fields: SOURCE_DEPENDENCY_FIELDS,
  },)
    .flatMap(function reached(name,) {
      /**
       Workspace entry of a declared dependency.
       */
      const dependency = workspace.get(name,);
      if (dependency === undefined)
        return [];
      /**
       The ways a relative path ends at it: through its category folder from anywhere,
       and by its own folder name from a package of the same category.
       */
      const folders = [
        dependency.directory
          .slice(PACKAGES_FOLDER.length,),
        ...(dirname(dependency.directory,) === dirname(entry.directory,) ? [basename(dependency.directory,),] : []),
      ];
      return folders.some(function isReached(folder,) {
        return text.includes(`../${folder}/dist/`,);
      },)
        ? [dependency,]
        : [];
    },);
}

/**
 The workspace packages whose built files must exist before a package's tests can run:
 the runtime dependencies its built files load, and theirs in turn,
 and the dependencies its sources reach by a path into their build.
 A test task builds nothing, so its caller builds these.

 @param entry - Built workspace package.

 @param repositoryRoot - Repository root holding the packages.

 @param workspace - Workspace packages by name.

 @returns Each needed package once.

 @example
 ```ts
 await dependenciesToBuildBeforeTests({ entry, repositoryRoot: '/repo', workspace });
 ```
 */
export async function dependenciesToBuildBeforeTests(
  {
    entry,
    repositoryRoot,
    workspace,
  }: {
    readonly entry: WorkspaceEntry;
    readonly repositoryRoot: string;
    readonly workspace: ReadonlyMap<string, WorkspaceEntry>;
  },
): Promise<readonly WorkspaceEntry[]> {
  /**
   Needed packages by name, in the order found.
   */
  const needed = new Map<string, WorkspaceEntry>((await reachedByPath({
    entry,
    repositoryRoot,
    workspace,
  },))
    .map(function toPair(dependency,) {
      return [
        dependency.name,
        dependency,
      ] as const;
    },),);
  /**
   Packages whose built files are still to be read; grows while it is walked.
   */
  const pending: WorkspaceEntry[] = [
    entry,
    ...needed.values(),
  ];
  for (const current of pending) {
    /**
     Runtime dependencies this package declares that are not yet listed.
     */
    const declared = workspaceDependencyNames({
      entry: current,
      workspace,
    },)
      .filter(function isNew(name,) {
        return (name !== entry.name) && (!needed.has(name,));
      },);
    if (declared.length === 0)
      continue;
    /**
     What this package's build wrote.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- each read decides which packages are read next.
    const text = await textOf({
      packageDirectory: join(
        repositoryRoot,
        current.directory,
      ),
      pattern: BUILT_SCRIPTS,
    },);
    for (const name of declared) {
      /**
       Workspace entry of a declared dependency.
       */
      const dependency = workspace.get(name,);
      if ((dependency === undefined) || (!namesPackage({
        text,
        name,
      },)))
        continue;
      moduleLogger.debug(`${current.name} loads ${name} from its built files`,);
      needed.set(
        name,
        dependency,
      );
      pending.push(dependency,);
    }
  }
  return [...needed.values(),];
}

//endregion Workspace packages a package's built files load
