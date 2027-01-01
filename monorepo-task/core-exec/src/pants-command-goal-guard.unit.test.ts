/**
 The `pants` command guard, through the link people find on their search path, and the decision it makes.

 The program runs from source, so these cases start the committed link itself. The real Pants is replaced by stand-in
 programs written into a throwaway folder: no case starts a nested Pants run. The decisions are read from the built
 bundle, over a made-up repository and over this one.

 @module
 */

import {
  spawn,
  spawnSync,
  type SpawnSyncReturns,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  chmodSync,
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempDisposableSync,
  readdirSync,
  readFileSync,
  symlinkSync,
  writeFileSync,
} from 'node:fs';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';
import { performance, } from 'node:perf_hooks';
import { setTimeout as wait, } from 'node:timers/promises';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  scratchRoot,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  GUARD_STARTS_VARIABLE,
  MOST_GUARD_STARTS_IN_ONE_CHAIN,
  NO_REFUSAL,
  NO_TARGET_KIND,
  pantsCommandRefusalOf,
  pantsTargetKindOfAddress,
  REFUSAL_EXIT_CODE,
  targetKindInBuildText,
} from '../dist/final/node/testing.mjs';

//region Paths and bounds

/**
 This package's source folder, where the guard runs from.
 */
const SOURCE_FOLDER = fileURLToPath(new URL('./', import.meta.url,),);

/**
 Name of the guard's own folder on the search path.
 */
const GUARD_FOLDER_NAME = 'on-search-path-before-the-locked-pants';

/**
 The folder the search path declaration and the CI setup name.
 */
const GUARD_FOLDER = join(
  SOURCE_FOLDER,
  GUARD_FOLDER_NAME,
);

/**
 The committed link people run.
 */
const GUARD = join(
  GUARD_FOLDER,
  'pants',
);

/**
 This repository.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Folders every started program needs: this Node, and the system's shell tools.
 */
const SYSTEM_FOLDERS: readonly string[] = [
  dirname(process.execPath,),
  '/usr/bin',
  '/bin',
];

/**
 How long one started program may take before its case fails: far over a Node start on a loaded runner, and short enough
 that a chain which never ends is reported rather than waited for.
 */
const PROGRAM_BOUND_MS = 60_000;

/**
 After how many starts a stand-in wrapper gives up by itself, so a broken guard cannot start programs without end.
 */
const WRAPPER_GIVES_UP_AFTER = 20;

/**
 Status of a stand-in wrapper that gave up.
 */
const WRAPPER_GAVE_UP_STATUS = 99;

/**
 A status the stand-in Pants ends with when a case wants one it chose.
 */
const CHOSEN_STATUS = 7;

/**
 Status a shell gives a command it cannot find.
 */
const NOT_FOUND_STATUS = 127;

/**
 How many times as long as a direct start of the stand-in a start through the guard may take, each at its quickest of
 {@link TIMING_PAIRS} turns. Other programs only ever make a turn slower, so the quickest turn of each is what the
 programs themselves take, while a guard that waits or reads more is slower in every turn. The middle turn says what
 else ran: on 2026-12-31 the medians were 3.6 and 4.0 with this file alone and 10.97 in the same minutes beside the
 package's other tests, whose single pairs went from 2.88 to 22.70.
 A start through the guard is a Node start that strips types, then the stand-in. Measured on 2026-12-31 on the
 development computer: 4.0 to 6.2 in ten runs with this file alone and 3.7 beside the package's other tests. This is
 about twice the highest, so it fails for a guard that waits, or that reads far more than the folders of the named
 targets: with a wait of 300 ms put into the guard it was red at 20.9, with one of 150 ms still green at 11.2.
 */
const MOST_TIMES_A_DIRECT_START = 12;

/**
 How many pairs the timing case takes turns for.
 */
const TIMING_PAIRS = 15;

/**
 Whether this host has `/proc` and the `script` program: the signal and terminal cases use them.
 */
const ON_LINUX = process.platform === 'linux';

/**
 Whether `/usr/bin/env` is GNU's, which unblocks the signals it resets. Ubuntu 26.04 has the `env` of uutils instead.
 */
const GNU_ENV = ON_LINUX && spawnSync(
  '/usr/bin/env',
  ['--version',],
  { encoding: 'utf8', },
).stdout.includes('GNU coreutils',);

//endregion Paths and bounds

//region Fixtures

/**
 A throwaway folder that is removed when it goes out of use.

 @returns the folder

 @example
 ```ts
 using folder = throwaway();
 ```
 */
function throwaway(): ReturnType<typeof mkdtempDisposableSync> {
  return mkdtempDisposableSync(join(
    scratchRoot(),
    'pants-command-guard-',
  ),);
}

/**
 Writes files under a folder, making the folders between.

 @param root - folder to write under

 @param files - contents by path from the root

 @example
 ```ts
 writeFiles({ root, files: { 'a/BUILD': 'files(name="a")' } });
 ```
 */
