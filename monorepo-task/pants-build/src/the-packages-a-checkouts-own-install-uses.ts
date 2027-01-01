/**
 Tells the sandbox setup which store folder holds each dependency, by reading the links of the checkout's own pnpm
 install. The shared store is never listed: it holds one folder for every graph a package was ever installed in, and
 for a package that depends on a `link:` override, one more for every checkout that installed it. A package the install
 does not hold as the sandbox's lockfile names it is answered with {@link NOT_INSTALLED_AS_NAMED}, never with another
 folder: a step that loads it then fails, while another version found silently would be worse than none.

 This file runs inside the Pants sandbox (with Node's type stripping), so it imports only `node:` modules and
 sibling files the `sandbox_setup` target of the root `BUILD` file lists.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-sync -- scoped suppression justified in README.md */

import {
  existsSync,
  readFileSync,
  realpathSync,
} from 'node:fs';
import {
  join,
} from 'node:path';

import {
  firstDifference,
  lockTables,
  NO_DIFFERENCE,
} from './compare-what-two-pnpm-lockfiles-hold-for-a-package.ts';
import {
  parseLockImporters,
} from './sandbox.ts';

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
 Stands for "the checkout's install does not hold this package as the sandbox's lockfile names it".
 */
export const NOT_INSTALLED_AS_NAMED: unique symbol = Symbol('pnpm-lock.yaml names a package the install does not hold',);

/**
 The checkout's install, asked for one dependency at a time.
 */
export type CheckoutInstall = {
  readonly checkoutRoot: string;
  readonly folderOf: (dependency: AskedDependency,) => string | typeof NOT_INSTALLED_AS_NAMED;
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
      `sandbox setup: ${checkoutRoot} has no pnpm install, so no package can be linked (${path} cannot be read); run pnpm install in ${checkoutRoot}`,
      { cause: error, },
    );
  }
}

/**
 Opens a checkout's own install for a sandbox.

 What is linked has to be what the sandbox's lockfile says, or a step would be cached as made with packages it was not
 made with. pnpm records the lockfile of its install; when that is the sandbox's lockfile byte for byte, there is
 nothing more to compare. Otherwise a dependency counts as installed only when it stands in both with the same version
 and the same entries for everything it depends on, so a change elsewhere in the lockfile leaves nothing out.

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
   Says whether the install holds a dependency as the sandbox's lockfile names it.

   @param importer - importer asking

   @param name - dependency name

   @param version - version `sandbox-deps.json` gives it

   @returns whether it does

   @example
   ```ts
   holdsAsNamed({ importer: '.', name: 'execa', version: '10.2.1', });
   ```
   */
  function holdsAsNamed({
    importer,
    name,
    version,
  }: AskedDependency,): boolean {
    if (compared === undefined)
      return true;
    /**
     Version the install gave this importer.
     */
    const installedVersion = compared.importers
      .get(importer,)
      ?.get(name,)
      ?.version;
    if (installedVersion !== version)
      return false;
    /**
     Snapshot key of the dependency: its own name and version, or for an alias the version alone.
     */
    const ownName = `${name}@${version}`;
    /**
     First entry that is not the same in both lockfiles.
     */
    const differs = firstDifference({
      start: compared.wanted
        .snapshots
        .has(ownName,)
        ? ownName
        : version,
      wanted: compared.wanted,
      installed: compared.installed,
      seen: compared.seen,
    },);
    return differs === NO_DIFFERENCE;
  }

  return {
    checkoutRoot,
    folderOf: function folderOf(dependency: AskedDependency,): string | typeof NOT_INSTALLED_AS_NAMED {
      if (!holdsAsNamed(dependency,))
        return NOT_INSTALLED_AS_NAMED;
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
       What the root importer takes under this name.
       */
      const atRoot = rootVersions[name];
      /**
       Whether pnpm left the importer's own link out in favour of the root's.
       */
      const onlyAtRoot = (!existsSync(ownLink,)) && (atRoot?.version === version);
      /**
       The link to follow.
       */
      const link = onlyAtRoot
        ? join(
          checkoutRoot,
          'node_modules',
          name,
        )
        : ownLink;
      // A link that is absent, or leads to a folder that is gone, is a package the install does not hold.
      return existsSync(link,)
        ? realpathSync(link,)
        : NOT_INSTALLED_AS_NAMED;
    },
  };
}
