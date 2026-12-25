/**
 Which programs are heavy, decided from the words of one parsed command.

 A word counts only as the program or as one of its arguments,
 so `echo cargo build` and a commit message that says it are not heavy.

 @module
 */

import { basename, } from 'node:path';

import {
  firstOperand,
  optionValues,
} from './heavy-work-arguments.ts';
import {
  hasAny,
  isBuildOrTest,
} from './heavy-work-build-tools.ts';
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
  '--help',
  '--version',
  '-h',
  '-V',
  '-version',
]);

/**
 Emulator options that only list or check.
 */
const EMULATOR_LIGHT: ReadonlySet<string> = new Set([
  '--help',
  '--version',
  '-accel-check',
  '-help',
  '-list-avds',
  '-version',
]);

/**
 `podman` and `docker` subcommands that run a load.
 */
const CONTAINER_HEAVY: ReadonlySet<string> = new Set([
  'build',
  'run',
]);

/**
 `podman` and `docker` options before the subcommand whose value is the next word.
 */
const CONTAINER_OPTIONS_WITH_VALUE: ReadonlySet<string> = new Set([
  '--root',
  '--runroot',
  '--url',
  '-c',
]);

/**
 Git options before the subcommand whose value is the next word.
 */
const GIT_OPTIONS_WITH_VALUE: ReadonlySet<string> = new Set([
  '--git-dir',
  '--work-tree',
  '-C',
  '-c',
]);

/**
 Name of the combined backend that tries this computer, Beam and Google Cloud itself,
 left out of the local backends because it reads this computer's load and sends the work away.
 */
export const COMBINED_MVM_BACKEND = 'local-beam-gcloud';

/**
 `mvm` backends that run the guest on this computer.
 */
const MVM_LOCAL_BACKENDS: ReadonlySet<string> = new Set([
  'libvirt',
  'podman',
]);

/**
 `mvm` subcommands that start a guest or work in one.
 */
const MVM_HEAVY: ReadonlySet<string> = new Set([
  'bake-dev-tools-image',
  'bake-dev-tools-template',
  'bake-stored-image',
  'bake-windows-dev-tools',
  'clone',
  'create',
  'exec',
  'run',
  'run-commit',
  'update',
]);

/**
 Programs that search file contents or names.
 */
const SEARCH_PROGRAMS: ReadonlySet<string> = new Set([
  'fd',
  'find',
  'grep',
  'rg',
]);

/**
 Characters that make a `journalctl --unit` value a pattern.
 */
const PATTERN_CHARACTERS: readonly string[] = [
  '*',
  '?',
  '[',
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
 Folder `git -C` moves to before the subcommand runs.

 @param options - Git's own words before the subcommand

 @param cwd - folder Git starts in

 @param home - folder a leading `~` names

 @returns the folder after every `-C`

 @example
 ```ts
 folderGitMovesTo({ options: ['-C', 'x'], cwd: '/repo', home: '/home/me' }); // '/repo/x'
 ```
 */
function folderGitMovesTo({
  options,
  cwd,
  home,
}: {
  readonly options: readonly string[];
  readonly cwd: string;
  readonly home: string;
},): string {
  return options.reduce(
    function moved(
      from,
      option,
      index,
    ): string {
      if (option !== '-C')
        return from;
      return folderOfWord({
        word: options[index + 1] ?? '.',
        cwd: from,
        home,
      },);
    },
    cwd,
  );
}

/**
 Decides what kind of heavy work one program call starts.

 @param words - program word followed by its arguments, wrappers already taken off

 @param assignments - settings the call gives the program

 @param cwd - folder the program starts in

 @param folderKnown - whether that folder can be told

 @param inputIsGiven - whether the program is handed its input

 @param files - file system questions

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
      names: [
        '--unit',
        '--user-unit',
      ],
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
  if (await isBuildOrTest({
    program,
    args,
    cwd,
    files,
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
      optionsWithValue: CONTAINER_OPTIONS_WITH_VALUE,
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
     Backend the option names.
     */
    const [option,] = optionValues({
      args,
      names: ['--backend',],
      letter: '',
    },);
    /**
     Setting of the variable on this command line.
     */
    const setting = assignments.find(function namesBackend(assignment,) {
      return assignment.name === 'MVM_BACKEND';
    },);
    /**
     Backend the call runs on.
     */
    const backend = option
      ?? setting?.value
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
    const {
      at,
      word,
    } = firstOperand({
      args,
      optionsWithValue: GIT_OPTIONS_WITH_VALUE,
    },);
    if ((word === 'worktree') && (args[at + 1] === 'add'))
      return 'worktree-add';
    if (word !== 'grep')
      return NOT_HEAVY;
    /**
     Folder Git searches in.
     */
    const folder = folderGitMovesTo({
      options: args.slice(
        0,
        at,
      ),
      cwd,
      home: files.home,
    },);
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
