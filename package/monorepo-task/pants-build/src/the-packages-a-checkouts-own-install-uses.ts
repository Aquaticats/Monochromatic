/**
 Tells the sandbox setup which store folder holds each dependency, by reading the links of the checkout's own pnpm
 install. The shared store is never listed: it holds one folder for every graph a package was ever installed in, and
 for a package that depends on a `link:` override, one more for every checkout that installed it.

 This file runs inside the Pants sandbox (with Node's type stripping), so it imports only `node:` modules and
 sibling files the `sandbox_setup` target of the root `BUILD` file lists.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-sync -- scoped suppression justified in README.md */

import {
  existsSync,
  readFileSync,
  readlinkSync,
  realpathSync,
} from 'node:fs';
import {
  dirname,
  join,
} from 'node:path';

import {
  parseLockImporters,
} from './sandbox.ts';

//region Finding the checkout

/**
 Process number of the first process, above which there is nothing to ask.
 */
const FIRST_PROCESS = 1;

/**
 Stands for "no folder above holds `pants.toml`".
 */
const NO_BUILD_ROOT: unique symbol = Symbol('no build root',);

/**
 Folder holding `pants.toml` at or above a folder, which is how Pants itself finds what it builds.

 @param start - absolute folder to start at

 @returns that folder, or {@link NO_BUILD_ROOT}

 @example
 ```ts
 buildRootAtOrAbove('/home/me/checkout/package/a/core'); // '/home/me/checkout'
 ```
 */
function buildRootAtOrAbove(start: string,): string | typeof NO_BUILD_ROOT {
  /**
   Folder looked at.
   */
  let current = start;
  while (!existsSync(join(current, 'pants.toml',),)) {
    /**
     Folder above it.
     */
    const parent = dirname(current,);
    if (parent === current)
      return NO_BUILD_ROOT;
    current = parent;
  }
  return current;
}

/**
 Parent of one process, from `/proc/<process>/stat`. The program name there can hold spaces and parentheses,
 so the fields are counted after its last closing parenthesis.

 @param processNumber - process asked about

 @returns process number of its parent

 @example
 ```ts
 parentOf(process.pid); // process.ppid
 ```
 */
function parentOf(processNumber: number,): number {
  /**
   The process's status line.
   */
  const status = readFileSync(
    `/proc/${String(processNumber,)}/stat`,
    'utf8',
  );
  /**
   State, then parent, after the name.
   */
  const [, parent,] = status.slice(status.lastIndexOf(')',) + ') '.length,)
    .split(' ',);
  return Number(parent,);
}

/**
 Finds the checkout a sandbox was made from. A sandbox is a folder of copies outside the checkout with no
 `node_modules`, and Pants passes it no path back. The process that runs a sandboxed step is Pants itself, whose
 working folder lies in the checkout: the build root under `pantsd`, the folder the command was typed in without it.

 @param sandboxRoot - root of the sandbox, which holds a `pants.toml` of its own and is passed over

 @param startProcess - nearest process to ask, the parent of this one

 @returns build root of the nearest process that works in one

 @throws Error when no process up to the first one works in a build root, or `/proc` does not answer

 @example
 ```ts
 checkoutOfSandbox({ sandboxRoot, startProcess: process.ppid, });
 ```
 */
export function checkoutOfSandbox({
  sandboxRoot,
  startProcess,
}: {
  readonly sandboxRoot: string;
  readonly startProcess: number;
},): string {
  /**
   What could not be done, as every failure begins.
   */
  const failure = `cannot tell which checkout the sandbox ${sandboxRoot} was made from`;
  /**
   Process asked now.
   */
  let asked = startProcess;
  while (asked > FIRST_PROCESS) {
    try {
      /**
       Build root the asked process works in.
       */
      const root = buildRootAtOrAbove(readlinkSync(`/proc/${String(asked,)}/cwd`,),);
      if ((root !== NO_BUILD_ROOT) && (root !== sandboxRoot))
        return root;
      asked = parentOf(asked,);
    }
    catch (error) {
      throw new Error(
        `${failure}: /proc does not tell what process ${String(asked,)} works in (this needs Linux)`,
        { cause: error, },
      );
    }
  }
  throw new Error(`${failure}: no process that led to this one works in a folder with pants.toml at or above it; run the step through pants from inside the checkout`,);
}

