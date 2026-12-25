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
   How every refusal of a stale install begins.
   */
  const behind = `the install of ${checkoutRoot} is not the one its lockfile describes`;
  /**
   How every refusal of a stale install ends.
   */
  const repair = 'run pnpm install there, and if sandbox-deps.json is behind pnpm-lock.yaml write it again';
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

   @param importer - importer asking

   @param name - dependency name

   @param version - version `sandbox-deps.json` gives it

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
    if (installedVersion !== version) {
      /**
       What the install has instead.
       */
      const has = installedVersion === undefined
        ? `has no ${name} for it`
        : `has ${name}@${installedVersion}`;
      throw new Error(`${behind}: ${importer} takes ${name}@${version} and the install ${has}; ${repair}`,);
    }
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
    if (differs !== NO_DIFFERENCE) {
      throw new Error(`${behind}: ${importer} takes ${name}@${version}, and ${differs} differs; ${repair}`,);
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