function writeFiles({
  root,
  files,
}: {
  readonly root: string;
  readonly files: Readonly<Record<string, string>>;
},): void {
  for (const [path, text,] of Object.entries(files,)) {
    mkdirSync(
      dirname(join(
        root,
        path,
      ),),
      { recursive: true, },
    );
    writeFileSync(
      join(
        root,
        path,
      ),
      text,
    );
  }
}

/**
 Writes a runnable shell stand-in.

 @param folder - folder of the program, made when absent

 @param name - program name

 @param lines - the script after its first line

 @returns the program's path

 @example
 ```ts
 standIn({ folder, name: 'pants', lines: ['exit 0'] });
 ```
 */
function standIn({
  folder,
  name,
  lines,
}: {
  readonly folder: string;
  readonly name: string;
  readonly lines: readonly string[];
},): string {
  mkdirSync(
    folder,
    { recursive: true, },
  );
  /**
   The program.
   */
  const path = join(
    folder,
    name,
  );
  writeFileSync(
    path,
    [
      '#!/bin/sh',
      ...lines,
      '',
    ].join('\n',),
  );
  chmodSync(
    path,
    0o755,
  );
  return path;
}

/**
 A stand-in Pants that records each start, its words, its search path and its input under `record`.

 @param folder - folder of the program

 @param record - folder it writes to

 @example
 ```ts
 recordingPants({ folder, record });
 ```
 */
function recordingPants({
  folder,
  record,
}: {
  readonly folder: string;
  readonly record: string;
},): void {
  mkdirSync(
    record,
    { recursive: true, },
  );
  standIn({
    folder,
    name: 'pants',
    lines: [
      `printf '%s\\n' "$$" >> '${record}/starts'`,
      `printf '%s\\0' "$@" > '${record}/words'`,
      `printf '%s' "$PATH" > '${record}/path'`,
      `cat > '${record}/input'`,
      '[ "$STAND_IN_ENDS_BY_SIGNAL" = yes ] && kill -TERM $$',
      // Arithmetic of an unset variable is 0.
      'exit $((STAND_IN_STATUS))',
    ],
  },);
}

/**
 How many lines a stand-in recorded in one file, none when it never wrote it.

 @param folder - folder the stand-in records into

 @param record - file name

 @returns the count

 @example
 ```ts
 recordedLines({ folder, record: 'starts' });
 ```
 */
function recordedLines({
  folder,
  record,
}: {
  readonly folder: string;
  readonly record: string;
},): number {
  /**
   The record file.
   */
  const path = join(
    folder,
    record,
  );
  return existsSync(path,)
    ? readFileSync(
      path,
      'utf8',
    )
      .split('\n',)
      .filter(function isLine(line,) {
        return line !== '';
      },)
      .length
    : 0;
}

/**
 A search path of the given folders and then the system's.

 @param folders - folders searched first

 @returns the value of `PATH`

 @example
 ```ts
 searchPathOf([GUARD_FOLDER]);
 ```
 */
function searchPathOf(folders: readonly string[],): string {
  return [
    ...folders,
    ...SYSTEM_FOLDERS,
  ].join(delimiter,);
}

/**
 The environment a case starts a program with: this one, with its own search path and no note of an earlier guard.

 @param searchPath - value of `PATH`

 @param extra - further variables

 @returns the environment

 @example
 ```ts
 environmentOf({ searchPath: searchPathOf([GUARD_FOLDER]) });
 ```
 */
function environmentOf({
  searchPath,
  extra = {},
}: {
  readonly searchPath: string;
  readonly extra?: Readonly<Record<string, string>>;
},): NodeJS.ProcessEnv {
  return {
    ...Object.fromEntries(Object.entries(process.env,)
      .filter(function isKept([name,],) {
        return name !== GUARD_STARTS_VARIABLE;
      },),),
    PATH: searchPath,
    ...extra,
  };
}

/**
 Starts a program the way a shell starts what it found on the search path, and waits for it.

 @param program - program to start

 @param words - its arguments

 @param searchPath - value of `PATH`

 @param workingDirectory - folder it runs in

 @param input - standard input

 @param extra - further variables

 @returns how it ended and what it wrote

 @example
 ```ts
 started({ words: ['--version'], searchPath: searchPathOf([GUARD_FOLDER, folder]) });
 ```
 */
function started({
  program = GUARD,
  words,
  searchPath,
  workingDirectory = REPOSITORY_ROOT,
  input = '',
  extra,
}: {
  readonly program?: string;
  readonly words: readonly string[];
  readonly searchPath: string;
  readonly workingDirectory?: string;
  readonly input?: string;
  readonly extra?: Readonly<Record<string, string>>;
},): SpawnSyncReturns<string> {
  return spawnSync(
    program,
    words,
    {
      cwd: workingDirectory,
      encoding: 'utf8',
      input,
      timeout: PROGRAM_BOUND_MS,
      env: environmentOf({
        searchPath,
        ...(extra === undefined ? {} : { extra, }),
      },),
    },
  );
}

/**
 A made-up repository with one target of each sort the guard tells apart.

 @param root - folder to make it in

 @example
 ```ts
 madeUpRepository(folder.path);
 ```
 */
