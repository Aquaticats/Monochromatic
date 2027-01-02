/**
 Keeps the `package_reads` line of every `BUILD` file in step with the package's own manifests.

 `pants test` starts a check again only when something changed that the check reads, and it learns what that is from the
 `BUILD` files alone. A package that uses another one without naming it would stay green while the other one broke it,
 until the nightly run that keeps no results
 (`doc/decision/pants-decides-which-checks-run-and-remembers-what-passed.md`).

 @module
 */

import { readFile, } from 'node:fs/promises';
import {
  dirname,
  join,
  posix,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { listFilesWithGit, } from '@monochromatic-dev/test-harness-core/ts/list-files-with-git.ts';

//region Reading what a package uses and what it names

/**
 The repository's root folder.
 */
const ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 How many folders deep a package lies: `package/<category>/<name>`.
 */
const FOLDERS_OF_A_PACKAGE = 3;

/**
 Packages one package uses, without the leading `package/`.
 */
type Uses = {
  /**
   Those it is built on, which whoever uses it needs too.
   */
  readonly packages: ReadonlySet<string>;
  /**
   Those only its own builds and tests need.
   */
  readonly forOwnChecks: ReadonlySet<string>;
};

/**
 Package a file lies in.

 @param path - repository-relative path

 @returns `<category>/<name>`
 */
function packageOf(path: string,): string {
  return path.split('/',).slice(
    1,
    FOLDERS_OF_A_PACKAGE,
  ).join('/',);
}

/**
 Quoted words of one list argument of a call, however its lines are broken.

 @param call - call's text from its name on

 @param argument - argument's name

 @returns words, none when the call has no such argument
 */
function wordsOf({
  call,
  argument,
}: {
  readonly call: string;
  readonly argument: string;
},): ReadonlySet<string> {
  /**
   Text after the list's opening bracket.
   */
  const list = call.split(`${argument}=[`,)[1]?.split(']',)[0] ?? '';
  return new Set(list.split('"',).filter(function isInsideQuotes(_, index,): boolean {
    return (index % 2) === 1;
  },),);
}

/**
 What a `BUILD` file says its package uses.

 @param text - file's text

 @returns packages it names, none when it has no `package_reads` line
 */
function namedIn(text: string,): Uses {
  /**
   Call's text, up to the line that closes it.
   */
  const call = text.split('\npackage_reads(',)[1]?.split(')\n',)[0] ?? '';
  return {
    packages: wordsOf({
      call,
      argument: 'packages',
    },),
    forOwnChecks: wordsOf({
      call,
      argument: 'for_own_checks',
    },),
  };
}

/**
 Folders a `Cargo.toml` names with `path = "…"` under its dependencies.

 @param text - file's text

 @returns each folder as written, and whether only tests need it
 */
function cratesIn(text: string,): readonly { readonly path: string; readonly own: boolean; }[] {
  return text.split('\n[',).flatMap(function ofOneTable(table,) {
    /**
     Table's name, without its brackets.
     */
    const name = table.split(']',)[0] ?? '';
    if (!name.includes('dependencies',)) return [];
    return table.split('path = "',).slice(1,).map(function toPath(rest,) {
      return {
        path: rest.split('"',)[0] ?? '',
        own: name.includes('dev-dependencies',),
      };
    },);
  },);
}

/**
 Files of the repository that Git tracks under `package/`.
 */
const files = (await listFilesWithGit({
  repositoryRoot: ROOT,
  filesAskedFor: 'tracked-and-new',
  pathspecs: [
    ':(glob)package/*/*/BUILD',
    ':(glob)package/*/*/package.json',
    ':(glob)package/*/*/**/Cargo.toml',
  ],
},)).toSorted();

/**
 One file with its text.

 @param path - repository-relative path

 @returns both, as a map takes them
 */
async function withText(path: string,): Promise<readonly [string, string,]> {
  /**
   File's place on this computer.
   */
  const place = join(
    ROOT,
    path,
  );
  return [
    path,
    await readFile(
      place,
      'utf8',
    ),
  ];
}

/**
 Every one of them with its text.
 */
const filesWithText = await Promise.all(files.map(withText,),);

/**
 Text of each file.
 */
const texts = new Map(filesWithText,);

/**
 Manifest's fields these cases read.
 */
type Manifest = {
  readonly name?: string;
  readonly dependencies?: Readonly<Record<string, string>>;
  readonly peerDependencies?: Readonly<Record<string, string>>;
  readonly optionalDependencies?: Readonly<Record<string, string>>;
  readonly devDependencies?: Readonly<Record<string, string>>;
};

/**
 Every package's manifest, by package.
 */
const manifests = new Map(files.filter(function isManifest(path,): boolean {
  return path.endsWith('/package.json',);
},).map(function parse(path,) {
  return [
    packageOf(path,),
    JSON.parse(texts.get(path,) ?? '{}',) as Manifest,
  ] as const;
},),);

/**
 Package of each published name.
 */
const packageByName = new Map([...manifests,].map(function byName([folder, manifest,],) {
  return [
    manifest.name ?? '',
    folder,
  ] as const;
},),);

/**
 Packages with a `BUILD` file, the only ones another `BUILD` file can name.
 */
const withBuildFile = new Set(files.filter(function isBuildFile(path,): boolean {
  return path.endsWith('/BUILD',);
},).map(packageOf,),);

/**
 What a package's own manifests say it uses.

 @param folder - package, `<category>/<name>`

 @returns packages of this repository
 */
function usedBy(folder: string,): Uses {
  /**
   Package's manifest.
   */
  const manifest = manifests.get(folder,) ?? {};
  /**
   Crates it takes by path, in its own `Cargo.toml` and in those of folders below, which only its own checks build.
   */
  const crates = files.filter(function isCrateOfIt(file,): boolean {
    return file.startsWith(`package/${folder}/`,) && file.endsWith('/Cargo.toml',);
  },).flatMap(function ofOneFile(file,) {
    return cratesIn(texts.get(file,) ?? '',).map(function toPackage({
      path,
      own,
    },) {
      /**
       Crate's folder from the repository's root on; `join` takes the `..` out.
       */
      const place = posix.join(
        dirname(file,),
        path,
      );
      return {
        own: own || (file !== `package/${folder}/Cargo.toml`),
        used: packageOf(place,),
      };
    },);
  },);
  /**
   Packages behind the names of one field.

   @param field - dependencies of one kind

   @returns packages of this repository among them
   */
  function packagesIn(field: Readonly<Record<string, string>>,): readonly string[] {
    return Object.entries(field,).flatMap(function toPackage([name, version,],) {
      return version.startsWith('workspace:',) ? [packageByName.get(name,) ?? '',] : [];
    },);
  }
  /**
   Leaves out the package itself and what has no `BUILD` file.

   @param used - packages found

   @returns those a `BUILD` file can name
   */
  function nameable(used: readonly string[],): ReadonlySet<string> {
    return new Set(used.filter(function canBeNamed(each,): boolean {
      return (each !== folder) && withBuildFile.has(each,);
    },),);
  }
  /**
   What whoever uses the package needs too.
   */
  const packages = nameable([
    ...packagesIn(manifest.dependencies ?? {},),
    ...packagesIn(manifest.peerDependencies ?? {},),
    ...packagesIn(manifest.optionalDependencies ?? {},),
    ...crates.filter(function isBuiltIn({ own, },): boolean {
      return !own;
    },).map(function toUsed({ used, },): string {
      return used;
    },),
  ],);
  return {
    packages,
    forOwnChecks: nameable([
      ...packagesIn(manifest.devDependencies ?? {},),
      ...crates.map(function toUsed({ used, },): string {
        return used;
      },),
    ],).difference(packages,),
  };
}

//endregion Reading what a package uses and what it names

/**
 Differences between two sets, in words that say what to write.

 @param folder - package

 @param argument - argument of `package_reads` they belong in

 @param used - what its manifests say

 @param named - what its `BUILD` file says

 @returns one line for each name that is missing or no longer used
 */
function differencesOf({
  folder,
  argument,
  used,
  named,
}: {
  readonly folder: string;
  readonly argument: string;
  readonly used: ReadonlySet<string>;
  readonly named: ReadonlySet<string>;
},): readonly string[] {
  return [
    ...[...used.difference(named,),].map(function missing(each,): string {
      return `package/${folder}/BUILD: add "${each}" to ${argument} of package_reads`;
    },),
    ...[...named.difference(used,),].map(function superfluous(each,): string {
      return `package/${folder}/BUILD: take "${each}" out of ${argument} of package_reads, no manifest names it`;
    },),
  ];
}

await describe({
  name: 'the package_reads line of a BUILD file',
  children: [
    it({
      name: 'names every package the manifests name, and no other',
      fn: async () => {
        expect([...withBuildFile,].flatMap(function check(folder,) {
          /**
           What the manifests say.
           */
          const used = usedBy(folder,);
          /**
           What the `BUILD` file says.
           */
          const named = namedIn(texts.get(`package/${folder}/BUILD`,) ?? '',);
          return [
            ...differencesOf({
              folder,
              argument: 'packages',
              used: used.packages,
              named: named.packages,
            },),
            ...differencesOf({
              folder,
              argument: 'for_own_checks',
              used: used.forOwnChecks,
              named: named.forOwnChecks,
            },),
          ];
        },),).toStrictEqual([],);
      },
    },),
    it({
      name: 'is read whether its lists stand on one line or on several',
      fn: async () => {
        expect(namedIn('\npackage_reads(packages=["a/b", "c/d"], for_own_checks=["e/f"])\n',),).toStrictEqual(namedIn(
          '\npackage_reads(\n    packages=[\n        "a/b",\n        "c/d",\n    ],\n    for_own_checks=["e/f"],\n)\n',
        ),);
      },
    },),
    it({
      name: 'is asked about a crate that only tests use as well',
      fn: async () => {
        expect(cratesIn('[package]\nname = "x"\n\n[dependencies]\na = { path = "../a" }\n\n[dev-dependencies]\nb = { path = "../b" }\n',),)
          .toStrictEqual([
            {
              path: '../a',
              own: false,
            },
            {
              path: '../b',
              own: true,
            },
          ],);
      },
    },),
  ],
},);
