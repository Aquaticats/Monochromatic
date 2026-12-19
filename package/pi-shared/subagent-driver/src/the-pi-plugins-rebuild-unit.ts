/**
 The names, the paths and the rendered text of the two systemd user units that rebuild Pi's built plugin files at each move of `main`
 in the main checkout. `the-steps-of-the-pi-plugins-rebuild-unit.ts` writes, removes and checks them, and
 `install-the-pi-plugins-rebuild-unit.ts` is the command a person runs.

 Every path here is derived from the home and the checkout it is given, never from the environment, so a home named on the command line
 names every path the units land in and none of the account's own.

 @module
 */

import { readFile, } from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';
import { OOM_POLICY_OF_A_UNIT, } from './oom-policy-of-a-unit.ts';
import type { RunCommand, } from './run-command.ts';

//region The names and paths of the units

/**
 The folder of this package's unit sources, below the checkout the units describe.
 */
export const UNIT_SOURCE_FOLDER_PARTS: readonly string[] = [
  'package',
  'pi-shared',
  'subagent-driver',
  'systemd',
];

/**
 The service the path unit starts, named as the source file is named.
 */
export const SERVICE_UNIT_NAME = 'pi-plugins-refresh.service';

/**
 The path unit that watches the reflog of `main` and starts the service, named as the source file is named.
 */
export const PATH_UNIT_NAME = 'pi-plugins-refresh.path';

/**
 The command a person types to install both units, which every report that names a step names.
 */
export const INSTALL_COMMAND
  = 'pants --no-pantsd run //:node -- package/pi-shared/subagent-driver/src/install-the-pi-plugins-rebuild-unit.ts --install';

/**
 The folder of an account's own units inside its home, which the units are written into and removed from.
 */
export const UNIT_FOLDER_PARTS: readonly string[] = [
  '.config',
  'systemd',
  'user',
];

/**
 Git's reflog of the branch `main`, below the Git directory every worktree of the checkout shares: the file Git appends one line to at
 every move of the branch, which is what the path unit watches.
 */
export const REFLOG_FILE_PARTS: readonly string[] = [
  'logs',
  'refs',
  'heads',
  'main',
];

/**
 The program the service runs, below the checkout: its source, so a stale built copy can never be what runs there.
 */
export const REBUILD_PROGRAM_PARTS: readonly string[] = [
  'package',
  'pi-shared',
  'subagent-driver',
  'src',
  'refresh-the-built-files-while-main-moves.ts',
];

/**
 The resource caps and the time bound of the service, each sized from what one rebuild of every plugin of this repository measured on
 this machine on 2026-11-30, and explained beside its value in `../README.md`, "The unit that rebuilds them when main moves".

 - `MEMORY_MAX`: a peak of 1.05 GiB, so 3G leaves room for a second pass to start before the first pass's memory is reclaimed.
 - `MEMORY_MAX` again as the swap cap: the pass's whole allowance is twice the value the measurement sized, and a build that ran
   away cannot page this machine out.
 - `OOM_POLICY`: `continue`, so a build the kernel kills is the plugin it was for and the pass goes on with every other plugin.
 - `CPU_QUOTA`: 16.0 CPU seconds in 8.1 s, which is 198% of one processor; 400% is above what this machine's two processors can give,
   so the cap never slows a pass here and only bounds one on a machine with more processors.
 - `TASKS_MAX`: a peak of 334 processes and threads, so 1024 is three times what the measured rebuild used.
 - `TIMEOUT_START`: a pass is bounded inside the code at 120 s per plugin, with the plugins building at once, and the program's own bound
   is 300 s; 360 s lets the program name its bound in the journal before the manager kills the run.
 */
export const SERVICE_LIMITS: Readonly<Record<string, string>> = {
  CPU_QUOTA: '400%',
  MEMORY_MAX: '3G',
  OOM_POLICY: OOM_POLICY_OF_A_UNIT,
  TASKS_MAX: '1024',
  TIMEOUT_START: '360s',
};

