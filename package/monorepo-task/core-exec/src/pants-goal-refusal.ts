/**
 Decides whether a Pants command line asks `export-codegen` for a target it runs nothing for, and words the refusal.

 The locked Pants 2.34.0 `pants/backend/codegen/export_codegen_goal.py` leaves out every target without a codegen
 source and ends with status 0: it warns `No codegen files/targets matched` when nothing is left, and says nothing when
 another named target still has a source. It declares no option to make either an error. A `run_shell_command` or
 `system_binary` target is run by `run` and has no such source.

 It refuses only what it is certain of. Everything else goes to Pants: another goal beside `export-codegen`, a help or
 version request, an option that leaves targets out, a target written some other way than one address, and a BUILD file
 that cannot be read. Imports only `node:` modules and sibling files that do.

 @module
 */

import {
  existsSync,
} from 'node:fs';
import {
  isAbsolute,
  join,
  relative,
  resolve,
  sep,
} from 'node:path';

import {
  NO_TARGET_KIND,
  PANTS_CONFIG_FILE,
  pantsTargetKindOfAddress,
  repositoryRootOf,
} from './pants-target-kind-of-build.ts';
import {
  shellWordAsPrintfQ,
} from './shell-word-as-printf-q.ts';

/* oxlint-disable no-restricted-syntax/no-sync -- the Pants command guard looks for pants.toml before it starts anything. */

//region Constants

/**
 Pants goal that leaves out, without an error, a target that has no codegen source.
 */
const EXPORT_CODEGEN_GOAL = 'export-codegen';

/**
 Exit status of a command the guard refuses.
 */
export const REFUSAL_EXIT_CODE = 2;

/**
 Answer of {@link pantsCommandRefusalOf} when Pants should receive the command unchanged.
 */
export const NO_REFUSAL: unique symbol = Symbol('the command reaches Pants unchanged',);

/**
 Target kinds that `run` accepts and `export-codegen` runs nothing for. A kind outside this set, a macro's word among
 them, is left to Pants.
 */
export const RUN_ONLY_TARGET_KINDS: ReadonlySet<string> = new Set([
  'run_shell_command',
  'system_binary',
],);

/**
 Separator between Pants' own words and the words it forwards to a target.
 */
const PASSTHROUGH_SEPARATOR = '--';

/**
 Options that stand alone and ask Pants to print something instead of running a goal.
 */
const PRINTING_OPTIONS: ReadonlySet<string> = new Set([
  '-h',
  '-v',
  '-V',
  '--version',
],);

/**
 Starts of the options that make Pants print help, leave targets out, or read targets from somewhere else than the
 committed BUILD files.
 */
const CHANGING_OPTION_STARTS: readonly string[] = [
  '--help',
  '--filter-',
  '--tag',
  '--changed-',
  '--build-',
  '--pants-buildroot',
  '--pants-config-files',
  '--pants-ignore',
];

/**
 Options that already say whether Pants uses its daemon.
 */
const DAEMON_OPTIONS: ReadonlySet<string> = new Set([
  '--pantsd',
  '--no-pantsd',
],);

/**
 Characters a written address has and this guard reads. A glob, a generated target's `#` and a parametrized `@` are left
 to Pants.
 */
const ADDRESS_CHARACTERS = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_./:-';

//endregion Constants

//region Reading the command line

/**
 The words of a command line that asks `export-codegen` alone to run targets.
 */
type ExportCodegenCommand = {
  /**
   Words that start with a dash, before the separator.
   */
  readonly options: readonly string[];
  /**
   Words naming targets or files.
   */
  readonly specs: readonly string[];
  /**
   Words after the separator.
   */
  readonly passthrough: readonly string[];
};

/**
 Answer of {@link exportCodegenCommandOf} for every other command line.
 */
const NOT_THAT_COMMAND: unique symbol = Symbol('command other than export-codegen alone, which Pants gets unjudged',);

/**
 Whether an option changes what a command runs, so the named targets no longer say what Pants would do.

 @param option - word that starts with a dash

 @returns true for a printing, filtering or target-source option, and for a spec that leaves targets out

 @example
 ```ts
 changesWhatRuns('-//package/a:b'); // true
 changesWhatRuns('--no-pantsd'); // false
 ```
 */
function changesWhatRuns(option: string,): boolean {
  if (PRINTING_OPTIONS.has(option,))
    return true;
  if (option.startsWith(PASSTHROUGH_SEPARATOR,))
    return CHANGING_OPTION_STARTS.some(function starts(start,) {
      return option.startsWith(start,);
    },);
  // One dash before a path or an address takes targets away from the command.
  return option.includes(':',) || option.includes('/',);
}

