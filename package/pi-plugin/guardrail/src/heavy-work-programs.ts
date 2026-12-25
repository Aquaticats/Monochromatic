/**
 Which programs are heavy, decided from the words of one parsed command.

 A word counts only as the program or as one of its arguments,
 so `echo cargo build` and a commit message that says it are not heavy.

 @module
 */

import {
  basename,
  join,
} from 'node:path';

import {
  folderOfWord,
  NO_ROOT,
  rootHolding,
} from './heavy-work-paths.ts';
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
  'install',
  'update',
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
 Pants goals that build or test.
 */
const PANTS_HEAVY_GOALS: ReadonlySet<string> = new Set([
  'check', 'package', 'test',
]);

/**
 Pants goals whose operand is a target that runs as a task.
 */
const PANTS_TASK_GOALS: ReadonlySet<string> = new Set([
  'export-codegen',
  'run',
]);

/**
 Parts of a task name that say the task builds or tests.
 */
const PANTS_HEAVY_NAME_PARTS: readonly string[] = [
  'bench',
  'build',
  'test',
  'verify',
];

/**
 Lint tasks that compile nothing even in a Rust package.
 */
const PANTS_LIGHT_LINT_PARTS: readonly string[] = [
  'oxlint',
  'rustfmt',
  'types',
];

/**
 Emulator options that only list or check.
 */
const EMULATOR_LIGHT: ReadonlySet<string> = new Set([
  '-accel-check', '-help', '-list-avds', '-version', '--help', '--version',
]);

/**
 `podman` and `docker` subcommands that run a load.
 */
const CONTAINER_HEAVY: ReadonlySet<string> = new Set([
  'build',
  'run',
]);

/**
 `mvm` backends that run the guest on this computer.

 `local-beam-gcloud` is left out: it reads this computer's load itself and sends the work away.
 */
