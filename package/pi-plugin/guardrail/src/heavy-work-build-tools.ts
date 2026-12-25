/**
 Tells whether a compiler or a build tool call compiles or tests.

 @module
 */

import {
  firstOperand,
  operands,
  optionValues,
} from './heavy-work-arguments.ts';
import {
  folderOfWord,
  NO_ROOT,
  rootHolding,
} from './heavy-work-paths.ts';
import type { HeavyWorkFiles, } from './heavy-work-types.ts';

//region Constants

/**
 Cargo subcommands that compile or run a crate.
 */
const CARGO_HEAVY: ReadonlySet<string> = new Set([
  'b',
  'bench',
  'build',
  'c',
  'check',
  'clippy',
  'd',
  'doc',
  'fix',
  'fuzz',
  'install',
  'llvm-cov',
  'miri',
  'mutants',
  'nextest',
  'package',
  'publish',
  'r',
  'run',
  'rustc',
  't',
  'test',
]);

/**
 Cargo options standing before the subcommand whose value is the next word.
 */
const CARGO_OPTIONS_WITH_VALUE: ReadonlySet<string> = new Set([
  '--color',
  '--config',
  '-C',
  '-Z',
]);

/**
 `cargo-shadow` commands of its own that walk every lockfile of the repository.
 */
const CARGO_SHADOW_OWN_HEAVY: ReadonlySet<string> = new Set([
  'install',
  'update',
]);

/**
 Go subcommands that compile.
 */
const GO_HEAVY: ReadonlySet<string> = new Set([
  'build',
  'install',
  'run',
  'test',
  'vet',
]);

/**
 Gradle words that build nothing.
 */
const GRADLE_LIGHT: ReadonlySet<string> = new Set([
  '--status',
  '--stop',
  'help',
  'tasks',
]);

/**
 Endings of files whose lint compiles nothing.
 */
const LIGHT_FILE_ENDINGS: readonly string[] = [
  '.cjs',
  '.css',
  '.js',
  '.jsx',
  '.json',
  '.md',
  '.mdx',
  '.mjs',
  '.mts',
  '.cts',
  '.ts',
  '.tsx',
];

/**
 `monochromatic-lint` options whose value is the next word.
 */
const LINT_OPTIONS_WITH_VALUE: ReadonlySet<string> = new Set([
  '--config',
  '--max-warnings',
  '--stdin-filename',
]);

//endregion Constants

//region Judging

/**
 Tells whether any argument is one of a set of words.

 @param args - words after the program

 @param words - words looked for

 @returns whether one is there

 @example
 ```ts
 hasAny({ args: ['--help'], words: new Set(['--help']) }); // true
 ```
 */
function hasAny({
  args,
  words,
}: {
  readonly args: readonly string[];
  readonly words: ReadonlySet<string>;
},): boolean {
  return args.some(function isOne(word,) {
    return words.has(word,);
  },);
}

/**
 Tells whether one path given to `monochromatic-lint` holds Rust sources.

 @param path - path as the command spells it

 @param cwd - folder the command starts in

 @param files - file system questions

 @returns whether the path is a Rust source or stands in a crate

 @example
 ```ts
 await lintPathCompiles({ path: 'src/a.rs', cwd: '/repo', files }); // true
 ```
 */
async function lintPathCompiles({
  path,
  cwd,
  files,
}: {
  readonly path: string;
  readonly cwd: string;
  readonly files: HeavyWorkFiles;
},): Promise<boolean> {
  if (path.endsWith('.rs',))
    return true;
  if (LIGHT_FILE_ENDINGS.some(function ends(ending,) {
    return path.endsWith(ending,);
  },))
    return false;
  /**
   Folder the path names or lies in.
   */
  const folder = folderOfWord({
    word: path,
    cwd,
    home: files.home,
  },);
  if ((await rootHolding({
    folder,
    marker: 'Cargo.toml',
    files,
  },)) !== NO_ROOT)
    return true;
  /**
   Repository folder the path stands in, when any.
   */
  const repo = await rootHolding({
    folder,
    marker: 'pants.toml',
    files,
  },);
  return (repo !== NO_ROOT) && (repo === folder);
}

/**
 Judges a compiler or a build tool.

 @param program - program name without its folder

 @param args - words after it

 @param cwd - folder the command starts in

 @param files - file system questions

 @returns whether the call compiles or tests

 @example
 ```ts
 await isBuildOrTest({ program: 'cargo', args: ['test'], cwd: '/repo', files }); // true
 ```
 */
async function isBuildOrTest({
  program,
  args,
  cwd,
  files,
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly files: HeavyWorkFiles;
},): Promise<boolean> {
  if ((program === 'cargo') || (program === 'cargo-shadow')) {
    /**
     Subcommand.
     */
    const { word, } = firstOperand({
      args,
      optionsWithValue: CARGO_OPTIONS_WITH_VALUE,
    },);
    return CARGO_HEAVY.has(word,) || ((program === 'cargo-shadow') && CARGO_SHADOW_OWN_HEAVY.has(word,));
  }
  if (program === 'go') {
    return GO_HEAVY.has(firstOperand({
      args,
      optionsWithValue: new Set(['-C',],),
    },)
      .word,);
  }
  if ((program === 'gradle') || (program === 'gradlew')) {
    return !hasAny({
      args,
      words: GRADLE_LIGHT,
    },);
  }
  if (program === 'monochromatic-lint') {
    /**
     Files the call names, the one a piped source stands for included.
     */
    const linted = [
      ...operands({
        args,
        optionsWithValue: LINT_OPTIONS_WITH_VALUE,
      },),
      ...optionValues({
        args,
        names: ['--stdin-filename',],
        letter: '',
      },),
    ];
    if (linted.length === 0)
      return true;
    return linted.some(function compiles(path,) {
      return (!path.endsWith('.md',)) && (!path.endsWith('.mdx',));
    },);
    /**
     Whether each linted path holds Rust sources.
     */
    const compiles = await Promise.all(linted.map(async function compiles(path,) {
      return await lintPathCompiles({
        path,
        cwd,
        files,
      },);
    },),);
    return compiles.includes(true,);
  }
  return false;
}

//endregion Judging

export {
  hasAny,
  isBuildOrTest,
};
