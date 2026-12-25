/**
 Tells whether a compiler or a build tool call compiles or tests.

 @module
 */

import {
  firstOperand,
  operands,
  optionValues,
} from './heavy-work-arguments.ts';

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
const PROSE_FILE_ENDINGS: readonly string[] = [
  '.md',
  '.mdx',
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
 Judges a compiler or a build tool.

 @param program - program name without its folder

 @param args - words after it

 @returns whether the call compiles or tests

 @example
 ```ts
 isBuildOrTest({ program: 'cargo', args: ['test'] }); // true
 ```
 */
function isBuildOrTest({
  program,
  args,
}: {
  readonly program: string;
  readonly args: readonly string[];
},): boolean {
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
    // With no file named it lints the folder it starts in, Rust crates included.
    return (linted.length === 0) || linted.some(function compiles(path,) {
      return !PROSE_FILE_ENDINGS.some(function ends(ending,) {
        return path.endsWith(ending,);
      },);
    },);
  }
  return false;
}

//endregion Judging

export {
  hasAny,
  isBuildOrTest,
};