const MVM_LOCAL_BACKENDS: ReadonlySet<string> = new Set([
  'libvirt',
  'podman',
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
 Search options whose value is the next word, so that word is no path.
 */
const SEARCH_OPTIONS_WITH_VALUE: ReadonlySet<string> = new Set([
  '--glob', '--iglob', '--max-depth', '--type', '--type-not', '-A', '-B', '-C', '-d', '-E', '-g', '-m', '-t', '-T',
]);

/**
 Search options that take the pattern as their value, so no positional word is the pattern.
 */
const SEARCH_PATTERN_OPTIONS: ReadonlySet<string> = new Set([
  '--files', '--regexp', '-e', '-f',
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

//region Helpers

/**
 Reads the first word that is no option, stepping over options that take the next word.

 @param args - words after the program

 @param optionsWithValue - options whose value is the next word

 @returns that word and its position, or an empty word past the end

 @example
 ```ts
 firstOperand({ args: ['-C', 'x', 'build'], optionsWithValue: new Set(['-C']) }); // { word: 'build', at: 2 }
 ```
 */
function firstOperand({
  args,
  optionsWithValue,
}: {
  readonly args: readonly string[];
  readonly optionsWithValue: ReadonlySet<string>;
},): {
  readonly word: string;
  readonly at: number;
} {
  for (let at = 0; at < args.length; at += 1) {
    /**
     Word read.
     */
    const word = args[at] ?? '';
    if (optionsWithValue.has(word,)) {
      at += 1;
      continue;
    }
    // `+nightly` picks a toolchain and names no subcommand.
    if (word.startsWith('-',) || word.startsWith('+',))
      continue;
    return {
      word,
      at,
    };
  }
  return {
    word: '',
    at: args.length,
  };
}

/**
 Reads the value an option carries, spelled `--name value` or `--name=value`.

 @param args - words after the program

 @param names - spellings of the option

 @returns every value given

 @example
 ```ts
 optionValues({ args: ['--unit=a*'], names: ['--unit', '-u'] }); // ['a*']
 ```
 */
function optionValues({
  args,
  names,
}: {
  readonly args: readonly string[];
  readonly names: readonly string[];
},): readonly string[] {
  return args.flatMap(function valueAt(
    word,
    at,
  ): readonly string[] {
    for (const name of names) {
      if (word === name)
        return [args[at + 1] ?? '',];
      if (word.startsWith(`${name}=`,))
        return [word.slice(name.length + 1,),];
    }
    return [];
  },);
}

/**
 Tells whether one Pants task builds or tests.

 A lint task compiles only in a package that is a Rust crate.

 @param target - target address, such as `//package/x:test.unit`

 @param cwd - folder Pants starts in

 @param files - file system questions

 @returns whether running it compiles or tests

 @example
 ```ts
 await pantsTaskIsHeavy({ target: '//package/x:test.unit', cwd: '/repo', files }); // true
 ```
 */
async function pantsTaskIsHeavy({
  target,
  cwd,
  files,
}: {
  readonly target: string;
  readonly cwd: string;
  readonly files: HeavyWorkFiles;
},): Promise<boolean> {
  /**
   Position of the colon between the folder and the task name.
   */
  const colon = target.lastIndexOf(':',);
  if (colon === (-1))
    return false;
  /**
   Task name, where `a:b` is written `a.b`.
   */
  const parts = target.slice(colon + 1,)
    .split('.',);
  if (parts.some(function saysBuildOrTest(part,) {
    return PANTS_HEAVY_NAME_PARTS.some(function within(name,) {
      return part.includes(name,);
    },);
  },))
    return true;
  if ((parts[0] !== 'lint') || parts.some(function isLight(part,) {
    return PANTS_LIGHT_LINT_PARTS.includes(part,);
  },))
    return false;
  if (parts.includes('clippy',))
    return true;
  /**
   Repository the address is relative to.
   */
  const root = await rootHolding({
    folder: cwd,
    marker: 'pants.toml',
    files,
  },);
  if (root === NO_ROOT)
    return false;
  /**
   Package folder the address names; `//package/x` starts at the root.
   */
  const folder = target.slice(0, colon,);
  return await files.exists(join(
    folder.startsWith('//',) ? join(root, folder.slice('//'.length,),) : folderOfWord({ word: folder, cwd, home: files.home, },),
    'Cargo.toml',
  ),);
}

/**
 Tells whether a search walks a whole repository.

 @param program - search program

 @param args - words after it

 @param cwd - folder it starts in

 @param piped - whether the command line holds a pipe, where a search without a path reads the pipe

 @param files - file system questions

 @returns whether a path it searches is the root of a checkout

 @example
 ```ts
 await searchesARoot({ program: 'rg', args: ['x', '.'], cwd: '/repo', piped: false, files });
 ```
 */
async function searchesARoot({
  program,
  args,
  cwd,
  piped,
  files,
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly piped: boolean;
  readonly files: HeavyWorkFiles;
},): Promise<boolean> {
  if ((program === 'grep') && (!args.some(function isRecursive(word,) {
    return (word === '--recursive')
      || (word.startsWith('-',) && (!word.startsWith('--',)) && (word.includes('r',) || word.includes('R',)));
  },)))
    return false;
  /**
   Positional words, which hold the pattern (except for `find`) and the paths.
   */
  const positional: string[] = [];
  for (let at = 0; at < args.length; at += 1) {
    /**
     Word read.
     */
    const word = args[at] ?? '';
    // Everything from the first expression word of `find` on is no path.
    if ((program === 'find') && (word.startsWith('-',) || (word === '(') || (word === '!')))
      break;
    if (SEARCH_OPTIONS_WITH_VALUE.has(word,) || SEARCH_PATTERN_OPTIONS.has(word,)) {
      if (word !== '--files')
        at += 1;
      continue;
    }
    if (!word.startsWith('-',))
      positional.push(word,);
  }
  /**
   Whether an option already gave the pattern, or the program has none.
   */
  const patternElsewhere = (program === 'find') || args.some(function givesPattern(word,) {
    return SEARCH_PATTERN_OPTIONS.has(word,);
  },);
  /**
   Words naming what is searched.
   */
  const paths = patternElsewhere ? positional : positional.slice(1,);
  // `find` and `fd` walk the folder they start in when no path is named; `rg` does unless it reads a pipe.
  const searched = (paths.length > 0) ? paths : (piped ? [] : ['.',]);
  for (const path of searched) {
    if (await files.exists(join(
      folderOfWord({
        word: path,
        cwd,
        home: files.home,
      },),
      '.git',
    ),))
      return true;
  }
  return false;
}

//endregion Helpers

//region Classification

/**
 Decides what kind of heavy work one program call starts.

 @param words - program word followed by its arguments, wrappers already taken off

 @param assignments - `NAME=VALUE` settings the call gives the program

 @param cwd - folder the program starts in

 @param piped - whether the command line holds a pipe

 @param files - file system questions

 @returns the kind, or {@link NOT_HEAVY}

 @example
 ```ts
 await heavyKindOf({ words: ['cargo', 'build'], assignments: [], cwd: '/repo', piped: false, files }); // 'build-or-test'
 ```
 */
async function heavyKindOf({
  words,
  assignments,
  cwd,
  piped,
  files,
}: {
  readonly words: readonly string[];
  readonly assignments: readonly {
    readonly name: string;
    readonly value: string;
  }[];
  readonly cwd: string;
  readonly piped: boolean;
  readonly files: HeavyWorkFiles;
},): Promise<HeavyWorkKind | typeof NOT_HEAVY> {
  /**
   Program named by the first word, without its folder.
   */
  const program = basename(words[0] ?? '',);
  /**
   Words after the program.
   */
  const args = words.slice(1,);

  if (SEARCH_PROGRAMS.has(program,)) {
    return (await searchesARoot({ program, args, cwd, piped, files, },))
      ? 'repository-root-search'
      : NOT_HEAVY;
  }
  if (program === 'journalctl') {
    return optionValues({ args, names: ['--unit', '--user-unit', '-u',], },)
      .some(function isPattern(value,) {
        return PATTERN_CHARACTERS.some(function within(character,) {
          return value.includes(character,);
        },);
      },)
      ? 'journal-pattern'
      : NOT_HEAVY;
  }
  if ((program === 'emulator') || program.startsWith('qemu-system-',)) {
    return args.some(function onlyAsks(word,) {
      return EMULATOR_LIGHT.has(word,);
    },)
      ? NOT_HEAVY
      : 'emulator';
  }
  if (args.some(function onlyAsks(word,) {
    return ABOUT_ITSELF.has(word,);
  },))
    return NOT_HEAVY;

  if ((program === 'cargo') || (program === 'cargo-shadow')) {
    /**
     Subcommand.
     */
    const { word, } = firstOperand({ args, optionsWithValue: CARGO_OPTIONS_WITH_VALUE, },);
    return (CARGO_HEAVY.has(word,) || ((program === 'cargo-shadow') && CARGO_SHADOW_OWN_HEAVY.has(word,)))
      ? 'build-or-test'
      : NOT_HEAVY;
  }
  if (program === 'go') {
    return GO_HEAVY.has(firstOperand({ args, optionsWithValue: new Set(['-C',]), },).word,)
      ? 'build-or-test'
      : NOT_HEAVY;
  }
  if ((program === 'gradle') || (program === 'gradlew')) {
    return args.some(function buildsNothing(word,) {
      return GRADLE_LIGHT.has(word,);
    },)
      ? NOT_HEAVY
      : 'build-or-test';
  }
  if (program === 'monochromatic-lint') {
    return args.some(function isRustFile(word,) {
      return word.endsWith('.rs',);
    },)
      ? 'build-or-test'
      : NOT_HEAVY;
  }
  if (program === 'pants') {
    if (args.some(function isGoal(word,) {
      return PANTS_HEAVY_GOALS.has(word,);
    },))
      return 'build-or-test';
    /**
     Position of the goal that runs a task.
     */
    const goal = args.findIndex(function runsATask(word,) {
      return PANTS_TASK_GOALS.has(word,);
    },);
    if (goal === (-1))
      return NOT_HEAVY;
    /**
     Words after `--` belong to the task, not to Pants.
     */
    const end = args.indexOf('--',);
    for (const target of args.slice(goal + 1, (end === (-1)) ? args.length : end,)) {
      if (await pantsTaskIsHeavy({ target, cwd, files, },))
        return 'build-or-test';
    }
    return NOT_HEAVY;
  }
  if ((program === 'podman') || (program === 'docker')) {
    /**
     Subcommand, and the one after it for `podman image build` and `podman container run`.
     */
    const first = firstOperand({ args, optionsWithValue: new Set(['--root', '--runroot', '--url', '-c',]), },);
    /**
     The word that names the work.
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
    const backend = optionValues({ args, names: ['--backend',], },)[0]
      ?? assignments.find(function namesBackend(assignment,) {
        return assignment.name === 'MVM_BACKEND';
      },)?.value
      ?? '';
    return (MVM_LOCAL_BACKENDS.has(backend,)
      && MVM_HEAVY.has(firstOperand({ args, optionsWithValue: new Set(['--backend',]), },).word,))
      ? 'local-virtual-machine'
      : NOT_HEAVY;
  }
  if ((program === 'virt-install')
    || ((program === 'virsh') && args.some(function starts(word,) {
      return (word === 'start') || (word === 'create');
    },)))
    return 'local-virtual-machine';
  if (program === 'git') {
    /**
     Subcommand after Git's own options.
     */
    const { at, word, } = firstOperand({ args, optionsWithValue: new Set(['--git-dir', '--work-tree', '-C', '-c',]), },);
    return ((word === 'worktree') && (args[at + 1] === 'add')) ? 'worktree-add' : NOT_HEAVY;
  }
  return NOT_HEAVY;
}

//endregion Classification

export {
  heavyKindOf,
  NOT_HEAVY,
};
