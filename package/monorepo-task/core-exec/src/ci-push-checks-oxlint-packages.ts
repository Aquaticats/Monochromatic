/**
 The Oxlint package check of `.github/workflows/push-checks.yml`: the changed TypeScript files of the check's range
 decide which packages get `lint:oxlint` run once each.

 The check runs in the quick job after the dependencies are prepared, because `lint:oxlint` reads the pnpm install. It
 maps every changed TypeScript file to the package folder that holds it, builds each folder's JavaScript output when it
 declares a build task, runs the package's own `lint:oxlint` task once for each folder that declares one, and judges
 each run from its exit status and Oxlint's own summary line.

 Every package that is red at the end of a run is named in the failure list and carried in the state token the record
 step takes, so the next push looks at it again even when it changed nothing.

 @module
 */

import {
  buildDependencyFolders,
  capturedProgram,
  hasBuildTask,
  hasOxlintTask,
  runBuildTask,
  runOxlintTask,
  type OxlintProgramAnswer,
  type OxlintProgramRunner,
  type OxlintTaskLookup,
  type OxlintTaskRunner,
} from './ci-push-checks-oxlint-program.ts';
import { folderOfPath, } from './ci-push-checks-paths.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
  WHOLE_TREE_START,
} from './ci-push-checks-types.ts';
import {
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

//endregion The paths the check reads and runs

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
  return [...packages,].toSorted(function byPath(
    left: string,
    right: string,
  ): number {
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
     The warning count text, with its singular or plural noun.
     */
    const warningsText = line.slice(
      'Found '.length,
      separatorAt,
    );
    /**
     The error count text, with its singular or plural noun.
     */
    const errorsText = line.slice(
      separatorAt + ' and '.length,
      -'.'.length,
    );
    if ((!warningsText.endsWith(' warnings',)) && (!warningsText.endsWith(' warning',))) continue;
    if ((!errorsText.endsWith(' errors',)) && (!errorsText.endsWith(' error',))) continue;
    /**
     The parsed warning count.
     */
    const warnings = Number(warningsText.slice(
      0,
      warningsText.lastIndexOf(' ',),
    ),);
    /**
     The parsed error count.
     */
    const errors = Number(errorsText.slice(
      0,
      errorsText.lastIndexOf(' ',),
    ),);
    if ((!Number.isInteger(warnings,))
      || (!Number.isInteger(errors,))
      || (warnings < 0)
      || (errors < 0)) continue;
    found = present({
      warnings,
      errors,
    },);
  }
  return found;
}

//endregion Reading one package's Oxlint answer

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
  if (!counts.present) return false;
  /**
   The warning and error counts the summary reported.
   */
  const {
    warnings,
    errors,
  } = counts.value;
  return (answer.status === 0)
    && (warnings === 0)
    && (errors === 0);
}

/**
 The warning and error counts in the words the check's lines use.

 @param counts - the counts the Oxlint summary reported

 @returns the counts as text

 @example
 ```ts
 findingsTextOf({ counts: { warnings: 2, errors: 1 } }); // '2 warnings and 1 errors'
 ```
 */
function findingsTextOf({ counts, }: { readonly counts: OxlintFindings; },): string {
  return `${String(counts.warnings,)} warnings and ${String(counts.errors,)} errors`;
}

/**
 One printed output without one trailing newline.

 @param text - the output text

 @returns the text without a final newline

 @example
 ```ts
 withoutTrailingNewline({ text: 'a\n' }); // 'a'
 ```
 */
function withoutTrailingNewline({ text, }: { readonly text: string; },): string {
  if (!text.endsWith('\n',)) return text;
  return text.slice(
    0,
    -1,
  );
}

/**
 Prepares the checkout before any package is linted, for the Oxlint config build a fresh checkout lacks.

 @param request - the checkout
 */
export type OxlintPrepare = (request: {
  readonly cwd: string;
}) => Promise<void>;

/**
 Does nothing, for a caller whose checkout already holds what the linter reads.
 */
async function prepareNothing(): Promise<void> {
  // Nothing to prepare.
}

/**
 The folders whose builds a package's lint needs before it runs, dependencies first and the package last.

 A package whose own lint imports no built output and no dependency's built output gets an empty plan, so no build runs
 for it.

 @param folder - repository-relative package folder

 @param cwd - the checkout root

 @param hasBuild - whether a folder's own lint imports its built output or generated source

 @param dependencyFoldersOf - workspace folders whose built output the package imports

 @returns the folders to build, in order

 @example
 ```ts
 const layout = await buildFoldersOf({ folder: 'package/a/b', cwd, hasBuild, dependencyFoldersOf });
 ```
 */
