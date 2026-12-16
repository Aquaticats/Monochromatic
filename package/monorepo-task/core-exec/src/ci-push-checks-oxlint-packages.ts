/**
 The Oxlint package check of `.github/workflows/push-checks.yml`: the changed TypeScript files of the check's range
 decide which packages get `lint:oxlint` run once each.

 The check runs in the quick job after the dependencies are prepared, because `lint:oxlint` reads the pnpm install. It
 maps every changed TypeScript file to the package folder that holds it, runs the package's own `lint:oxlint` task once
 for each folder that declares one, and judges each run from its exit status and Oxlint's own summary line.

 Packages already red on `main` are listed in `known-red-oxlint-packages.ts` and left out of the failure list, and every
 run says so. A listed package that has become clean fails the check with the words that take it off the list.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { existsSync, } from 'node:fs';
import { delimiter, dirname, join, } from 'node:path';

import {
  KNOWN_RED_OXLINT_PACKAGES,
  KNOWN_RED_OXLINT_PACKAGES_LOCATION,
  knownRedOxlintPackageOf,
} from './known-red-oxlint-packages.ts';
import { folderOfPath, } from './ci-push-checks-paths.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
  WHOLE_TREE_START,
} from './ci-push-checks-types.ts';
import {
  readTextIfPresent,
  runProgram,
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';

//region The paths the check reads and runs

/**
 The path patterns Git matches for TypeScript files.

 Git matches a pathspec holding a wildcard against the whole path, with `*` crossing folder separators, so each of these
 reads its files at any depth.
 */
export const TYPESCRIPT_PATHSPECS: readonly string[] = [
  '*.ts',
  '*.tsx',
  '*.mts',
  '*.cts',
];

/**
 The task declaration lines a package's `mise.toml` carries when it has the Oxlint task.

 Every package task of this repository extends one of the two root templates under one of these spellings.
 */
const OXLINT_TASK_HEADINGS: readonly string[] = [
  '[tasks."lint:oxlint"]',
  '[tasks.lint:oxlint]',
];

//endregion The paths the check reads and runs

//region Reading what Git and the task runner answer

/**
 What one program the check runs answered.
 */
export type OxlintProgramAnswer = {
  /**
   The exit status the program ended with.
   */
  readonly status: number;
  /**
   Standard output the program wrote.
   */
  readonly stdout: string;
};

/**
 Runs one program for the check.

 Injection is how the tests reach the check without Git or a task runner: a stand-in answers instead.
 */
export type OxlintProgramRunner = (request: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
}) => Promise<OxlintProgramAnswer>;

/**
 Runs one package's `lint:oxlint` task.

 @param request - the package folder and the checkout

 @returns the task's status and captured standard output
 */
export type OxlintTaskRunner = (request: {
  readonly folder: string;
  readonly cwd: string;
}) => Promise<OxlintProgramAnswer>;

/**
 Whether one package folder declares the Oxlint task.

 @param folder - repository-relative package directory

 @param cwd - the checkout

 @returns whether the package has `lint:oxlint`

 @example
 ```ts
 await hasOxlintTask({ folder: 'package/named-error/core', cwd: '/checkout' });
 ```
 */
export type OxlintTaskLookup = (request: {
  readonly folder: string;
  readonly cwd: string;
}) => Promise<boolean>;

//endregion Reading what Git and the task runner answer

//region Selecting the packages a range changes

/**
 The paths one NUL-terminated Git listing holds.

 @param text - Git's standard output

 @returns each path, without repeats and without empty entries

 @example
 ```ts
 pathsOfListing({ text: 'a.ts\0b.ts\0' }); // ['a.ts', 'b.ts']
 ```
 */
export function pathsOfListing({ text, }: { readonly text: string; },): readonly string[] {
  /**
   The paths seen so far, in the order Git listed them.
   */
  const seen = new Set<string>();
  for (const path of text.split('\0',)) {
    if (path !== '') seen.add(path,);
  }
  return [...seen,];
}

