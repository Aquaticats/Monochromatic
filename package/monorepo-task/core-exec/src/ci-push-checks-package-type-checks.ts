/**
 How one package's TypeScript is type checked, read from what the package declares: which of its Pants targets runs the
 compiler, and which other packages its `tsconfig.json` makes that compiler read.

 A package is found by what its targets run, so a package added later is type checked without anyone naming it. A target
 that also runs `cargo` checks Rust, which is another check's; such a package keeps its TypeScript part in a target of
 its own, and that one is run.

 This module runs inside the push-checks quick job, so it imports `node:` builtins and sibling modules only.

 @module
 */

import { posix, } from 'node:path';

import {
  addressOf,
  type BuildTarget,
} from './ci-push-checks-build-targets.ts';
import { isPackageFolder, } from './ci-push-checks-per-package-record-state.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region Constants

/**
 The target that type checks a package.
 */
const TYPE_CHECK_TARGET = 'lint.types';

/**
 The target that type checks the TypeScript of a package whose `lint.types` also compiles Rust.
 */
const TYPESCRIPT_PART_TARGET = 'lint.types.tooling';

/**
 The runnable of a target that runs cargo.
 */
const CARGO_RUNNABLE = '//:cargo';

/**
 The runnable of a target that is the TypeScript compiler itself, with no wrapper.
 */
const COMPILER_RUNNABLE = '//:tsrs';

/**
 The end of the word that names the compiler's wrapper by its file, as a target does that checks single files without the
 shared compiler options. Such a run writes no file, so it prints no line about one.
 */
const COMPILER_WRAPPER_FILE = '/tsrs-filter.ts';

/**
 The file that says which files the compiler reads for one package.
 */
export const PACKAGE_TSCONFIG_NAME = 'tsconfig.json';

/**
 How many leading parts of a path name a package folder: `package`, a category and a name.
 */
const PACKAGE_FOLDER_PARTS = 3;

//endregion Constants

//region Which target type checks a package

/**
 What one target runs, itself or through what it runs after in its own package.
 */
type Compilers = {
  /**
   Whether the TypeScript compiler runs.
   */
  readonly typescript: boolean;
  /**
   Whether it runs through the wrapper, which prints a line for what the compiler wrote.
   */
  readonly wrapper: boolean;
  /**
   Whether cargo runs.
   */
  readonly cargo: boolean;
};

/**
 Which compilers one target of a package reaches. A target of another package that it runs after is left alone, because
 it prepares what the compiler reads and checks nothing of this package.

 @param folder - the package

 @param name - the target to start from

 @param targets - the targets of the package's `BUILD` file

 @returns which compilers run

 @example
 ```ts
 compilersReachedBy({ folder: 'package/a/core', name: 'lint.types', targets });
 ```
 */
function compilersReachedBy({
  folder,
  name,
  targets,
}: {
  readonly folder: string;
  readonly name: string;
  readonly targets: ReadonlyMap<string, BuildTarget>;
},): Compilers {
  /**
   The names followed so far.
   */
  const followed = new Set<string>();
  /**
   The names still to follow.
   */
  const pending: string[] = [name,];
  /**
   The targets reached so far.
   */
  const reached: BuildTarget[] = [];
  while (pending.length > 0) {
    /**
     The next target's name.
     */
    const next = pending.pop() ?? '';
    if (followed.has(next,)) continue;
    followed.add(next,);
    /**
     The target of that name.
     */
    const target = targets.get(next,);
    if (target === undefined) continue;
    reached.push(target,);
    for (const address of [
      ...target.dependencies,
      ...target.invokes,
    ]) {
      /**
       Where the address points.
       */
      const pointed = addressOf({
        from: folder,
        address,
      },);
      if (pointed.folder === folder) pending.push(pointed.name,);
    }
  }
  /**
   Whether any target reached runs the wrapper.
   */
  const wrapper = reached.some(function wraps(target: BuildTarget,): boolean {
    return target.runsCompilerWrapper;
  },);
  return {
    typescript: wrapper || reached.some(function compiles({
      args,
      runnable,
    }: BuildTarget,): boolean {
      return (runnable === COMPILER_RUNNABLE) || args.some(function namesTheWrapper(word: string,): boolean {
        return word.endsWith(COMPILER_WRAPPER_FILE,);
      },);
    },),
    wrapper,
    cargo: reached.some(function runsCargo(target: BuildTarget,): boolean {
      return target.runnable === CARGO_RUNNABLE;
    },),
  };
}

/**
 The target that type checks one package.
 */
export type TypeCheckTarget = {
  /**
   The target's name.
   */
  readonly name: string;
  /**
   Whether a passing run of it prints a line of the compiler. The compiler run by itself prints nothing when it finds
   nothing to say, and then its exit status alone is its answer.
   */
  readonly printsWhatItWrote: boolean;
};

/**
 The target that type checks one package's TypeScript and compiles no Rust, or nothing when it declares none.

 @param folder - the package

 @param targets - the targets of the package's `BUILD` file

 @returns the target, or nothing

 @example
 ```ts
 typeCheckTargetOf({ folder: 'package/a/core', targets: targetsIn(buildText) });
 ```
 */
export function typeCheckTargetOf({
  folder,
  targets,
}: {
  readonly folder: string;
  readonly targets: ReadonlyMap<string, BuildTarget>;
},): Absence<TypeCheckTarget> {
  for (const name of [
    TYPESCRIPT_PART_TARGET,
    TYPE_CHECK_TARGET,
  ]) {
    /**
     What this target runs.
     */
    const reached = compilersReachedBy({
      folder,
      name,
      targets,
    },);
    if (reached.typescript && (!reached.cargo)) return present({
      name,
      printsWhatItWrote: reached.wrapper,
    },);
  }
  return NOTHING_FOUND;
}

//endregion Which target type checks a package

//region Which other packages a tsconfig makes the compiler read

/**
 The text between each pair of double quotes of one line, so a comment with one quote of its own shifts no other line.

 @param line - one line

 @returns the quoted texts, in order

 @example
 ```ts
 quotedPartsOf('"a", "b"'); // ['a', 'b']
 ```
 */
function quotedPartsOf(line: string,): readonly string[] {
  return line.split('"',)
    .filter(function isQuoted(
      _part: string,
      at: number,
    ): boolean {
      return (at % 2) === 1;
    },);
}

/**
 The package folders one `tsconfig.json` names by a path that leaves its own package, as an `include` or `files` entry
 does. The compiler refuses a file of another package reached by a relative import unless an entry names it, so these are
 every package a type check reads without the manifest saying so.

 @param folder - the package whose `tsconfig.json` it is

 @param text - the file's text

 @returns each other package folder, once

 @example
 ```ts
 tsconfigReadsOf({ folder: 'package/ide/app', text: '{"include":["../../caught-value/core/src/index.ts"]}' });
 // ['package/caught-value/core']
 ```
 */
export function tsconfigReadsOf({
  folder,
  text,
}: {
  readonly folder: string;
  readonly text: string;
},): readonly string[] {
  /**
   The folders found so far.
   */
  const read = new Set<string>();
  for (const line of text.split('\n',)) {
    for (const entry of quotedPartsOf(line,)) {
      if (!entry.startsWith('../',)) continue;
      /**
       The package folder the entry reaches.
       */
      const reached = posix.join(
        folder,
        entry,
      )
        .split('/',)
        .slice(
        0,
        PACKAGE_FOLDER_PARTS,
        )
        .join('/',);
      if ((reached !== folder) && isPackageFolder(reached,)) read.add(reached,);
    }
  }
  return [...read,];
}

//endregion Which other packages a tsconfig makes the compiler read