function madeUpRepository(root: string,): void {
  writeFiles({
    root,
    files: {
      'pants.toml': '',
      'BUILD': 'run_shell_command(name="root-task", command="true")\n',
      'a/BUILD': [
        '# run_shell_command(name="in-a-comment")',
        'run_shell_command(',
        '    name="lint",',
        String.raw`    command="echo 'run_shell_command(name=\"in-a-string\")' # not a comment",`,
        ')',
        'adhoc_tool(',
        '    name="build",',
        '    runnable="//:node",',
        '    args=["""',
        'run_shell_command(name="in-a-long-string")',
        '"""],',
        ')',
        'system_binary(name="tool", binary_name="sh")',
        'a_macro(name="made-by-a-macro")',
        'files(name="sources", sources=["x"])',
        'run_shell_command(name="declared-twice", command="true")',
        '',
      ].join('\n',),
      'a/BUILD.more': 'adhoc_tool(name="declared-twice", runnable="//:node")\n',
      'sound/BUILD': 'run_shell_command(name="task", command="true")\n',
    },
  },);
  mkdirSync(join(
    root,
    'unreadable',
  ),);
  // A build file that cannot be read, whoever runs the tests: a link that leads nowhere.
  symlinkSync(
    'nowhere',
    join(
      root,
      'unreadable',
      'BUILD',
    ),
  );
}

/**
 What the guard decides about one command in a made-up repository: the refusal, or nothing.

 @param root - repository

 @param words - arguments given to Pants

 @param folder - folder the command runs in, from the root

 @returns the refusal message or {@link NO_REFUSAL}, and what was reported unreadable

 @example
 ```ts
 judged({ root, words: ['export-codegen', '//a:lint'] });
 ```
 */
function judged({
  root,
  words,
  folder = '.',
}: {
  readonly root: string;
  readonly words: readonly string[];
  readonly folder?: string;
},): {
  readonly refusal: string | symbol;
  readonly unreadable: readonly string[];
} {
  /**
   What was reported.
   */
  const unreadable: string[] = [];
  return {
    refusal: pantsCommandRefusalOf({
      words,
      workingDirectory: join(
        root,
        folder,
      ),
      reportUnreadable: function keep(line: string,): void {
        unreadable.push(line,);
      },
    },),
    unreadable,
  };
}

/**
 The commands a refusal suggests, in order.

 @param refusal - refusal message or {@link NO_REFUSAL}

 @returns the suggested commands, none for no refusal

 @example
 ```ts
 suggestedCommandsOf(refusal);
 ```
 */
function suggestedCommandsOf(refusal: string | symbol,): readonly string[] {
  if ((typeof refusal) !== 'string')
    return [];
  return (refusal as string).split('\n',)
    .flatMap(function commandIn(line,) {
      /**
       Where the command starts, or -1.
       */
      const at = line.indexOf(': pants ',);
      return at === (-1) ? [] : [line.slice(at + ': '.length,),];
    },);
}

/**
 Milliseconds one start of a program takes, which must end with status 0.

 @param program - program to start

 @param words - its arguments

 @param searchPath - value of `PATH`

 @returns the elapsed time

 @example
 ```ts
 millisecondsOfStart({ program: GUARD, words: ['--version'], searchPath });
 ```
 */
function millisecondsOfStart({
  program,
  words,
  searchPath,
}: {
  readonly program: string;
  readonly words: readonly string[];
  readonly searchPath: string;
},): number {
  /**
   When the start began.
   */
  const begun = performance.now();
  /**
   How it ended.
   */
  const run = started({
    program,
    words,
    searchPath,
  },);
  expect(run.status,).toBe(0,);
  return performance.now() - begun;
}

//endregion Fixtures