/**
 Lists the TypeScript files one check's range changes.

 A whole-tree range lists every tracked TypeScript file; any other range diffs its commit against the head.

 @param since - the plan's own range value for this check

 @param cwd - the checkout

 @param run - what runs the `git` the selection reads

 @returns each repository-relative TypeScript path

 @throws {@link OxlintSelectionError} When Git cannot list the paths, because a lint that read nothing is not a lint

 @example
 ```ts
 await changedTypeScriptFiles({ since: '0123456789abcdef', cwd, run });
 ```
 */
export async function changedTypeScriptFiles({
  since,
  cwd,
  run,
}: {
  readonly since: string;
  readonly cwd: string;
  readonly run: OxlintProgramRunner;
},): Promise<readonly string[]> {
  /**
   The Git arguments of the listing this range asks for.
   */
  const args = since === WHOLE_TREE_START
    ? [
      'ls-files',
      '-z',
      '--',
      ...TYPESCRIPT_PATHSPECS,
    ]
    : [
      'diff',
      '--name-only',
      '--no-renames',
      '--diff-filter=ACMRT',
      '-z',
      since,
      'HEAD',
      '--',
      ...TYPESCRIPT_PATHSPECS,
    ];
  /**
   What Git answered.
   */
  const answer = await run({
    file: 'git',
    args,
    cwd,
  },);
  if (answer.status !== 0) {
    throw new OxlintSelectionError(
      `git ${args[0] ?? ''} ended with status ${String(answer.status,)}, so the Oxlint check would have read no package`,
    );
  }
  return pathsOfListing({ text: answer.stdout, },);
}

/**
 The package folders changed TypeScript files belong to, each once and ordered.

 @param files - repository-relative paths of changed TypeScript files

 @returns the package folders, ordered

 @example
 ```ts
 packagesOfTypeScriptFiles({ files: ['package/a/b/src/x.ts',], }); // ['package/a/b']
 ```
 */
export function packagesOfTypeScriptFiles({ files, }: {
  readonly files: readonly string[];
},): readonly string[] {
  /**
   The package folders found so far.
   */
  const packages = new Set<string>();
  for (const file of files) {
    /**
     The package folder that holds this file, when the file is inside one.
     */
    const found = folderOfPath(file,);
    if (found.present) packages.add(found.value,);
  }
  return [...packages,].toSorted(function byPath(left: string, right: string,): number {
    return left.localeCompare(right,);
  },);
}

/**
 Git could not list the changed TypeScript files, so there is nothing to lint and nothing to claim.
 */
export class OxlintSelectionError extends Error {
  /**
   Creates the failure.

   @param message - what was asked and what answered
   */
  public constructor(message: string,) {
    super(message,);
    this.name = 'OxlintSelectionError';
  }
}

//endregion Selecting the packages a range changes

//region Reading one package's Oxlint answer

/**
 The two counts Oxlint prints on its closing summary line.
 */
export type OxlintFindings = {
  /**
   Warnings the summary line reported.
   */
  readonly warnings: number;
  /**
   Errors the summary line reported.
   */
  readonly errors: number;
};

/**
 Reads the last `Found <warnings> warnings and <errors> errors.` line of Oxlint's output.

 @param output - standard output from a `lint:oxlint` task

 @returns the counts, or nothing when no summary line is present

 @example
 ```ts
 parseOxlintFindings({ output: 'Found 2 warnings and 1 errors.\n' }); // { present: true, value: { warnings: 2, errors: 1 } }
 ```
 */
