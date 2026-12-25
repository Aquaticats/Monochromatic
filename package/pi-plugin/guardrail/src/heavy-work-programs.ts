/**
 Which programs are heavy, decided from the words of one parsed command.

 A word counts only as the program or as one of its arguments,
 so `echo cargo build` and a commit message that says it are not heavy.

 @module
 */

import { basename, } from 'node:path';

import {
  firstOperand,
  operands,
  optionValues,
} from './heavy-work-arguments.ts';
import { folderOfWord, } from './heavy-work-paths.ts';
import { pantsBuildsOrTests, } from './heavy-work-pants.ts';
import { searchesARoot, } from './heavy-work-searches.ts';
import type {
  HeavyWorkFiles,
  HeavyWorkKind,
} from './heavy-work-types.ts';

//region Constants

/**
 Sentinel for words that start no heavy work.
 */
const NOT_HEAVY: unique symbol = Symbol('these words start no heavy work',);

/**
 Options that only ask a program about itself.
 */
const ABOUT_ITSELF: ReadonlySet<string> = new Set([
  '--help', '--version', '-h', '-V', '-version',
]);

/**
 Cargo subcommands that compile or run a crate.
 */
const CARGO_HEAVY: ReadonlySet<string> = new Set([
  'b', 'bench', 'build', 'c', 'check', 'clippy', 'd', 'doc', 'fix', 'fuzz', 'install', 'llvm-cov',
  'miri', 'mutants', 'nextest', 'package', 'publish', 'r', 'run', 'rustc', 't', 'test',
]);

/**
 Cargo options standing before the subcommand whose value is the next word.
 */
const CARGO_OPTIONS_WITH_VALUE: ReadonlySet<string> = new Set([
  '--color', '--config', '-C', '-Z',
]);

/**
 `cargo-shadow` commands of its own that walk every lockfile of the repository.
 */
const CARGO_SHADOW_OWN_HEAVY: ReadonlySet<string> = new Set([
  'install', 'update',
]);

/**
 Go subcommands that compile.
 */
const GO_HEAVY: ReadonlySet<string> = new Set([
  'build', 'install', 'run', 'test', 'vet',
]);

/**
 Gradle words that build nothing.
 */
const GRADLE_LIGHT: ReadonlySet<string> = new Set([
  '--status', '--stop', 'help', 'tasks',
]);

/**
 Endings of files whose lint compiles nothing.
 */
const PROSE_FILE_ENDINGS: readonly string[] = [
  '.md', '.mdx',
];

/**
 `monochromatic-lint` options whose value is the next word.
 */
const LINT_OPTIONS_WITH_VALUE: ReadonlySet<string> = new Set([
  '--config', '--max-warnings', '--stdin-filename',
]);

/**
 Emulator options that only list or check.
 */
const EMULATOR_LIGHT: ReadonlySet<string> = new Set([
  '--help', '--version', '-accel-check', '-help', '-list-avds', '-version',
]);

/**
 `podman` and `docker` subcommands that run a load.
 */
const CONTAINER_HEAVY: ReadonlySet<string> = new Set([
  'build', 'run',
]);

/**
 `mvm` backends that run the guest on this computer.

 `local-beam-gcloud` is left out: it reads this computer's load itself and sends the work away.
 */
const MVM_LOCAL_BACKENDS: ReadonlySet<string> = new Set([
  'libvirt', 'podman',
]);

/**
 `mvm` subcommands that start a guest or work in one.
 */
const MVM_HEAVY: ReadonlySet<string> = new Set([
  'bake-dev-tools-image', 'bake-dev-tools-template', 'bake-stored-image', 'bake-windows-dev-tools', 'clone',
  'create', 'exec', 'run', 'run-commit', 'update',
]);

/**
 Programs that search file contents or names.
 */
const SEARCH_PROGRAMS: ReadonlySet<string> = new Set([
  'fd', 'find', 'grep', 'rg',
]);

/**
 Characters that make a `journalctl --unit` value a pattern.
 */
const PATTERN_CHARACTERS: readonly string[] = [
  '*', '?', '[',
];

//endregion Constants

//region Types

/**
 One program call to judge.
 */
type ProgramCall = {
  /**
   Program word followed by its arguments, wrappers already taken off.
   */
  readonly words: readonly string[];
  /**
   `NAME=VALUE` settings the call gives the program.
   */
  readonly assignments: readonly {
    readonly name: string;
    readonly value: string;
  }[];
  /**
   Folder the program starts in.
   */
  readonly cwd: string;
  /**
   Whether that folder can be told.
   */
  readonly folderKnown: boolean;
  /**
   Whether the program is handed its input: a pipe, a `<` or paths from `xargs`.
   */
  readonly inputIsGiven: boolean;
  /**
   File system questions.
   */
  readonly files: HeavyWorkFiles;
};