/**
 The name of the interpreter the service runs the program with, as the installing `PATH` names it, never resolved through a link: a
 toolchain launcher keeps its name across a toolchain update, where the versioned program behind it does not.
 */
export const INTERPRETER_NAME = 'node';

//endregion

//region Rendering one unit

/**
 Replaces every `@NAME@` placeholder of a unit template.

 @param template - the unit text, with placeholders

 @param values - placeholder name, without the at signs, to the text that replaces it

 @returns the rendered unit

 @throws Error when the at signs do not pair up or a placeholder has no value, so a unit is never installed half rendered

 @example
 ```ts
 renderUnit({ template: 'WorkingDirectory=@REPOSITORY@', values: { REPOSITORY: '/r', }, },); // 'WorkingDirectory=/r'
 ```
 */
export function renderUnit({
  template,
  values,
}: {
  readonly template: string;
  readonly values: Readonly<Record<string, string>>;
},): string {
  /**
   Text between at signs: even positions are plain text, odd positions are placeholder names.
   */
  const pieces = template.split('@',);
  if ((pieces.length % 2) === 0) {
    throw new Error('the unit template has an at sign that does not pair with another',);
  }
  return pieces.map(function substitute(
    piece,
    index,
  ) {
    if ((index % 2) === 0) {
      return piece;
    }
    /**
     What this placeholder stands for.
     */
    const value = values[piece];
    if (value === undefined) {
      throw new Error(`the unit template has a placeholder @${piece}@ with no value`,);
    }
    return value;
  },)
    .join('',);
}

/**
 The folder an account's own units live in, which is the one path `--home` decides.

 `$XDG_CONFIG_HOME` is deliberately not read: a home given on the command line has to name every path the units land in, or a person
 installing into a home of their own would write into the one their environment names.

 @param home - the account's home folder

 @param unitDirectory - the folder named on the command line, when one was

 @returns the folder the units are written into

 @example
 ```ts
 unitFolderOf({ home: '/home/someone', },); // '/home/someone/.config/systemd/user'
 ```
 */
export function unitFolderOf({
  home,
  unitDirectory,
}: {
  readonly home: string;
  readonly unitDirectory?: string;
},): string {
  return unitDirectory ?? join(
    home,
    ...UNIT_FOLDER_PARTS,
  );
}

//endregion

//region What the units are rendered with

/**
 The reflog of `main` of a checkout, read from Git's own answer about where its shared Git directory is.

 @param repository - the main checkout

 @param run - how a command is run

 @returns the reflog's path

 @throws Error when git names no Git directory, naming what git said

 @example
 ```ts
 const reflog = await reflogOf({ repository: '/repo', run, },);
 ```
 */
export async function reflogOf({
  repository,
  run,
}: {
  readonly repository: string;
  readonly run: RunCommand;
},): Promise<string> {
  /**
   What git answered about the Git directory every worktree of the checkout shares.
   */
  const answered = await run({
    command: 'git',
    words: [
      'rev-parse',
      '--git-common-dir',
    ],
    folder: repository,
  },);
  /**
   The directory it named, below the checkout it named it from.
   */
  const named = answered.stdout
    .trim();
  if ((answered.status !== 0) || (named.length === 0)) {
    throw new Error(`could not read where the Git directory of ${repository} is (${answered.stderr
      .trim()
      || 'git said nothing'})`,);
  }
  return join(
    resolve(
      repository,
      named,
    ),
    ...REFLOG_FILE_PARTS,
  );
}

/**
 Refuses a directory that is not the main checkout, since the units name that checkout's absolute path and a worktree's path is removed
 with the worktree.

 @param repository - the checkout named on the command line

 @param run - how a command is run

 @throws Error when the directory is a linked worktree or not a checkout at all

 @example
 ```ts
 await requireMainCheckout({ repository: '/repo', run, },);
 ```
 */