//endregion Finding the checkout

//region Comparing the install with the lockfile

/**
 The `packages` and `snapshots` tables of a lockfile: the text of each entry by its key.
 */
type LockTables = {
  readonly packages: ReadonlyMap<string, string>;
  readonly snapshots: ReadonlyMap<string, string>;
};

/**
 Indentation of an entry's key inside a table.
 */
const KEY_INDENT = '  ';

/**
 Indentation of one dependency inside a snapshot entry.
 */
const DEPENDENCY_INDENT = '      ';

/**
 Removes the quotes pnpm puts around a key that begins with `@`.

 @param text - key or name as the lockfile writes it

 @returns the text without them

 @example
 ```ts
 unquoted("'@types/node'"); // '@types/node'
 ```
 */
function unquoted(text: string,): string {
  return text.startsWith("'",) && text.endsWith("'",)
    ? text.slice(
      1,
      -1,
    )
    : text;
}

/**
 Reads the two tables of a lockfile, in one pass over its lines.

 @param text - lockfile contents

 @returns both tables

 @example
 ```ts
 lockTables(readFileSync('pnpm-lock.yaml', 'utf8'));
 ```
 */
function lockTables(text: string,): LockTables {
  /**
   Both tables as they grow, each entry as its lines.
   */
  const tables = {
    packages: new Map<string, string>(),
    snapshots: new Map<string, string>(),
  };
  /**
   Table and key of the entry the next indented lines belong to.
   */
  const at: {
    table?: Map<string, string>;
    key?: string;
  } = {};
  for (const line of text.split('\n',)) {
    if (line === '')
      continue;
    if (!line.startsWith(' ',)) {
      delete at.key;
      if (line === 'packages:')
        at.table = tables.packages;
      else if (line === 'snapshots:')
        at.table = tables.snapshots;
      else
        delete at.table;
      continue;
    }
    if (at.table === undefined)
      continue;
    if (line.startsWith(KEY_INDENT,) && (line.charAt(KEY_INDENT.length,) !== ' ')) {
      /**
       Key line without its indentation and without the empty value some carry.
       */
      const written = line.slice(KEY_INDENT.length,)
        .replace(
          ': {}',
          ':',
        );
      at.key = unquoted(written.slice(
        0,
        -1,
      ),);
      at.table
        .set(
          at.key,
          '',
        );
      continue;
    }
    if (at.key !== undefined) {
      at.table
        .set(
          at.key,
          `${at.table
            .get(at.key,)
            ?? ''}${line}\n`,
        );
    }
  }
  return tables;
}

/**
 Snapshot keys of the packages one snapshot entry depends on. A `link:` dependency has no entry: it leads to a
 folder of the checkout, whose files the sandbox holds as inputs.

 @param entry - text of the entry

 @param snapshots - table the keys are looked up in

 @returns one key for each dependency

 @example
 ```ts
 dependenciesOf({ entry, snapshots, });
 ```
 */
function dependenciesOf({
  entry,
  snapshots,
}: {
  readonly entry: string;
  readonly snapshots: ReadonlyMap<string, string>;
},): readonly string[] {
  return entry.split('\n',)
    .filter(function namesDependency(line: string,): boolean {
      return line.startsWith(DEPENDENCY_INDENT,) && line.includes(': ',);
    },)
    .flatMap(function keyOf(line: string,): readonly string[] {
      /**
       Where the name ends.
       */
      const colon = line.indexOf(': ',);
      /**
       Dependency name.
       */
      const name = unquoted(line.slice(
        DEPENDENCY_INDENT.length,
        colon,
      ),);
      /**
       Version, or for an alias the whole key.
       */
      const reference = unquoted(line.slice(colon + ': '.length,),);
      if (reference.startsWith('link:',))
        return [];
      /**
       Key when the dependency goes by its own name.
       */
      const ownName = `${name}@${reference}`;
      return [snapshots.has(ownName,) ? ownName : reference,];
    },);
}