export function parseOxlintFindings({ output, }: { readonly output: string; },): Absence<OxlintFindings> {
  /**
   The summary found last, since a task that wraps another may print more than one.
   */
  let found: Absence<OxlintFindings> = NOTHING_FOUND;
  for (const rawLine of output.split('\n',)) {
    /**
     The line without surrounding whitespace or a carriage return.
     */
    const line = rawLine.trim();
    if ((!line.startsWith('Found ',)) || (!line.endsWith('.'))) continue;
    /**
     Where the warning count ends and the error count begins.
     */
    const separatorAt = line.indexOf(' and ',);
    if (separatorAt === (-1)) continue;
    /**
     The two count texts, each with its singular or plural noun.
     */
    const warningsText = line.slice('Found '.length, separatorAt,);
    const errorsText = line.slice(separatorAt + ' and '.length, -'.'.length,);
    if ((!warningsText.endsWith(' warnings',)) && (!warningsText.endsWith(' warning',))) continue;
    if ((!errorsText.endsWith(' errors',)) && (!errorsText.endsWith(' error',))) continue;
    /**
     The two parsed counts, which are whole numbers only.
     */
    const warnings = Number(warningsText.slice(0, warningsText.lastIndexOf(' ',),),);
    const errors = Number(errorsText.slice(0, errorsText.lastIndexOf(' ',),),);
    if ((!Number.isInteger(warnings,)) || (!Number.isInteger(errors,))
      || (warnings < 0) || (errors < 0)) continue;
    found = present({
      warnings,
      errors,
    },);
  }
  return found;
}

//endregion Reading one package's Oxlint answer

//region The lines every run says about the known-red list

/**
 The lines every run says about the known-red packages it leaves out, or none when the list is empty.

 @returns the list's lines, in order

 @example
 ```ts
 knownRedLines();
 ```
 */
export function knownRedLines(): readonly string[] {
  if (KNOWN_RED_OXLINT_PACKAGES.length === 0) return [];
  return [
    `The Oxlint check leaves out ${String(KNOWN_RED_OXLINT_PACKAGES.length,)} known-red package(s); clean one and remove it from ${KNOWN_RED_OXLINT_PACKAGES_LOCATION}:`,
    ...KNOWN_RED_OXLINT_PACKAGES.map(function lineOf(entry,) {
      return `- ${entry.package}: ${String(entry.warnings,)} warnings and ${String(entry.errors,)} errors`;
    },),
  ];
}

//endregion The lines every run says about the known-red list

//region Checking the changed packages

/**
 What a run prints, which a test replaces to read the lines without a terminal.
 */
export type OxlintCheckPrinter = (line: string,) => void;

/**
 Whether one package's task run is clean: it exited zero and its summary reported no warning and no error.

 @param answer - the task's exit status and standard output

 @returns whether the package is clean

 @example
 ```ts
 const clean = isCleanOxlintRun({ status: 0, stdout: 'Found 0 warnings and 0 errors.\n' });
 ```
 */
export function isCleanOxlintRun({ answer, }: {
  readonly answer: OxlintProgramAnswer;
},): boolean {
  /**
   The counts its output reported, or nothing when no summary line was present.
   */
  const counts = parseOxlintFindings({ output: answer.stdout, },);
  return (answer.status === 0) && counts.present
    && (counts.value.warnings === 0) && (counts.value.errors === 0);
}

/**
 Prepares the checkout before any package is linted, for the Oxlint config build a fresh checkout lacks.

 @param request - the checkout

 @returns nothing
 */
export type OxlintPrepare = (request: {
  readonly cwd: string;
}) => Promise<void>;

/**
 Does nothing, for a caller whose checkout already holds what the linter reads.

 @returns nothing
 */
async function prepareNothing(): Promise<void> {
  // Nothing to prepare.
}

/**
 Runs `lint:oxlint` once for each changed package that declares it and judges every run.

 @param since - the plan's own range value for this check

 @param cwd - the checkout

 @param runGit - what runs `git`

 @param runTask - what runs one package's `lint:oxlint` task

 @param hasTask - whether a package folder declares `lint:oxlint`

 @param print - where the step's lines go

 @param printError - where the step's error lines go

 @param prepare - prepares the checkout once, before the first package runs

 @returns 0 when every changed package outside the known-red list passed and no listed package became clean

 @example
 ```ts
 const status = await oxlintChangedPackages({ since: 'whole-tree', cwd, runGit, runTask, hasTask, print, printError });
 ```
 */