//endregion Types

//region Classification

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

/**
 Decides what kind of heavy work one program call starts.

 @param call - words, settings, folder and file system of the call

 @returns the kind, or {@link NOT_HEAVY}

 @example
 ```ts
 await heavyKindOf({ words: ['cargo', 'build'], assignments: [], cwd: '/repo', folderKnown: true, inputIsGiven: false, files });
 ```
 */
async function heavyKindOf({
  words,
  assignments,
  cwd,
  folderKnown,
  inputIsGiven,
  files,
}: ProgramCall,): Promise<HeavyWorkKind | typeof NOT_HEAVY> {
  /**
   Program named by the first word, without its folder.
   */
  const program = basename(words[0] ?? '',);
  /**
   Words after the program.
   */
  const args = words.slice(1,);

  if (SEARCH_PROGRAMS.has(program,)) {
    return (await searchesARoot({
      program,
      args,
      cwd,
      folderKnown,
      inputIsGiven,
      files,
    },))
      ? 'repository-root-search'
      : NOT_HEAVY;
  }
  if (program === 'journalctl') {
    return optionValues({
      args,
      names: ['--unit', '--user-unit',],
      letter: 'u',
    },)
      .some(function isPattern(value,) {
        return PATTERN_CHARACTERS.some(function within(character,) {
          return value.includes(character,);
        },);
      },)
      ? 'journal-pattern'
      : NOT_HEAVY;
  }
  if ((program === 'emulator') || program.startsWith('qemu-system-',)) {
    return hasAny({
      args,
      words: EMULATOR_LIGHT,
    },)
      ? NOT_HEAVY
      : 'emulator';
  }
  if (hasAny({
    args,
    words: ABOUT_ITSELF,
  },))
    return NOT_HEAVY;
  if (isBuildOrTest({
    program,
    args,
  },))
    return 'build-or-test';
  if (program === 'pants') {
    return (await pantsBuildsOrTests({
      args,
      cwd,
      files,
    },))
      ? 'build-or-test'
      : NOT_HEAVY;
  }
  if ((program === 'podman') || (program === 'docker')) {
    /**
     Subcommand.
     */
    const first = firstOperand({
      args,
      optionsWithValue: new Set(['--root', '--runroot', '--url', '-c',],),
    },);
    /**
     The word that names the work: the one after `image` or `container`.
     */
    const verb = ((first.word === 'image') || (first.word === 'container'))
      ? args[first.at + 1] ?? ''
      : first.word;
    return CONTAINER_HEAVY.has(verb,) ? 'container' : NOT_HEAVY;
  }
  if (program === 'mvm') {
    /**
     Backend the call names: the option, else the variable set on this command line.
     */
    const backend = optionValues({
      args,
      names: ['--backend',],
      letter: '',
    },)[0]
      ?? assignments.find(function namesBackend(assignment,) {
        return assignment.name === 'MVM_BACKEND';
      },)?.value
      ?? '';
    return (MVM_LOCAL_BACKENDS.has(backend,)
      && MVM_HEAVY.has(firstOperand({
        args,
        optionsWithValue: new Set(['--backend',],),
      },)
        .word,))
      ? 'local-virtual-machine'
      : NOT_HEAVY;
  }
  if (program === 'git') {
    /**
     Subcommand after Git's own options.
     */
    const { at, word, } = firstOperand({
      args,
      optionsWithValue: new Set(['--git-dir', '--work-tree', '-C', '-c',],),
    },);
    if ((word === 'worktree') && (args[at + 1] === 'add'))
      return 'worktree-add';
    if (word !== 'grep')
      return NOT_HEAVY;
    /**
     Folder `git -C` moves to before it searches.
     */
    const folder = args.slice(
      0,
      at,
    )
      .reduce(
        function moved(
          from,
          option,
          index,
        ): string {
          return (option === '-C')
            ? folderOfWord({
              word: args[index + 1] ?? '.',
              cwd: from,
              home: files.home,
            },)
            : from;
        },
        cwd,
      );
    return (await searchesARoot({
      program: 'git grep',
      args: args.slice(at + 1,),
      cwd: folder,
      folderKnown,
      inputIsGiven,
      files,
    },))
      ? 'repository-root-search'
      : NOT_HEAVY;
  }
  return NOT_HEAVY;
}

//endregion Classification

export {
  heavyKindOf,
  NOT_HEAVY,
};
export type { ProgramCall, };