/**
 Says whether two lockfiles hold the same packages for one dependency and everything it depends on.

 @param start - snapshot key of the dependency

 @param wanted - tables of the lockfile the sandbox holds

 @param installed - tables of the lockfile the install was made from

 @param seen - keys already found the same, which grows

 @returns the first key that differs, or `undefined`

 @mutates seen - gains every key found the same

 @example
 ```ts
 firstDifference({ start: 'execa@10.2.1', wanted, installed, seen: new Set(), });
 ```
 */
function firstDifference({
  start,
  wanted,
  installed,
  seen,
}: {
  readonly start: string;
  readonly wanted: LockTables;
  readonly installed: LockTables;
  readonly seen: Set<string>;
},): string | undefined {
  /**
   Keys still to compare.
   */
  const waiting = [start,];
  while (waiting.length > 0) {
    /**
     Key compared now.
     */
    const key = waiting.pop();
    if ((key === undefined) || seen.has(key,))
      continue;
    /**
     The entry the sandbox's lockfile holds.
     */
    const entry = wanted.snapshots
      .get(key,);
    /**
     Where the peers in a snapshot key begin, after which the `packages` table does not go.
     */
    const peers = key.indexOf('(',);
    /**
     Key in the `packages` table.
     */
    const packageKey = peers === (-1)
      ? key
      : key.slice(
        0,
        peers,
      );
    if ((entry === undefined)
      || (installed.snapshots
        .get(key,)
        !== entry)
      || (installed.packages
        .get(packageKey,)
        !== wanted.packages
          .get(packageKey,)))
      return key;
    seen.add(key,);
    waiting.push(...dependenciesOf({
      entry,
      snapshots: wanted.snapshots,
    },),);
  }
  return undefined;
}

//endregion Comparing the install with the lockfile

//region Reading the install

/**
 Where pnpm records the lockfile an install was made from.
 */
const INSTALLED_LOCKFILE = 'node_modules/.pnpm/lock.yaml';

/**
 Each dependency of one importer as `sandbox-deps.json` gives it: a store dependency has a version, a workspace
 dependency none.
 */
export type ImporterVersions = Readonly<Record<string, {
  readonly kind: string;
  readonly version?: string;
}>>;

/**
 One dependency asked for.
 */
export type AskedDependency = {
  readonly importer: string;
  readonly name: string;
  readonly version: string;
};

/**
 The checkout's install, asked for one dependency at a time.
 */
export type CheckoutInstall = {
  readonly folderOf: (dependency: AskedDependency,) => string;
};

/**
 Reads a file the install has to hold.

 @param path - file

 @param checkoutRoot - checkout, for the message

 @returns its contents

 @throws Error naming `pnpm install` when it cannot be read

 @example
 ```ts
 readOfInstall({ path, checkoutRoot, });
 ```
 */
function readOfInstall({
  path,
  checkoutRoot,
}: {
  readonly path: string;
  readonly checkoutRoot: string;
},): string {
  try {
    return readFileSync(
      path,
      'utf8',
    );
  }
  catch (error) {
    throw new Error(
      `${checkoutRoot} has no pnpm install to take packages from: ${path} cannot be read; run pnpm install there`,
      { cause: error, },
    );
  }
}