/**
 Reads a command line as `export-codegen` over some targets.

 @param words - arguments given to Pants

 @returns the parts, or {@link NOT_THAT_COMMAND} when `export-codegen` is absent, is not the only goal, or an option
 changes what runs

 @example
 ```ts
 exportCodegenCommandOf(['--no-pantsd', 'export-codegen', '//a:b']);
 // { options: ['--no-pantsd'], specs: ['//a:b'], passthrough: [] }
 ```
 */
function exportCodegenCommandOf(words: readonly string[],): ExportCodegenCommand | typeof NOT_THAT_COMMAND {
  /**
   Where the forwarded words start, or -1.
   */
  const separatorAt = words.indexOf(PASSTHROUGH_SEPARATOR,);
  /**
   Words Pants itself reads.
   */
  const own = separatorAt === (-1) ? words : words.slice(
    0,
    separatorAt,
  );
  if (!own.includes(EXPORT_CODEGEN_GOAL,))
    return NOT_THAT_COMMAND;
  /**
   Dash words.
   */
  const options = own.filter(function isOption(word,) {
    return word.startsWith('-',);
  },);
  if (options.some(changesWhatRuns,))
    return NOT_THAT_COMMAND;
  /**
   The other words but the goal.
   */
  const specs = own.filter(function isSpec(word,) {
    return (!word.startsWith('-',)) && (word !== EXPORT_CODEGEN_GOAL);
  },);
  // A bare word is another goal, `help` among them, or something this cannot tell from one.
  if (specs.some(function isBareWord(word,) {
    return !(word.includes(':',) || word.includes('/',));
  },))
    return NOT_THAT_COMMAND;
  return {
    options,
    specs,
    passthrough: separatorAt === (-1) ? [] : words.slice(separatorAt + 1,),
  };
}

/**
 Answer of {@link rootAddressOf} for a spec that does not name one target in the repository.
 */
const NOT_ONE_TARGET: unique symbol = Symbol('the spec is not one address',);

/**
 The address from the repository root that a written spec names, read as Pants reads it: after `//` from the root,
 otherwise from the folder the command runs in.

 @param spec - word naming a target

 @param workingDirectory - absolute folder the command runs in

 @param repositoryRoot - absolute repository root

 @returns the `//folder:name` address, or {@link NOT_ONE_TARGET} for a glob, a file, a folder or a path outside the
 repository

 @example
 ```ts
 rootAddressOf({ spec: ':lint', workingDirectory: '/repo/a', repositoryRoot: '/repo' });
 // '//a:lint'
 ```
 */
function rootAddressOf({
  spec,
  workingDirectory,
  repositoryRoot,
}: {
  readonly spec: string;
  readonly workingDirectory: string;
  readonly repositoryRoot: string;
},): string | typeof NOT_ONE_TARGET {
  /**
   Position of the colon before the target name.
   */
  const colonAt = spec.lastIndexOf(':',);
  if ((colonAt === (-1))
    || (colonAt === (spec.length - 1))
    || (spec.charAt(colonAt - 1,) === ':'))
    return NOT_ONE_TARGET;
  if (Array.from(spec,)
    .some(function unknown(character,) {
      return !ADDRESS_CHARACTERS.includes(character,);
    },))
    return NOT_ONE_TARGET;
  /**
   The part before the colon.
   */
  const written = spec.slice(
    0,
    colonAt,
  );
  /**
   Folder the spec names.
   */
  const folder = written.startsWith('//',)
    ? join(
      repositoryRoot,
      written.slice('//'.length,),
    )
    : resolve(
      workingDirectory,
      written,
    );
  /**
   That folder from the root.
   */
  const fromRoot = relative(
    repositoryRoot,
    folder,
  );
  if ((fromRoot === '..') || fromRoot.startsWith(`..${sep}`,)
    || isAbsolute(fromRoot,))
    return NOT_ONE_TARGET;
  return `//${fromRoot.split(sep,)
    .join('/',)}:${spec.slice(colonAt + 1,)}`;
}

//endregion Reading the command line

//region Wording

/**
 One line a shell reads back as the given Pants words.

 @param words - arguments for Pants

 @returns the command

 @example
 ```ts
 pantsCommandLine(['run', '//a:b', '--', 'two words']);
 // 'pants run //a:b -- two\\ words'
 ```
 */
function pantsCommandLine(words: readonly string[],): string {
  return [
    'pants',
    ...words.map(function quoted(word,) {
      return shellWordAsPrintfQ(word,);
    },),
  ].join(' ',);
}