async function buildFoldersOf({
  folder,
  cwd,
  hasBuild,
  dependencyFoldersOf,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly hasBuild: OxlintTaskLookup;
  readonly dependencyFoldersOf: (request: {
    readonly folder: string;
    readonly cwd: string;
  }) => Promise<readonly string[]>;
},): Promise<readonly string[]> {
  /**
   Whether the changed package's own lint imports built output or generated source.
   */
  const ownNeedsBuild = await hasBuild({
    folder,
    cwd,
  },);
  /**
   Workspace dependencies whose built output the package's lint imports.
   */
  const dependencyFolders = await dependencyFoldersOf({
    folder,
    cwd,
  },);
  /**
   Every folder to build, dependencies before the package.
   */
  const layout = [
    ...dependencyFolders.filter(function notSelf(candidate,) {
      return candidate !== folder;
    },),
    ...(ownNeedsBuild ? [folder,] : []),
  ];
  return [...new Set(layout,),];
}

/**
 The package folders one run lints: the plan's own list when it gives one, and otherwise the packages of the range's
 changed TypeScript files.

 @param packages - the plan's package list, `*` for every package, or nothing to read the range

 @param since - the plan's range value, read only when no package list was given

 @param cwd - the checkout

 @param runGit - what runs `git` for the range's file listing

 @returns the package folders, ordered and without repeats

 @example
 ```ts
 await foldersOfRun({ packages: 'package/a/core', since: 'whole-tree', cwd, runGit });
 ```
 */
async function foldersOfRun({
  packages,
  since,
  cwd,
  runGit,
}: {
  readonly packages: Absence<string>;
  readonly since: string;
  readonly cwd: string;
  readonly runGit: OxlintProgramRunner;
},): Promise<readonly string[]> {
  if (packages.present && (packages.value.trim() !== '*')) {
    /**
     The plan's folders, split on whitespace and kept once each.
     */
    const listed = packages.value.split(' ',)
      .filter(function hasText(folder: string,): boolean {
        return folder !== '';
      },);
    return [...new Set(listed,),].toSorted(function byPath(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },);
  }
  /**
   The changed TypeScript files of the range, or every tracked TypeScript file when the plan selected every package.
   */
  const files = await changedTypeScriptFiles({
    since: packages.present ? WHOLE_TREE_START : since,
    cwd,
    run: runGit,
  },);
  return packagesOfTypeScriptFiles({ files, },);
}