/**
 Opens a checkout's own install for a sandbox.

 What the install holds has to be what the sandbox's lockfile says, or a step would be cached as made with packages it
 was not made with. pnpm records the lockfile of its install; when that is the sandbox's lockfile byte for byte, there
 is nothing more to compare. Otherwise each asked dependency has to stand in both with the same version and the same
 entries for everything it depends on, so a change elsewhere in the lockfile stops no step.

 @param checkoutRoot - checkout the sandbox was made from

 @param sandboxRoot - root of the sandbox

 @param rootVersions - dependencies of the root importer, which pnpm links only at the root when another importer
 asks for the same version (`dedupeDirectDeps`)

 @returns the install

 @throws Error when the checkout has no install

 @example
 ```ts
 openCheckoutInstall({ checkoutRoot, sandboxRoot, rootVersions, }).folderOf({ importer: '.', name: 'execa', version: '10.2.1', });
 ```
 */
export function openCheckoutInstall({
  checkoutRoot,
  sandboxRoot,
  rootVersions,
}: {
  readonly checkoutRoot: string;
  readonly sandboxRoot: string;
  readonly rootVersions: ImporterVersions;
},): CheckoutInstall {
  /**
   Lockfile the sandbox holds.
   */
  const wantedText = readFileSync(
    join(
      sandboxRoot,
      'pnpm-lock.yaml',
    ),
    'utf8',
  );
  /**
   Lockfile the install was made from.
   */
  const installedText = readOfInstall({
    path: join(
      checkoutRoot,
      INSTALLED_LOCKFILE,
    ),
    checkoutRoot,
  },);
  /**
   What is read out of the two lockfiles, only when they differ.
   */
  const compared = wantedText === installedText
    ? undefined
    : {
      wanted: lockTables(wantedText,),
      installed: lockTables(installedText,),
      importers: parseLockImporters(installedText,),
      seen: new Set<string>(),
    };

  /**
   Fails when the install holds other packages for a dependency than the sandbox's lockfile names.

   @param dependency - dependency asked for

   @throws Error saying what differs

   @example
   ```ts
   refuseAnotherInstall({ importer: '.', name: 'execa', version: '10.2.1', });
   ```
   */
  function refuseAnotherInstall({
    importer,
    name,
    version,
  }: AskedDependency,): void {
    if (compared === undefined)
      return;
    /**
     Version the install gave this importer.
     */
    const installedVersion = compared.importers
      .get(importer,)
      ?.get(name,)
      ?.version;
    /**
     Snapshot key of the dependency: its own name and version, or for an alias the version alone.
     */
    const ownName = `${name}@${version}`;
    /**
     First entry that is not the same in both lockfiles.
     */
    const differs = installedVersion === version
      ? firstDifference({
        start: compared.wanted
          .snapshots
          .has(ownName,)
          ? ownName
          : version,
        wanted: compared.wanted,
        installed: compared.installed,
        seen: compared.seen,
      },)
      : `${name}@${installedVersion ?? 'not installed'}`;
    if (differs !== undefined) {
      throw new Error(`the install of ${checkoutRoot} is not the one its lockfile describes: ${importer} takes ${name}@${version}, and ${differs} differs; run pnpm install there, and if sandbox-deps.json is behind pnpm-lock.yaml write it again`,);
    }
  }

  return {
    folderOf: function folderOf(dependency: AskedDependency,): string {
      refuseAnotherInstall(dependency,);
      /**
       Importer, name and version asked for.
       */
      const {
        importer,
        name,
        version,
      } = dependency;
      /**
       Where the importer's own link stands.
       */
      const ownLink = join(
        checkoutRoot,
        importer,
        'node_modules',
        name,
      );
      /**
       The link to follow: the root's when pnpm left the importer's out in its favour.
       */
      const link = (!existsSync(ownLink,)) && (rootVersions[name]?.version === version)
        ? join(
          checkoutRoot,
          'node_modules',
          name,
        )
        : ownLink;
      try {
        return realpathSync(link,);
      }
      catch (error) {
        throw new Error(
          `the install of ${checkoutRoot} links no folder for ${name}@${version} of ${importer} at ${link}; run pnpm install there`,
          { cause: error, },
        );
      }
    },
  };
}

//endregion Reading the install
