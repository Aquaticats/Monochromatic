import {
  glob,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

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
 Files a build writes that Node loads, in the folders a package ships built files from.
 */
const BUILT_SCRIPTS = '{bundle,dist}/**/*.{cjs,js,mjs}';

/**
 Lists workspace dependency names across the runtime dependency fields.

 @param entry - Workspace package.

 @param workspace - Workspace packages by name.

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
  }: {
    readonly entry: WorkspaceEntry;
    readonly workspace: ReadonlyMap<string, WorkspaceEntry>;
  },
): readonly string[] {
  return DEPENDENCY_FIELDS.flatMap(function namesIn(field,) {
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
 Text of every built script of one package, empty when it has none.

 @param packageDirectory - Absolute package directory.

 @returns The files' contents, joined.

 @example
 ```ts
 await builtText({ packageDirectory: '/repo/package/kv-store/memoize' });
 ```
 */
async function builtText({ packageDirectory, }: { readonly packageDirectory: string; },): Promise<string> {
  /**
   Built scripts, relative to the package.
   */
  const paths = await Array.fromAsync(glob(
    BUILT_SCRIPTS,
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
 The runtime dependencies a package's built files load, and theirs in turn:
 the workspace packages whose own built files must exist before the package's tests can import it.
 A test task builds nothing, so its caller builds these.

 @param entry - Built workspace package.

 @param repositoryRoot - Repository root holding the packages.

 @param workspace - Workspace packages by name.

 @returns Each needed package once.

 @example
 ```ts
 await dependenciesLoadedByBuild({ entry, repositoryRoot: '/repo', workspace });
 ```
 */
export async function dependenciesLoadedByBuild(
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
  const needed = new Map<string, WorkspaceEntry>();
  /**
   Packages whose built files are still to be read; grows while it is walked.
   */
  const pending: WorkspaceEntry[] = [entry,];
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
    const text = await builtText({ packageDirectory: join(
      repositoryRoot,
      current.directory,
    ), },);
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
