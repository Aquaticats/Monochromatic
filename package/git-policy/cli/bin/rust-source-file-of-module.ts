/**
 The file that declares one Rust module of a crate, found by the module's own name in the module tree the crate's
 declarations build, never by a folder.

 What:
  Walk the module tree of every target `Cargo.toml` declares and answer the one file that holds a module of a given name,
  with the module path that names it.
 Why:
  A split moves a source folder and rewrites the `mod` lines behind it, so a test that names the folder a file stands in
  reads nothing on the moved tree: `package/git-policy/cli/src/testing/` lost forty-one files to
  `package/disposable-test-folders/core-rust/`, and the source split of this crate moves every folder into the tree the
  placement data names (`doc/planning/cli-git-source-layout-target-tree.md`).
  A name is the part of a module a move leaves alone, and a move that also renames one leaves a red naming the old name
  here, which is the sentence this reader answers rather than a silence.
  The scan is the shared one of `@monochromatic-dev/mutation-test-cli-cargo-mutants`
  (`scanTargetModules`), which reads `#[path = "..."]` attributes, `mod name;` inside an inline module, and both forms
  Rust looks a module up in, so a module whose file is not named after it is found as well.
  A name that two files declare, and a name no file declares, are both refused rather than guessed: the message names what
  was searched for, how many files were found and where each stands.
 @module
 */

import { readFile, } from 'node:fs/promises';
import {
  join,
  relative,
} from 'node:path';

import {
  type ModuleEntry,
  parseCargoTargets,
  scanTargetModules,
} from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';

/**
 One module a crate declares: the module path its declarations give it, and the file that holds it.
 */
export type DeclaredModule = {
  /**
   The module path from its target's root, which the crate's `mod` declarations build.
   */
  readonly path: readonly string[];
  /**
   Absolute path of the file that holds the module.
   */
  readonly file: string;
};

/**
 Thrown when the crate declares no file for the module named, or more than one file declares it.

 The message names the module searched for, how many files declare it, and where each stands, because the reader is what
 a failing test reports and a bare `undefined` names nothing.
 */
export class RustModuleFileError extends Error {
  /**
   Names the module, the count and the files, or just the module where there is no file to name.

   @param message - the module searched for, the count found and where each stands
   */
  public constructor(message: string,) {
    super(message,);
    this.name = 'RustModuleFileError';
  }
}

/**
 What the crate's module declarations answer: the roots the scan read and every module they declare.
 */
type CrateModules = {
  /**
   Absolute paths of the target roots the scan read, such as the library's `src/lib.rs`.
   */
  readonly roots: readonly string[];
  /**
   Every module the roots declare, one entry for each module path.
   */
  readonly modules: readonly DeclaredModule[];
};

/**
 The module tree of one crate folder, kept for the process because the tests of one crate ask for several modules and one
 scan of the library target reads every Rust file the library declares.
 */
const modulesByCrate = new Map<string, Promise<CrateModules>>();

/**
 Read the module tree of a crate.

 @param crateDirectory - absolute path of the crate's folder, which holds `Cargo.toml`

 @returns the roots read and every module they declare, the roots themselves excluded

 @throws Error when the manifest or a source file of the crate cannot be read
 */
async function crateModules({ crateDirectory, }: {
  readonly crateDirectory: string;
},): Promise<CrateModules> {
  /**
   The targets the manifest declares.
   */
  const targets = parseCargoTargets({
    manifest: await readFile(
      join(
        crateDirectory,
        'Cargo.toml',
      ),
      'utf8',
    ),
    directory: crateDirectory,
  },);
  /**
   The roots of the module trees a module of this crate can stand in: the library's and every declared test target's.
   */
  const roots = [
    targets.libraryRoot,
    ...targets.testTargets
      .map(function rootOf(target,): string {
        return target.root;
      },),
  ];
  /**
   Each root's modules, read in parallel.
   */
  const scanned = await Promise.all(roots.map(async function modulesOf(root,): Promise<readonly ModuleEntry[]> {
    return (await scanTargetModules({
      root,
      referenceRoots: new Set([
        'crate',
        'super',
      ],),
    },)).modules;
  },));
  return {
    roots,
    modules: scanned
      .flat()
      .filter(function isNoRoot(entry,): boolean {
        return entry.path
          .length
          > 0;
      },)
      .map(function declared(entry,): DeclaredModule {
        return {
          path: entry.path,
          file: entry.file,
        };
      },),
  };
}