export async function oxlintChangedPackages({
  since,
  cwd,
  runGit = capturedProgram,
  runTask = runOxlintTask,
  hasTask = hasOxlintTask,
  print = say,
  printError = sayOnStandardError,
  prepare = prepareNothing,
}: {
  readonly since: string;
  readonly cwd: string;
  readonly runGit?: OxlintProgramRunner;
  readonly runTask?: OxlintTaskRunner;
  readonly hasTask?: OxlintTaskLookup;
  readonly print?: OxlintCheckPrinter;
  readonly printError?: OxlintCheckPrinter;
  readonly prepare?: OxlintPrepare;
},): Promise<number> {
  for (const line of knownRedLines()) print(line,);
  /**
   The changed TypeScript files of the range.
   */
  const files = await changedTypeScriptFiles({
    since,
    cwd,
    run: runGit,
  },);
  /**
   Every package that holds one of those files and declares the Oxlint task.
   */
  const packages: string[] = [];
  for (const folder of packagesOfTypeScriptFiles({ files, },)) {
    if (await hasTask({
      folder,
      cwd,
    },)) packages.push(folder,);
  }
  if (packages.length === 0) {
    print('No changed TypeScript package has a lint:oxlint task',);
    return 0;
  }
  print(`Linting ${String(packages.length,)} changed package(s) with Oxlint: ${packages.join(' ',)}`,);
  await prepare({ cwd, },);
  /**
   Whether any package the check judges failed or a listed package became clean.
   */
  let failed = false;
  /**
   Listed packages that have become clean, reported together after every run.
   */
  const cleanListed: string[] = [];
  // One package's task runs at a time: the builds and stores it reads are shared by the checkout.
  /* oxlint-disable eslint/no-await-in-loop -- each package task shares the checkout's pnpm store and build outputs, so the runs are ordered. */
  for (const folder of packages) {
    /**
     The package's known-red entry, or `undefined` when it is not listed.
     */
    const listed = knownRedOxlintPackageOf(folder,);
    /**
     What running this package's task left.
     */
    const answer = await runTask({
      folder,
      cwd,
    },);
    /**
     The counts Oxlint's summary line reported, or nothing when it printed none.
     */
    const counts = parseOxlintFindings({ output: answer.stdout, },);
    /**
     Whether this run is clean.
     */
    const clean = isCleanOxlintRun({ answer, },);
    if (listed !== undefined) {
      if (clean) {
        cleanListed.push(folder,);
        continue;
      }
      /**
       What the run actually reported, in words the line can name.
       */
      const actual = counts.present
        ? `${String(counts.value.warnings,)} warnings and ${String(counts.value.errors,)} errors`
        : `exit status ${String(answer.status,)} with no Oxlint summary`;
      print(`Left out ${folder}: ${actual}; listed with ${String(listed.warnings,)} warnings and ${String(listed.errors,)} errors`,);
      continue;
    }
    if (clean) {
      print(`Passed ${folder}: 0 warnings and 0 errors`,);
      continue;
    }
    failed = true;
    /**
     What this run reported, in words the error line can name.
     */
    const actual = counts.present
      ? `${String(counts.value.warnings,)} warnings and ${String(counts.value.errors,)} errors (exit status ${String(answer.status,)})`
      : `exit status ${String(answer.status,)} with no Oxlint summary`;
    printError(`::error::${folder} failed lint:oxlint with ${actual}`,);
    if (answer.stdout !== '') {
      print(answer.stdout.endsWith('\n',) ? answer.stdout.slice(0, -1) : answer.stdout,);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  for (const folder of cleanListed) {
    failed = true;
    printError(
      `::error::${folder} is on the known-red Oxlint list but lint:oxlint now reports 0 warnings and 0 errors; remove it from ${KNOWN_RED_OXLINT_PACKAGES_LOCATION}`,
    );
  }
  return failed ? 1 : 0;
}

/**
 Runs one program with its standard output kept.

 @param request - the program, its arguments and the checkout

 @returns its status and standard output

 @example
 ```ts
 await capturedProgram({ file: 'git', args: ['ls-files'], cwd });
 ```
 */
async function capturedProgram(request: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
},): Promise<OxlintProgramAnswer> {
  /**
   What the program left.
   */
  const outcome = await runProgram({
    ...request,
    captureStdout: true,
  },);
  return {
    status: outcome.status,
    stdout: outcome.stdout,
  };
}

/**
 Runs one package's `lint:oxlint` task through the `task-run` the workflow's setup put on `PATH`.

 @param request - the package folder and the checkout

 @returns the task's status and captured standard output

 @example
 ```ts
 await runOxlintTask({ folder: 'package/named-error/core', cwd: process.cwd() });
 ```
 */
async function runOxlintTask({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
}): Promise<OxlintProgramAnswer> {
  /**
   The package folder the wrapper's working directory is.
   */
  const packageFolder = join(
    cwd,
    folder,
  );
  /**
   The built wrapper when this checkout has it, otherwise the TypeScript source the runner's Node strips.
   */
  const built = join(
    cwd,
    'package',
    'monorepo-task',
    'core-exec',
    'dist',
    'final',
    'node',
    'oxlint-wrapper.mjs',
  );
  const source = join(
    cwd,
    'package',
    'monorepo-task',
    'core-exec',
    'src',
    'oxlint-wrapper.ts',
  );
  /**
   The wrapper entry this checkout runs.
   */
  const entry = existsSync(built,) ? built : source;
  /**
   The child, whose standard error passes through and whose standard output is captured for the summary.
   */
  const child = spawn(
    process.execPath,
    [entry,],
    {
      cwd: packageFolder,
      env: {
        ...process.env,
        PATH: pathWithPackageBins({
          root: cwd,
          cwd: packageFolder,
        },),
      },
      stdio: [
        'ignore',
        'pipe',
        'inherit',
      ],
    },
  );
  /**
   Standard output collected as it arrives.
   */
  const pieces: string[] = [];
  child.stdout
    .setEncoding('utf8',)
    .on(
      'data',
      function collect(chunk: string,) {
        pieces.push(chunk,);
      },
    );
  /**
   How the child ended, whose status a signal replaces with 1.
   */
  const [code,] = await once(
    child,
    'close',
  );
  return {
    status: (typeof code) === 'number' ? code : 1,
    stdout: pieces.join('',),
  };
}

/**
 The `PATH` one package's tools are found through: every `node_modules/.bin` from the package folder up to the root,
 then the inherited `PATH`.

 @param request - the checkout root and the package folder

 @returns the `PATH` value

 @example
 ```ts
 pathWithPackageBins({ root: '/repo', cwd: '/repo/package/a/b' });
 ```
 */
function pathWithPackageBins({
  root,
  cwd,
}: {
  readonly root: string;
  readonly cwd: string;
}): string {
  /**
   The bin folders found so far.
   */
  const directories: string[] = [];
  for (let directory = cwd; ;) {
    directories.push(join(
      directory,
      'node_modules',
      '.bin',
    ),);
    if (directory === root) break;
    /**
     The parent directory, which ends the walk at the filesystem root.
     */
    const parent = dirname(directory,);
    if (parent === directory) break;
    directory = parent;
  }
  directories.push(process.env['PATH'] ?? '',);
  return directories.join(delimiter,);
}

/**
 Whether one package folder's `mise.toml` declares the Oxlint task.

 @param request - the package folder and the checkout

 @returns whether the package has `lint:oxlint`

 @example
 ```ts
 await hasOxlintTask({ folder: 'package/named-error/core', cwd: process.cwd() });
 ```
 */
async function hasOxlintTask({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
}): Promise<boolean> {
  /**
   The package's task declarations, empty when it has no `mise.toml`.
   */
  const text = await readTextIfPresent(join(
    cwd,
    folder,
    'mise.toml',
  ),);
  for (const rawLine of text.split('\n',)) {
    if (OXLINT_TASK_HEADINGS.includes(rawLine.trim(),)) return true;
  }
  return false;
}

//endregion Checking the changed packages