/**
 Runs `lint:oxlint` once for each changed package that declares it and judges every run.

 @param since - the plan's own range value for this check

 @param cwd - the checkout

 @param runGit - what runs `git`

 @param runTask - what runs one package's `lint:oxlint` task

 @param hasTask - whether a package folder declares `lint:oxlint`

 @param hasBuild - whether a package folder's lint needs its own build output

 @param runBuild - what runs one package's build task

 @param dependencyFoldersOf - the workspace packages whose built output a package's lint imports

 @param print - where the step's lines go

 @param printError - where the step's error lines go

 @param prepare - prepares the checkout once, before the first package runs

 @param packages - the plan's package list, `*` for every package, or nothing for the range's changed TypeScript packages

 @param onRecord - receives the packages that are red after this run

 @returns 0 when every selected package passed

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
  hasBuild = hasBuildTask,
  runBuild = runBuildTask,
  dependencyFoldersOf = buildDependencyFolders,
  print = say,
  printError = sayOnStandardError,
  prepare = prepareNothing,
  packages,
  onRecord,
}: {
  readonly since: string;
  readonly cwd: string;
  readonly runGit?: OxlintProgramRunner;
  readonly runTask?: OxlintTaskRunner;
  readonly hasTask?: OxlintTaskLookup;
  readonly hasBuild?: OxlintTaskLookup;
  readonly runBuild?: OxlintTaskRunner;
  readonly dependencyFoldersOf?: (request: {
    readonly folder: string;
    readonly cwd: string;
  }) => Promise<readonly string[]>;
  readonly print?: OxlintCheckPrinter;
  readonly printError?: OxlintCheckPrinter;
  readonly prepare?: OxlintPrepare;
  readonly packages?: string;
  readonly onRecord?: (request: { readonly redPackages: readonly string[] }) => Promise<void>;
},): Promise<number> {
  /**
   The package folders this run lints: the plan's own list when it gives one, and otherwise the packages of the range's
   changed TypeScript files.
   */
  const folders = await foldersOfRun({
    packages: packages === undefined ? NOTHING_FOUND : present(packages,),
    since,
    cwd,
    runGit,
  },);
  /**
   Which of those folders declare the Oxlint task.
   */
  const declared = await Promise.all(folders.map(async function declaresTask(folder: string,): Promise<{
    readonly folder: string;
    readonly declared: boolean;
  }> {
    return {
      folder,
      declared: await hasTask({
        folder,
        cwd,
      },),
    };
  },));
  /**
   Every package that holds one of those files and declares the Oxlint task.
   */
  const lintedPackages = declared
    .filter(function hasTaskEntry(entry,): boolean {
      return entry.declared;
    },)
    .map(function folderOfEntry(entry,): string {
      return entry.folder;
    },);
  if (lintedPackages.length === 0) {
    print('No changed TypeScript package has a lint:oxlint task',);
    if (onRecord !== undefined) await onRecord({ redPackages: [], },);
    return 0;
  }
  print(`Linting ${String(lintedPackages.length,)} changed package(s) with Oxlint: ${lintedPackages.join(' ',)}`,);
  await prepare({ cwd, },);
  /**
   Packages the check judges failed, reported after every run.
   */
  const failedPackages: string[] = [];
  /**
   Packages whose build the check could not do on this mise-free runner, reported as not looked at.
   */
  const notLookedAt: {
    readonly folder: string;
    readonly reason: string
  }[] = [];
  /**
   Build results already seen in this run, so a package built as a dependency is not built again for its own lint.
   */
  const builtAnswers = new Map<string, OxlintProgramAnswer>();
  // One package's task runs at a time: the builds and stores it reads are shared by the checkout.
  /* oxlint-disable eslint/no-await-in-loop -- each package task shares the checkout's pnpm store and build outputs, so the runs are ordered. */
  for (const folder of lintedPackages) {
    /**
     The folders to build before this package's lint, dependencies first and the package last when it needs one.
     */
    const buildLayout = await buildFoldersOf({
      folder,
      cwd,
      hasBuild,
      dependencyFoldersOf,
    },);
    /**
     Why this package cannot be linted on this runner, when a needed build cannot run there.
     */
    let unavailableReason: string | undefined;
    for (const buildFolder of buildLayout) {
      /**
       What building this folder left, reused when an earlier package needed the same build.
       */
      let built = builtAnswers.get(buildFolder,);
      if (built === undefined) {
        built = await runBuild({
          folder: buildFolder,
          cwd,
        },);
        builtAnswers.set(
          buildFolder,
          built,
        );
      }
      if (built.unavailable !== undefined) {
        unavailableReason = buildFolder === folder
          ? built.unavailable
          : `its imported dependency ${buildFolder} needs a build and ${built.unavailable}`;
        break;
      }
      if (built.status !== 0) {
        failedPackages.push(folder,);
        /**
         The build that failed, named when it is an imported dependency rather than the package.
         */
        const owner = buildFolder === folder ? '' : `its imported dependency ${buildFolder} failed its build`;
        printError(buildFolder === folder
          ? `::error::${folder} failed its build before lint:oxlint with exit status ${String(built.status,)}`
          : `::error::${folder} failed before lint:oxlint: ${owner} with exit status ${String(built.status,)}`,);
        if (built.stdout !== '') {
          print(withoutTrailingNewline({ text: built.stdout, },),);
        }
        unavailableReason = '';
        break;
      }
    }
    if (unavailableReason !== undefined) {
      if (unavailableReason !== '') {
        notLookedAt.push({
          folder,
          reason: unavailableReason,
        },);
        printError(`::error::${folder} was not looked at: its build cannot run on this mise-free runner (${unavailableReason}); that is neither a pass nor a finding of the package`,);
      }
      continue;
    }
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
    if (clean) {
      print(`Passed ${folder}: 0 warnings and 0 errors`,);
      continue;
    }
    failedPackages.push(folder,);
    /**
     What this run reported, in words the error line can name.
     */
    const actual = counts.present
      ? `${findingsTextOf({ counts: counts.value, },)} (exit status ${String(answer.status,)})`
      : `exit status ${String(answer.status,)} with no Oxlint summary`;
    printError(`::error::${folder} failed lint:oxlint with ${actual}`,);
    if (answer.stdout !== '') {
      print(withoutTrailingNewline({ text: answer.stdout, },),);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  /**
   The packages that are red after this run: every selected package that failed, could not build, or was not looked at,
   and no package that passed or was left out as known red. The record carries this list so the next push looks at them
   again even when it changes nothing in them.
   */
  const redPackages = [
    ...new Set([
      ...failedPackages,
      ...notLookedAt.map(function folderOfEntry(entry,): string {
        return entry.folder;
      },),
    ],),
  ].toSorted(function byPath(left: string, right: string,): number {
    return left.localeCompare(right,);
  },);
  if (onRecord !== undefined) await onRecord({ redPackages, },);
  if ((failedPackages.length > 0)
    || (notLookedAt.length > 0)) return 1;
  return 0;
}

//endregion Checking the changed packages