/**
 One named target the goal runs nothing for.
 */
type SkippedTarget = {
  readonly spec: string;
  readonly kind: string;
};

/**
 The refusal for a command: each target that would be left out with the command that runs it, and the command for the
 targets that are fine.

 @param command - the parsed command

 @param skipped - targets the goal would leave out

 @returns the message

 @example
 ```ts
 refusalText({ command, skipped: [{ spec: '//a:b', kind: 'run_shell_command' }] });
 ```
 */
function refusalText({
  command,
  skipped,
}: {
  readonly command: ExportCodegenCommand;
  readonly skipped: readonly SkippedTarget[];
},): string {
  /**
   Options every suggested command keeps, with the daemon choice this repository writes when none is made.
   */
  const options = command.options
    .some(function choosesDaemon(option,) {
      return DAEMON_OPTIONS.has(option,);
    },)
    ? command.options
    : [
      '--no-pantsd',
      ...command.options,
    ];
  /**
   Words the caller forwarded.
   */
  const { passthrough, } = command;
  /**
   Words forwarded to each suggested command.
   */
  const forwarded = passthrough.length === 0
    ? []
    : [
      PASSTHROUGH_SEPARATOR,
      ...passthrough,
    ];
  /**
   Targets named beside the refused ones.
   */
  const others = command.specs
    .filter(function isFine(spec,) {
      return skipped.every(function differs(target,) {
        return target.spec !== spec;
      },);
    },);
  return [
    `pants: nothing was run. \`${EXPORT_CODEGEN_GOAL}\` leaves out a target it has no source to generate from, and Pants still ends with status 0, which reads as a passed check.`,
    ...skipped.map(function lineOf(target,) {
      return `${target.spec} is a \`${target.kind}\` target. Run it with: ${pantsCommandLine([
        ...options,
        'run',
        target.spec,
        ...forwarded,
      ],)}`;
    },),
    ...(others.length === 0
      ? []
      : [`The other targets still go through ${EXPORT_CODEGEN_GOAL}: ${pantsCommandLine([
        ...options,
        EXPORT_CODEGEN_GOAL,
        ...others,
        ...forwarded,
      ],)}`,]),
  ].join('\n',);
}

//endregion Wording

//region Judging

/**
 The refusal for a Pants command line that asks `export-codegen` to run a target it would leave out, or
 {@link NO_REFUSAL} when Pants should receive the command.

 @param words - arguments given to Pants

 @param workingDirectory - absolute folder the command runs in

 @param reportUnreadable - told about each target whose BUILD file could not be read; such a target is left to Pants

 @returns the refusal message, or {@link NO_REFUSAL}

 @example
 ```ts
 pantsCommandRefusalOf({
   words: ['--no-pantsd', 'export-codegen', '//package/monorepo-task/core-exec:lint.oxlint'],
   workingDirectory: '/repo',
   reportUnreadable: console.error,
 });
 ```
 */
export function pantsCommandRefusalOf({
  words,
  workingDirectory,
  reportUnreadable,
}: {
  readonly words: readonly string[];
  readonly workingDirectory: string;
  readonly reportUnreadable: (line: string) => void;
},): string | typeof NO_REFUSAL {
  /**
   The command, when it is one to judge.
   */
  const command = exportCodegenCommandOf(words,);
  if (command === NOT_THAT_COMMAND)
    return NO_REFUSAL;
  /**
   Root the addresses are written against.
   */
  const repositoryRoot = repositoryRootOf(workingDirectory,);
  if (!existsSync(join(
    repositoryRoot,
    PANTS_CONFIG_FILE,
  ),))
    return NO_REFUSAL;
  /**
   Named targets the goal would leave out.
   */
  const skipped: SkippedTarget[] = [];
  for (const spec of command.specs) {
    /**
     The spec from the root.
     */
    const address = rootAddressOf({
      spec,
      workingDirectory,
      repositoryRoot,
    },);
    if (address === NOT_ONE_TARGET)
      continue;
    try {
      /**
       Kind its BUILD file declares.
       */
      const kind = pantsTargetKindOfAddress({
        address,
        repositoryRoot,
      },);
      if ((kind !== NO_TARGET_KIND) && RUN_ONLY_TARGET_KINDS.has(kind,))
        skipped.push({
          spec,
          kind,
        },);
    }
    catch (error) {
      reportUnreadable(`pants: could not check ${spec}, so Pants gets it as written: ${String(error,)}`,);
    }
  }
  return skipped.length === 0 ? NO_REFUSAL : refusalText({
    command,
    skipped,
  },);
}

//endregion Judging