export async function requireMainCheckout({
  repository,
  run,
}: {
  readonly repository: string;
  readonly run: RunCommand;
},): Promise<void> {
  /**
   What git answered about this directory's own Git directory and the one every worktree of the checkout shares.
   */
  const [own, common,] = await Promise.all([
    run({
      command: 'git',
      words: [
        'rev-parse',
        '--absolute-git-dir',
      ],
      folder: repository,
    },),
    run({
      command: 'git',
      words: [
        'rev-parse',
        '--git-common-dir',
      ],
      folder: repository,
    },),
  ],);
  /**
   The Git directory of this checkout.
   */
  const ownDirectory = own.stdout
    .trim();
  /**
   The Git directory every worktree of it shares.
   */
  const commonDirectory = common.stdout
    .trim();
  if ((own.status !== 0) || (common.status !== 0)
    || (ownDirectory.length === 0)
    || (commonDirectory.length === 0)) {
    throw new Error(`${repository} is not a Git checkout (${common.stderr
      .trim()
      || own.stderr
        .trim()
      || 'git said nothing'})`,);
  }
  if (ownDirectory !== resolve(
    repository,
    commonDirectory,
  )) {
    throw new Error(`${repository} is a linked worktree; run this from the main checkout, whose absolute path the units name`,);
  }
}

/**
 What the unit templates are rendered with: the checkout the units name, the account whose home they are written into, the interpreter
 and the program the service runs, and the file it watches.

 @param repository - the main checkout

 @param home - the account's home folder

 @param node - the interpreter's path, as the installing `PATH` names it

 @param reflog - the reflog of `main`

 @returns the value of every placeholder of the two templates

 @example
 ```ts
 const values = valuesOf({ repository: '/r', home: '/h', node: '/usr/bin/node', reflog: '/r/.git/logs/refs/heads/main', },);
 ```
 */
export function valuesOf({
  repository,
  home,
  node,
  reflog,
}: {
  readonly repository: string;
  readonly home: string;
  readonly node: string;
  readonly reflog: string;
},): Readonly<Record<string, string>> {
  return {
    REPOSITORY: repository,
    HOME: home,
    NODE: node,
    PROGRAM: join(
      repository,
      ...REBUILD_PROGRAM_PARTS,
    ),
    REFLOG: reflog,
    ...SERVICE_LIMITS,
  };
}

/**
 The text of both units, rendered for one account and one checkout.

 @param repository - the main checkout the units describe

 @param values - what every placeholder is replaced with

 @returns each unit's name and the text to write

 @throws Error when a template cannot be read or rendered

 @example
 ```ts
 const units = await renderedUnitsOf({ repository: '/repo', values, },);
 ```
 */
export async function renderedUnitsOf({
  repository,
  values,
}: {
  readonly repository: string;
  readonly values: Readonly<Record<string, string>>;
},): Promise<ReadonlyMap<string, string>> {
  /**
   Each unit's name with the text its template is rendered to, the two read and rendered side by side.
   */
  const rendered = await Promise.all([
    SERVICE_UNIT_NAME,
    PATH_UNIT_NAME,
  ].map(async function renderOne(unitName,): Promise<readonly [
    string,
    string
  ]> {
    return [
      unitName,
      renderUnit({
        template: await readFile(
          join(
            repository,
            ...UNIT_SOURCE_FOLDER_PARTS,
            unitName,
          ),
          'utf8',
        ),
        values,
      },),
    ];
  },),);
  return new Map(rendered,);
}

/**
 The path `PATH` names for a program, with no link resolved.

 @param found - what `which` answered for the program

 @returns the path, which is the first line of the answer that holds anything

 @throws Error when the answer holds no path, since the service would then name an interpreter nothing runs

 @example
 ```ts
 pathNamedOnPath({ found: '/repo/.cache/chromapm-bin/node\n', },); // '/repo/.cache/chromapm-bin/node'
 ```
 */
export function pathNamedOnPath({ found, }: { readonly found: string },): string {
  /**
   The first line of the answer that holds anything.
   */
  const first = found.split('\n',)
    .map(function trimmed(line,) {
      return line.trim();
    },)
    .find(function holdsSomething(line,) {
      return line.length > 0;
    },);
  if (first === undefined) {
    throw new Error(`${INTERPRETER_NAME} is not on PATH, so the service would name an interpreter nothing runs`,);
  }
  return first;
}

//endregion