await describe({
  name: '',
  // The cases start programs; one at a time keeps the timing case and the chains apart.
  concurrency: 1,
  children: [
    describe({
      name: pantsCommandRefusalOf.name,
      children: [
        it({
          name: 'refuses the lint task of this repository that ran nothing and ended 0, and names its run command',
          fn: async () => {
            /**
             The decision about the command in this repository.
             */
            const refusal = pantsCommandRefusalOf({
              words: [
                '--no-pantsd',
                'export-codegen',
                '//package/monorepo-task/core-exec:lint.oxlint',
              ],
              workingDirectory: REPOSITORY_ROOT,
              reportUnreadable: function fail(line: string,): void {
                throw new Error(line,);
              },
            },);
            expect(suggestedCommandsOf(refusal,),)
              .toStrictEqual(['pants --no-pantsd run //package/monorepo-task/core-exec:lint.oxlint',],);
          },
        },),
        ...[
          {
            what: 'a run_shell_command target',
            words: ['export-codegen', '//a:lint',],
            commands: ['pants --no-pantsd run //a:lint',],
          },
          {
            what: 'a system_binary target',
            words: ['export-codegen', '//a:tool',],
            commands: ['pants --no-pantsd run //a:tool',],
          },
          {
            what: 'a root target',
            words: ['export-codegen', '//:root-task',],
            commands: ['pants --no-pantsd run //:root-task',],
          },
          {
            what: 'an address without // , which Pants reads from the folder the command runs in',
            words: ['export-codegen', ':lint',],
            folder: 'a',
            commands: ['pants --no-pantsd run :lint',],
          },
          {
            what: 'a path to a folder from a folder beside it',
            words: ['export-codegen', '../a:lint',],
            folder: 'sound',
            commands: ['pants --no-pantsd run ../a:lint',],
          },
          {
            what: 'a path without // from the root',
            words: ['export-codegen', 'a:lint',],
            commands: ['pants --no-pantsd run a:lint',],
          },
          {
            what: 'options before and after the goal, which the suggested command keeps',
            words: ['-ldebug', '--pantsd', 'export-codegen', '--colors', '//a:lint',],
            commands: ['pants -ldebug --pantsd --colors run //a:lint',],
          },
          {
            what: 'an address written before the goal',
            words: ['//a:lint', 'export-codegen',],
            commands: ['pants --no-pantsd run //a:lint',],
          },
          {
            what: 'words after --, which the suggested command forwards as a shell reads them back',
            words: ['export-codegen', '//a:lint', '--', '--fix', 'two words', '$(x)',],
            commands: [String.raw`pants --no-pantsd run //a:lint -- --fix two\ words \$\(x\)`,],
          },
          {
            what: 'one wrong target among several, with the command for the others',
            words: ['export-codegen', '//a:build', '//a:lint', 'a::',],
            commands: ['pants --no-pantsd run //a:lint', 'pants --no-pantsd export-codegen //a:build a::',],
          },
          {
            what: 'two wrong targets, each with its own run command',
            words: ['export-codegen', '//a:lint', '//a:tool',],
            commands: ['pants --no-pantsd run //a:lint', 'pants --no-pantsd run //a:tool',],
          },
        ].map(function refuses({
          what,
          words,
          commands,
          folder,
        },) {
          return it({
            name: `refuses ${what}`,
            fn: async () => {
              using root = throwaway();
              madeUpRepository(root.path,);
              expect(suggestedCommandsOf(judged({
                root: root.path,
                words,
                ...(folder === undefined ? {} : { folder, }),
              },)
                .refusal,),)
                .toStrictEqual(commands,);
            },
          },);
        },),
        ...[
          ['a kind export-codegen runs', 'export-codegen', '//a:build',],
          ['the run goal', 'run', '//a:lint',],
          ['another goal beside export-codegen', 'export-codegen', 'lint', '//a:lint',],
          ['help about the goal', 'help', 'export-codegen', '//a:lint',],
          ['--help after the target', 'export-codegen', '//a:lint', '--help',],
          ['-h', '-h', 'export-codegen', '//a:lint',],
          ['--version', '--version', 'export-codegen', '//a:lint',],
          ['a filter that may leave the target out', '--filter-target-type=adhoc_tool', 'export-codegen', '//a:lint',],
          ['a tag filter', '--tag=-slow', 'export-codegen', '//a:lint',],
          ['a spec that takes the target out again', 'export-codegen', '//a:lint', '-//a:lint',],
          ['other build files', '--pants-config-files=other.toml', 'export-codegen', '//a:lint',],
          ['a glob of every target', 'export-codegen', 'a::',],
          ['a glob of one folder', 'export-codegen', 'a:',],
          ['a folder alone', 'export-codegen', 'a/',],
          ['an address behind --', 'export-codegen', '//a:build', '--', '//a:lint',],
          ['export-codegen behind --', 'run', '//a:lint', '--', 'export-codegen',],
          ['a target behind a macro', 'export-codegen', '//a:made-by-a-macro',],
          ['a files target', 'export-codegen', '//a:sources',],
          ['a name two declarations carry', 'export-codegen', '//a:declared-twice',],
          ['a name only a comment has', 'export-codegen', '//a:in-a-comment',],
          ['a name only a string has', 'export-codegen', '//a:in-a-string',],
          ['a name only a long string has', 'export-codegen', '//a:in-a-long-string',],
          ['a folder that does not exist', 'export-codegen', '//absent:lint',],
          ['a path that leaves the repository', 'export-codegen', '../../outside:lint',],
          ['a command without a goal', '//a:lint',],
        ].map(function passes([what, ...words],) {
          return it({
            name: `leaves Pants ${String(what,)}`,
            fn: async () => {
              using root = throwaway();
              madeUpRepository(root.path,);
              expect(judged({
                root: root.path,
                words,
              },),)
                .toStrictEqual({
                  refusal: NO_REFUSAL,
                  unreadable: [],
                },);
            },
          },);
        },),
        it({
          name: 'leaves a command outside any Pants repository to Pants',
          fn: async () => {
            using root = throwaway();
            writeFiles({
              root: root.path,
              files: { 'a/BUILD': 'run_shell_command(name="lint", command="true")\n', },
            },);
            expect(judged({
              root: root.path,
              words: ['export-codegen', 'a:lint',],
            },)
              .refusal,)
              .toBe(NO_REFUSAL,);
          },
        },),
        it({
          name: 'hands a target whose BUILD file cannot be read to Pants and says so, and still refuses a wrong sibling',
          fn: async () => {
            using root = throwaway();
            madeUpRepository(root.path,);
            /**
             The decision about the unreadable target alone.
             */
            const alone = judged({
              root: root.path,
              words: ['export-codegen', '//unreadable:task',],
            },);
            expect(alone.refusal,).toBe(NO_REFUSAL,);
            expect(alone.unreadable.length,).toBe(1,);
            expect(alone.unreadable[0],).toContain('//unreadable:task',);
            expect(suggestedCommandsOf(judged({
              root: root.path,
              words: ['export-codegen', '//unreadable:task', '//sound:task',],
            },)
              .refusal,),)
              .toStrictEqual([
                'pants --no-pantsd run //sound:task',
                'pants --no-pantsd export-codegen //unreadable:task',
              ],);
          },
        },),
      ],
    },),
    describe({
      name: targetKindInBuildText.name,
      children: [
        it({
          name: 'reads the kind of a declaration written on one line or over several, and only its own name argument',
          fn: async () => {
            /**
             One declaration of each layout, with a nested call that names something else.
             */
            const text = [
              'files(name="one-line", sources=[])',
              'adhoc_tool(',
              '    name="over-lines",',
              '    args=[parametrize(name="nested")],',
              ')',
              '',
            ].join('\n',);
            expect([
              'one-line',
              'over-lines',
              'nested',
              'absent',
            ].map(function kindOf(targetName,) {
              return targetKindInBuildText({
                text,
                targetName,
              },);
            },),)
              .toStrictEqual([
                'files',
                'adhoc_tool',
                NO_TARGET_KIND,
                NO_TARGET_KIND,
              ],);
          },
        },),
        it({
          name: 'finds no kind for a name that is put together rather than written',
          fn: async () => {
            expect([
              'run_shell_command(name=f"{x}task")',
              'run_shell_command(name="ta" "sk")',
              'run_shell_command(name="task" + x)',
              'run_shell_command(x.name="task")',
              'run_shell_command(name="task"',
              '"unclosed',
            ].map(function kindOf(text,) {
              return targetKindInBuildText({
                text,
                targetName: 'task',
              },);
            },),)
              .toStrictEqual(Array.from(
                { length: 6, },
                function none() {
                  return NO_TARGET_KIND;
                },
              ),);
          },
        },),
        it({
          name: 'answers for this repository as its BUILD files are written',
          fn: async () => {
            expect([
              '//package/monorepo-task/core-exec:lint.oxlint',
              '//package/monorepo-task/core-exec:build',
              '//:pants',
              'package/monorepo-task/core-exec:build',
            ].map(function kindOf(address,) {
              return pantsTargetKindOfAddress({
                address,
                repositoryRoot: REPOSITORY_ROOT,
              },);
            },),)
              .toStrictEqual([
                'run_shell_command',
                'adhoc_tool',
                'system_binary',
                NO_TARGET_KIND,
              ],);
          },
        },),
      ],
    },),
    describe({
      name: 'the program people run',
      children: [
        it({
          name: 'ends the command that would run nothing with its own status and never starts Pants',
          fn: async () => {
            using folder = throwaway();
            recordingPants({
              folder: join(
                folder.path,
                'bin',
              ),
              record: folder.path,
            },);
            /**
             The refused command.
             */
            const run = started({
              words: [
                '--no-pantsd',
                'export-codegen',
                '//package/monorepo-task/core-exec:lint.oxlint',
              ],
              searchPath: searchPathOf([
                GUARD_FOLDER,
                join(
                  folder.path,
                  'bin',
                ),
              ],),
            },);
            expect(run.status,).toBe(REFUSAL_EXIT_CODE,);
            expect(run.stderr,).toContain('pants --no-pantsd run //package/monorepo-task/core-exec:lint.oxlint',);
            expect(run.stdout,).toBe('',);
            expect(recordedLines({
              folder: folder.path,
              record: 'starts',
            },),)
              .toBe(0,);
          },
        },),
        it({
          name: 'hands every word, standard input and the exit status through, and takes only its own folder off PATH',
          fn: async () => {
            using folder = throwaway();
            /**
             Folder of the stand-in Pants.
             */
            const bin = join(
              folder.path,
              'bin',
            );
            recordingPants({
              folder: bin,
              record: folder.path,
            },);
            /**
             Words a shell or `env` could take for something else.
             */
            const words = [
              '--no-pantsd',
              'run',
              '//a:b',
              '--',
              'two words',
              '',
              'a=b',
              '-x',
              'line\nbreak',
              '$(id)',
            ];
            /**
             The command through the guard.
             */
            const run = started({
              words,
              input: 'typed at the keyboard\n',
              searchPath: searchPathOf([
                GUARD_FOLDER,
                bin,
              ],),
              extra: { STAND_IN_STATUS: String(CHOSEN_STATUS,), },
            },);
            expect({
              status: run.status,
              stderr: run.stderr,
              words: readFileSync(
                join(
                  folder.path,
                  'words',
                ),
                'utf8',
              ),
              input: readFileSync(
                join(
                  folder.path,
                  'input',
                ),
                'utf8',
              ),
              path: readFileSync(
                join(
                  folder.path,
                  'path',
                ),
                'utf8',
              ),
            },)
              .toStrictEqual({
                status: CHOSEN_STATUS,
                stderr: '',
                words: words.map(function ended(word,) {
                  return `${word}\0`;
                },)
                  .join('',),
                input: 'typed at the keyboard\n',
                path: searchPathOf([bin,],),
              },);
          },
        },),
        it({
          name: 'ends by the signal that ended Pants',
          fn: async () => {
            using folder = throwaway();
            recordingPants({
              folder: join(
                folder.path,
                'bin',
              ),
              record: folder.path,
            },);
            /**
             The command whose Pants ends itself with a signal.
             */
            const run = started({
              words: ['--version',],
              searchPath: searchPathOf([
                GUARD_FOLDER,
                join(
                  folder.path,
                  'bin',
                ),
              ],),
              extra: { STAND_IN_ENDS_BY_SIGNAL: 'yes', },
            },);
            expect(run.signal,).toBe('SIGTERM',);
          },
        },),
        it({
          name: 'is replaced by Pants in its own process, which gets the signals sent to it, SIGUSR1 among them',
          fn: async () => {
            using folder = throwaway();
            /**
             Folder of the stand-in Pants.
             */
            const bin = join(
              folder.path,
              'bin',
            );
            /**
             Signal Node leaves blocked when its inspector is off, which the option below does where `env` can unblock it.
             */
            const signal = GNU_ENV ? 'USR1' : 'TERM';
            standIn({
              folder: bin,
              name: 'pants',
              lines: [
                `trap 'exit ${String(CHOSEN_STATUS,)}' ${signal}`,
                // Written under another name first, so the file is whole from the moment it exists.
                `printf '%s' "$$" > '${folder.path}/ready.part'`,
                `mv '${folder.path}/ready.part' '${folder.path}/ready'`,
                'while :; do sleep 0.05; done',
              ],
            },);
            /**
             The guard, started and left running.
             */
            const child = spawn(
              GUARD,
              ['--version',],
              {
                cwd: REPOSITORY_ROOT,
                stdio: 'ignore',
                timeout: PROGRAM_BOUND_MS,
                killSignal: 'SIGKILL',
                env: environmentOf({
                  searchPath: searchPathOf([
                    GUARD_FOLDER,
                    bin,
                  ],),
                  extra: GNU_ENV ? { NODE_OPTIONS: '--disable-sigusr1', } : {},
                },),
              },
            );
            /**
             How the process ends.
             */
            const ended = once(
              child,
              'exit',
            );
            while (!existsSync(join(
              folder.path,
              'ready',
            ),))
              // oxlint-disable-next-line no-await-in-loop -- waits for the stand-in to be listening before the signal is sent.
              await wait(10,);
            expect(readFileSync(
              join(
                folder.path,
                'ready',
              ),
              'utf8',
            ),)
              .toBe(String(child.pid,),);
            child.kill(`SIG${signal}`,);
            expect((await ended)[0],).toBe(CHOSEN_STATUS,);
          },
          timeout: PROGRAM_BOUND_MS,
        },),
        it({
          name: 'gives Pants the signals and blocking streams a direct start gives, also after it wrote to standard error',
          skip: ON_LINUX ? false : 'reads /proc',
          fn: async () => {
            using folder = throwaway();
            /**
             Folder of the stand-in Pants.
             */
            const bin = join(
              folder.path,
              'bin',
            );
            /**
             Repository with a BUILD file the guard reports before it starts Pants.
             */
            const root = join(
              folder.path,
              'repository',
            );
            madeUpRepository(root,);
            /**
             Prints what the program inherited: blocked and ignored signals, and the flags of its three streams.
             */
            const probe = standIn({
              folder: bin,
              name: 'pants',
              lines: [
                'exec grep -h -E \'^(SigBlk|SigIgn|flags):\' /proc/self/status /proc/self/fdinfo/0 /proc/self/fdinfo/1 /proc/self/fdinfo/2',
              ],
            },);
            /**
             Words that make the guard write a line and then start Pants.
             */
            const words = [
              'export-codegen',
              '//unreadable:task',
            ];
            /**
             What a direct start inherits.
             */
            const direct = started({
              program: probe,
              words,
              workingDirectory: root,
              searchPath: searchPathOf([],),
            },);
            /**
             What a start through the guard inherits, with a Node warning on the way. The preload waits after the warning,
             so Node prints it before the guard runs, and printing it is what leaves a stream non-blocking.
             */
            const guarded = started({
              words,
              workingDirectory: root,
              searchPath: searchPathOf([
                GUARD_FOLDER,
                bin,
              ],),
              extra: {
                NODE_OPTIONS: '--import=data:text/javascript,process.emitWarning(String(1));await(new(Promise)((done)=>setTimeout(done,10)))',
              },
            },);
            expect(guarded.stderr,).toContain('could not check //unreadable:task',);
            expect(direct.stdout,).toContain('SigBlk',);
            expect(guarded.stdout,).toBe(direct.stdout,);
          },
        },),
        it({
          name: 'unblocks the SIGUSR1 that Node leaves blocked when its inspector is off',
          skip: GNU_ENV ? false : 'needs the env of GNU coreutils, which alone unblocks signals',
          fn: async () => {
            using folder = throwaway();
            /**
             Folder of the stand-in Pants.
             */
            const bin = join(
              folder.path,
              'bin',
            );
            /**
             Prints the signals the program inherited as blocked.
             */
            standIn({
              folder: bin,
              name: 'pants',
              lines: ['exec grep -h \'^SigBlk:\' /proc/self/status',],
            },);
            /**
             The start through a guard whose Node blocks the signal.
             */
            const guarded = started({
              words: ['--version',],
              searchPath: searchPathOf([
                GUARD_FOLDER,
                bin,
              ],),
              extra: { NODE_OPTIONS: '--disable-sigusr1', },
            },);
            expect(guarded.stdout,).toBe('SigBlk:\t0000000000000000\n',);
          },
        },),
        it({
          name: 'leaves a terminal a terminal',
          skip: ON_LINUX ? false : 'uses the script program of util-linux',
          fn: async () => {
            using folder = throwaway();
            /**
             Folder of the stand-in Pants.
             */
            const bin = join(
              folder.path,
              'bin',
            );
            standIn({
              folder: bin,
              name: 'pants',
              lines: ['[ -t 0 ] && [ -t 1 ] && [ -t 2 ] && echo all-three-are-terminals',],
            },);
            /**
             The guard started under a pseudo-terminal.
             */
            const run = started({
              program: 'script',
              words: [
                '--quiet',
                '--return',
                '--command',
                `'${GUARD}' --version`,
                '/dev/null',
              ],
              searchPath: searchPathOf([
                GUARD_FOLDER,
                bin,
              ],),
            },);
            expect(run.stdout,).toContain('all-three-are-terminals',);
          },
        },),
      ],
    },),
    describe({
      name: 'the guard never starts itself',
      children: [
        it({
          name: 'skips the guard of another checkout and starts Pants once',
          fn: async () => {
            using folder = throwaway();
            /**
             A second checkout's copy of the guard and its link.
             */
            const other = join(
              folder.path,
              'other-checkout',
            );
            mkdirSync(other,);
            for (const file of readdirSync(SOURCE_FOLDER,)) {
              if (file.endsWith('.ts',) && (!file.endsWith('.test.ts',)))
                copyFileSync(
                  join(
                    SOURCE_FOLDER,
                    file,
                  ),
                  join(
                    other,
                    file,
                  ),
                );
            }
            writeFiles({
              root: other,
              files: { 'package.json': '{ "type": "module" }', },
            },);
            mkdirSync(join(
              other,
              GUARD_FOLDER_NAME,
            ),);
            symlinkSync(
              '../pants-command-goal-guard.ts',
              join(
                other,
                GUARD_FOLDER_NAME,
                'pants',
              ),
            );
            expect(readdirSync(other,),).toContain('pants-command-goal-guard.ts',);
            recordingPants({
              folder: join(
                folder.path,
                'bin',
              ),
              record: folder.path,
            },);
            /**
             The command with both guards ahead of Pants.
             */
            const run = started({
              words: ['--version',],
              searchPath: searchPathOf([
                GUARD_FOLDER,
                join(
                  other,
                  GUARD_FOLDER_NAME,
                ),
                join(
                  folder.path,
                  'bin',
                ),
              ],),
            },);
            expect({
              status: run.status,
              stderr: run.stderr,
              starts: recordedLines({
                folder: folder.path,
                record: 'starts',
              },),
              path: readFileSync(
                join(
                  folder.path,
                  'path',
                ),
                'utf8',
              ),
            },)
              .toStrictEqual({
                status: 0,
                stderr: '',
                starts: 1,
                path: searchPathOf([join(
                  folder.path,
                  'bin',
                ),],),
              },);
          },
        },),
        it({
          name: 'ends as not found when the search path holds nothing but the guard',
          fn: async () => {
            /**
             The command with no Pants behind the guard.
             */
            const run = started({
              words: ['--version',],
              searchPath: searchPathOf([GUARD_FOLDER,],),
            },);
            expect(run.status,).toBe(NOT_FOUND_STATUS,);
            expect(run.stderr,).toContain('no Pants program on the search path',);
          },
        },),
        it({
          name: 'passes over a folder and a file that cannot be run, both named pants',
          fn: async () => {
            using folder = throwaway();
            mkdirSync(
              join(
                folder.path,
                'a-folder',
                'pants',
              ),
              { recursive: true, },
            );
            writeFiles({
              root: folder.path,
              files: { 'a-file/pants': '#!/bin/sh\nexit 1\n', },
            },);
            recordingPants({
              folder: join(
                folder.path,
                'bin',
              ),
              record: folder.path,
            },);
            /**
             The command with both ahead of Pants.
             */
            const run = started({
              words: ['--version',],
              searchPath: searchPathOf([
                GUARD_FOLDER,
                join(
                  folder.path,
                  'a-folder',
                ),
                join(
                  folder.path,
                  'a-file',
                ),
                join(
                  folder.path,
                  'bin',
                ),
              ],),
            },);
            expect(run.status,).toBe(0,);
            expect(recordedLines({
              folder: folder.path,
              record: 'starts',
            },),)
              .toBe(1,);
          },
        },),
        it({
          name: 'gets past a program that replaces itself with the guard again, as the script Pants writes for a runnable dependency does',
          fn: async () => {
            using folder = throwaway();
            standIn({
              folder: join(
                folder.path,
                'wrapper',
              ),
              name: 'pants',
              lines: [
                `echo started >> '${folder.path}/wrapper-starts'`,
                `[ "$(wc -l < '${folder.path}/wrapper-starts')" -gt ${String(WRAPPER_GIVES_UP_AFTER,)} ] && exit ${String(WRAPPER_GAVE_UP_STATUS,)}`,
                `exec '${GUARD}' "$@"`,
              ],
            },);
            recordingPants({
              folder: join(
                folder.path,
                'bin',
              ),
              record: folder.path,
            },);
            /**
             The command with the wrapper ahead of Pants.
             */
            const run = started({
              words: ['--version',],
              searchPath: searchPathOf([
                GUARD_FOLDER,
                join(
                  folder.path,
                  'wrapper',
                ),
                join(
                  folder.path,
                  'bin',
                ),
              ],),
            },);
            expect({
              status: run.status,
              wrapperStarts: recordedLines({
                folder: folder.path,
                record: 'wrapper-starts',
              },),
              pantsStarts: recordedLines({
                folder: folder.path,
                record: 'starts',
              },),
            },)
              .toStrictEqual({
                status: 0,
                wrapperStarts: 1,
                pantsStarts: 1,
              },);
          },
        },),
        it({
          name: 'stops a chain in which a program starts the guard again as a child, after the bound of starts',
          fn: async () => {
            using folder = throwaway();
            standIn({
              folder: join(
                folder.path,
                'wrapper',
              ),
              name: 'pants',
              lines: [
                `echo started >> '${folder.path}/wrapper-starts'`,
                `[ "$(wc -l < '${folder.path}/wrapper-starts')" -gt ${String(WRAPPER_GIVES_UP_AFTER,)} ] && exit ${String(WRAPPER_GAVE_UP_STATUS,)}`,
                `'${GUARD}' "$@"`,
                'exit $?',
              ],
            },);
            /**
             The command with only the wrapper behind the guard.
             */
            const run = started({
              words: ['--version',],
              searchPath: searchPathOf([
                GUARD_FOLDER,
                join(
                  folder.path,
                  'wrapper',
                ),
              ],),
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain(join(
              folder.path,
              'wrapper',
              'pants',
            ),);
            expect(recordedLines({
              folder: folder.path,
              record: 'wrapper-starts',
            },),)
              .toBe(MOST_GUARD_STARTS_IN_ONE_CHAIN,);
          },
          timeout: PROGRAM_BOUND_MS,
        },),
      ],
    },),
    describe({
      name: 'what the guard adds to a call',
      children: [
        it({
          name: `takes less than ${String(MOST_TIMES_A_DIRECT_START,)} direct starts of a stand-in Pants, taking turns`,
          fn: async () => {
            using folder = throwaway();
            /**
             Folder of a stand-in that is a Node start and nothing else.
             */
            const bin = join(
              folder.path,
              'bin',
            );
            writeFiles({
              root: bin,
              files: { pants: '#!/usr/bin/env node\nprocess.exit(0);\n', },
            },);
            chmodSync(
              join(
                bin,
                'pants',
              ),
              0o755,
            );
            /**
             A command whose target the guard looks up in this repository's root BUILD file, the largest it reads often.
             */
            const words = [
              '--no-pantsd',
              'export-codegen',
              '//:chromapm.rust-toolchain-file',
            ];
            /**
             Milliseconds of the direct and the guarded start of each pair.
             */
            const pairs = Array.from(
              { length: TIMING_PAIRS, },
              function pair() {
                /**
                 The direct start.
                 */
                const direct = millisecondsOfStart({
                  program: join(
                    bin,
                    'pants',
                  ),
                  words,
                  searchPath: searchPathOf([bin,],),
                },);
                /**
                 The start through the guard, right after it.
                 */
                const guarded = millisecondsOfStart({
                  program: GUARD,
                  words,
                  searchPath: searchPathOf([
                    GUARD_FOLDER,
                    bin,
                  ],),
                },);
                return {
                  direct,
                  guarded,
                };
              },
            );
            /**
             The quickest direct start.
             */
            const quickestDirect = Math.min(...pairs.map(function directOf({ direct, },) {
              return direct;
            },),);
            /**
             The quickest start through the guard.
             */
            const quickestGuarded = Math.min(...pairs.map(function guardedOf({ guarded, },) {
              return guarded;
            },),);
            /**
             How many times as long the guarded start takes when nothing else holds either up.
             */
            const times = quickestGuarded / quickestDirect;
            process.stdout.write(`guarded start over direct start, the quickest of ${String(TIMING_PAIRS,)} turns each: ${times.toFixed(2,)} (${quickestGuarded.toFixed(0,)} ms over ${quickestDirect.toFixed(0,)} ms)\n`,);
            expect(times,).toBeLessThan(MOST_TIMES_A_DIRECT_START,);
          },
          timeout: PROGRAM_BOUND_MS,
        },),
      ],
    },),
  ],
},);