/**
 The module tree of a crate folder, read once for the process.

 @param crateDirectory - absolute path of the crate's folder

 @returns the roots read and every module they declare

 @throws Error when the manifest or a source file of the crate cannot be read
 */
async function rememberedCrateModules({ crateDirectory, }: {
  readonly crateDirectory: string;
},): Promise<CrateModules> {
  /**
   The tree read for this folder already, or the one this call starts.
   */
  const remembered = modulesByCrate.get(crateDirectory,)
    ?? crateModules({ crateDirectory, },);
  modulesByCrate.set(
    crateDirectory,
    remembered,
  );
  return await remembered;
}

/**
 The sentence a failure reports: what was searched for, how many files declared it and where each stands.

 @param module - the module searched for

 @param crateDirectory - the crate's folder, which the files are named from

 @param found - the entries the search found, one for each module path that carries the name

 @param roots - the target roots the search read

 @returns one sentence naming the module, the count and the module path and file of each entry

 @example
 ```ts
 refusalSentence({
  module: 'a',
  crateDirectory: '/crate',
  found: [],
  roots: ['/crate/src/lib.rs'],
 });
 // 'no file the crate\'s declarations read declares a module named "a": searched the modules of src/lib.rs, found 0 declaring that name; ...'
 ```
 */
function refusalSentence({
  module,
  crateDirectory,
  found,
  roots,
}: {
  readonly module: string;
  readonly crateDirectory: string;
  readonly found: readonly DeclaredModule[];
  readonly roots: readonly string[];
},): string {
  /**
   The roots as paths from the crate's folder, so a failure names no worktree.
   */
  const searched = roots
    .map(function rootPath(root,): string {
      return relative(
        crateDirectory,
        root,
      );
    },)
    .join(', ',);
  if (found.length === 0)
    return `no file the crate's declarations read declares a module named "${module}": searched the modules of ${searched}, found 0 declaring that name; a module a move renamed or dropped leaves this reading with nothing to read`;
  /**
   One place per file, with the module path that names it, so two declarations in one file are one place.
   */
  const places = new Map<string, string>();
  for (const entry of found)
    places.set(
      entry.file,
      entry.path
        .join('::',),
    );
  /**
   Each place as a person reads it: the module path that names it, then the file it stands in.
   */
  const named: string[] = [];
  for (const [file, modulePath] of places)
    named.push(`${modulePath} (${relative(
      crateDirectory,
      file,
    )})`,);
  return `${String(places.size,)} files the crate's declarations read declare a module named "${module}", so this reading names no one of them: ${named.join(', ',)}; searched the modules of ${searched}`;
}

/**
 The file that declares one Rust module of a crate, found by the module's own name.

 @param crateDirectory - absolute path of the crate's folder, which holds `Cargo.toml`

 @param module - the module's own name, the last segment of its module path

 @returns the one file that declares a module of that name, and the module path that names it

 @throws RustModuleFileError when no file declares such a module, or more than one file does

 @example
 ```ts
 const { file, path } = await rustSourceFileOfModule({ crateDirectory: '/crate', module: 'repo_read_layout' });
 // file: /crate/src/a_folder/repo_read_layout.rs, path: ['a_folder', 'repo_read_layout']
 ```
 */
export async function rustSourceFileOfModule({
  crateDirectory,
  module,
}: {
  readonly crateDirectory: string;
  readonly module: string;
},): Promise<DeclaredModule> {
  /**
   The tree the module is looked for in.
   */
  const tree = await rememberedCrateModules({ crateDirectory, },);
  /**
   Every module of that tree whose own name is the one asked for.
   */
  const found = tree.modules
    .filter(function isNamed(entry,): boolean {
      return entry.path
        .at(-1,)
        === module;
    },);
  /**
   How many files declare a module of that name, which one entry of one file is the only answer this reader gives.
   */
  const files = new Set(found.map(function fileOf(entry,): string {
    return entry.file;
  },),);
  /**
   The first entry that holds the module, absent when no file declares one.
   */
  const [one] = found;
  if ((one === undefined) || (files.size !== 1))
    throw new RustModuleFileError(refusalSentence({
      module,
      crateDirectory,
      found,
      roots: tree.roots,
    },),);
  return one;
}
