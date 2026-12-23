/**
 Checks the closure rule's Ubuntu package table and its list of packages that cannot be checked on Linux.

 The closure job installs the Ubuntu packages the table names, and a package folder that does not exist would point the
 install at nothing while leaving a real package unlisted. Every folder in both tables must therefore be a Cargo package
 folder of this checkout, and each apt name must be one installable package name.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  existsSync,
  statSync,
} from 'node:fs';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  RUST_CLOSURE_PACKAGES_NOT_CHECKED_ON_LINUX,
  RUST_CLOSURE_UBUNTU_PACKAGES,
} from '../dist/final/node/rust-closure-ubuntu-packages.mjs';

/**
 The repository root, which the test runner does not leave as the working directory: a test file runs from its package
 folder, so a bare relative path would name no file at all.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The characters a Debian package name may start with.
 */
const PACKAGE_NAME_FIRST = 'abcdefghijklmnopqrstuvwxyz0123456789';

/**
 The Debian package-name characters after the first character.
 */
const PACKAGE_NAME_REST = 'abcdefghijklmnopqrstuvwxyz0123456789+.-';

/**
 Whether a string is a plain Debian package name: a lower-case letter or digit, then lower-case letters, digits, `+`,
 `.` or `-`.

 A name with a space, a slash or a leading dash would either reach apt as several words or be read as an option.

 @param name - candidate apt package name

 @returns true when the name has the Debian package-name shape
 */
function isPackageName(name: string,): boolean {
  /**
   The first character of the name.
   */
  const [first,] = name;
  if (first === undefined) return false;
  if (!PACKAGE_NAME_FIRST.includes(first,)) return false;
  for (const character of name.slice(1,)) {
    if (!PACKAGE_NAME_REST.includes(character,)) return false;
  }
  return true;
}

/**
 Whether a repository-relative package folder holds a regular `Cargo.toml`.

 @param folder - package folder relative to the repository root

 @returns true when the folder and its manifest are files
 */
function holdsCargoManifest(folder: string,): boolean {
  /**
   The manifest path inside the package folder.
   */
  const manifest = join(repositoryRoot, folder, 'Cargo.toml',);
  return existsSync(manifest,) && statSync(manifest,).isFile();
}

/**
 One package folder paired with the name of the table that named it.
 */
type NamedFolder = { readonly table: string; readonly folder: string };

/**
 The package folders the two tables name, paired with the table that named them.
 */
const namedFolders: readonly NamedFolder[] = [
  ...Object.keys(RUST_CLOSURE_UBUNTU_PACKAGES,).map(function fromPackages(folder,) {
    return { table: 'RUST_CLOSURE_UBUNTU_PACKAGES', folder, };
  },),
  ...Object.keys(RUST_CLOSURE_PACKAGES_NOT_CHECKED_ON_LINUX,).map(function fromNotChecked(folder,) {
    return { table: 'RUST_CLOSURE_PACKAGES_NOT_CHECKED_ON_LINUX', folder, };
  },),
];

//region Every named folder is a Cargo package

await describe({
  name: 'the closure Ubuntu package tables',
  children: [
    ...namedFolders.map(function folderCase({ table, folder, },) {
      return it({
        name: `${table} names ${folder}, which exists and holds a Cargo.toml`,
        fn: async function checkFolder() {
          expect(holdsCargoManifest(folder,),).toBe(true,);
        },
      },);
    },),
    it({
      name: 'names each folder only once across both tables',
      fn: async function noOverlap() {
        /**
         The package folders named by the apt table.
         */
        const aptFolders = new Set(Object.keys(RUST_CLOSURE_UBUNTU_PACKAGES,),);
        /**
         The folders named by both tables.
         */
        const both = Object.keys(RUST_CLOSURE_PACKAGES_NOT_CHECKED_ON_LINUX,)
          .filter(function inAptTable(folder,) {
            return aptFolders.has(folder,);
          },);
        expect(both,).toEqual([],);
      },
    },),
  ],
},);

//endregion Every named folder is a Cargo package

//region The tables hold usable entries

await describe({
  name: 'the closure Ubuntu package values',
  children: [
    it({
      name: 'lists at least one apt package per package folder and no blank or whitespace-breaking name',
      fn: async function validPackageNames() {
        for (const names of Object.values(RUST_CLOSURE_UBUNTU_PACKAGES,)) {
          expect(names.length,).toBeGreaterThan(0,);
          for (const name of names) {
            expect(isPackageName(name,),).toBe(true,);
          }
        }
      },
    },),
    it({
      name: 'gives every package left out of the Linux check a non-empty reason',
      fn: async function reasonsPresent() {
        for (const reason of Object.values(RUST_CLOSURE_PACKAGES_NOT_CHECKED_ON_LINUX,)) {
          expect(reason.trim().length,).toBeGreaterThan(0,);
        }
      },
    },),
  ],
},);

//endregion The tables hold usable entries
