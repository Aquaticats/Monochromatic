/**
 The Oxlint package check of `.github/workflows/push-checks.yml`: the changed TypeScript files of the check's range
 decide which packages get their Oxlint wrapper run once each.

 The check runs in the quick job after the dependencies are prepared, because the Oxlint wrapper reads the pnpm install.
 It maps every changed TypeScript file to the package folder that holds it, builds each folder's JavaScript output when it
 declares a build task, runs the package's Oxlint wrapper once for each folder that declares an Oxlint task, and judges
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
import {
  NOTHING_FOUND,
  present,
} from './ci-push-checks-types.ts';
import {
  changedTypeScriptFiles as changedTypeScriptFilesOfRange,
  foldersOfRun,
  packagesOfTypeScriptFiles as packagesOfTypeScriptFilesOfRange,
} from './ci-push-checks-oxlint-selection.ts';
import {
  parseOxlintFindings as parseOxlintFindingsOf,
  type OxlintFindings as OxlintFindingsShape,
} from './ci-push-checks-oxlint-findings.ts';
import {
  OXLINT_ROOT_FOLDER,
  rootFolderLabelOf,
  rootLintFilesOf,
} from './ci-push-checks-oxlint-root-files.ts';
import type { OxlintShard, } from './ci-push-checks-oxlint-shards.ts';
import {
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';

export {
  OxlintSelectionError,
  pathsOfListing,
  TYPESCRIPT_PATHSPECS,
} from './ci-push-checks-oxlint-selection.ts';

/**
 Lists the TypeScript files one check's range changes; defined in `ci-push-checks-oxlint-selection.ts`.

 @param request - the range value, the checkout and the Git runner

 @returns each repository-relative TypeScript path

 @example
 ```ts
 await changedTypeScriptFiles({ since: '0123456789abcdef', cwd, run });
 ```
 */
export const changedTypeScriptFiles: typeof changedTypeScriptFilesOfRange = changedTypeScriptFilesOfRange;

/**
 The package folders of a listing of changed TypeScript files; defined in `ci-push-checks-oxlint-selection.ts`.

 @param request - the listed files

 @returns the package folders, ordered and without repeats

 @example
 ```ts
 packagesOfTypeScriptFiles({ files: ['package/a/b/src/index.ts',], });
 ```
 */
export const packagesOfTypeScriptFiles: typeof packagesOfTypeScriptFilesOfRange = packagesOfTypeScriptFilesOfRange;

/**
 The counts one package's Oxlint summary reported; defined in `ci-push-checks-oxlint-findings.ts`.

 @param request - Oxlint's output

 @returns the counts, or nothing when no summary line is present

 @example
 ```ts
 parseOxlintFindings({ output: 'Found 2 warnings and 1 errors.\n' });
 ```
 */
export const parseOxlintFindings: typeof parseOxlintFindingsOf = parseOxlintFindingsOf;

/**
 The warning and error counts one Oxlint run reported, as the built testing seam names them.
 */
export type OxlintFindings = OxlintFindingsShape;

//region Checking the changed packages

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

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
 Runs the Oxlint wrapper once for each changed package that declares an Oxlint task and judges every run.

 @param since - the check chooser's own range value for this check

 @param cwd - the checkout

 @param runGit - what runs `git`

 @param runTask - what runs one package's Oxlint wrapper

 @param hasTask - whether a package folder declares an Oxlint task

 @param hasBuild - whether a package folder's lint needs its own build output

 @param runBuild - what runs one package's build task

 @param dependencyFoldersOf - the workspace packages whose built output a package's lint imports

 @param print - where the step's lines go

 @param printError - where the step's error lines go

 @param prepare - prepares the checkout once, before the first package runs

 @param packages - the plan's package list, `*` for every package, or nothing for the range's changed TypeScript packages

 @param shard - the matrix shard whose packages this run lints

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
  shard = {
    index: 1,
    total: 1,
  },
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
  readonly shard?: OxlintShard;
  readonly onRecord?: (request: { readonly redPackages: readonly string[] }) => Promise<void>;
},): Promise<number> {
  /**
   The package folders this run lints: the check chooser's own list when it gives one, and otherwise the packages of the
   range's changed TypeScript files.
   */
  const folders = await foldersOfRun({
    packages: packages === undefined ? NOTHING_FOUND : present(packages,),
    since,
    cwd,
    runGit,
    shard,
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
  /**
   The folders the plan listed that declare no Oxlint task. The check chooser lists only packages that declare one, and
   the red ones, so each of these was red and stays red.
   */
  const lostTask = (packages === undefined) || (packages.trim() === '*')
    ? []
    : declared.filter(function lacksTaskEntry(entry,): boolean {
      return !entry.declared;
    },)
      .map(function folderOfEntry(entry,): string {
        return entry.folder;
      },);
  if ((lintedPackages.length === 0) && (lostTask.length === 0)) {
    // The check chooser starts this job only for packages to lint, so a listed run with none means the list was lost on
    // the way. Passing it would record that nothing is red.
    if (packages !== undefined) {
      printError('::error::PACKAGES names no package with an Oxlint task for this shard, so nothing would be linted; the plan step writes the list',);
      return 1;
    }
    print('No changed TypeScript package has an Oxlint task',);
    if (onRecord !== undefined) await onRecord({ redPackages: [], },);
    return 0;
  }
  for (const folder of lostTask) {
    printError(`::error::${rootFolderLabelOf(folder,)} is listed and declares no Oxlint task, so it stays red until the task returns or the package leaves the tree`,);
  }
  print(`Linting ${String(lintedPackages.length,)} changed package(s) with Oxlint: ${lintedPackages.join(' ',)}`,);
  await prepare({ cwd, },);
  /**
   Packages the check judges failed, reported after every run.
   */
  const failedPackages: string[] = [...lostTask,];
  /**
   Packages whose build the check could not do on this CI runner, reported as not looked at.
   */
  const notLookedAt: {
    readonly folder: string;
    readonly reason: string
  }[] = [];
  /**
   Build results already seen in this run, so a package built as a dependency is not built again for its own lint.
   */
  const builtAnswers = new Map<string, OxlintProgramAnswer>();
  /**
   The root's own files, read once when the root's folder is selected.
   */
  const rootFiles = lintedPackages.includes(OXLINT_ROOT_FOLDER,) ? await rootLintFilesOf({
    cwd,
    run: runGit,
  },) : [];
  // One package's task runs at a time: the builds and stores it reads are shared by the checkout.
  /* oxlint-disable eslint/no-await-in-loop -- each package task shares the checkout's pnpm store and build outputs, so the runs are ordered. */
  for (const folder of lintedPackages) {
    /**
     The folders to build before this package's lint, dependencies first and the package last when it needs one.
     */
    const buildLayout = folder === OXLINT_ROOT_FOLDER ? [] : await buildFoldersOf({
      folder,
      cwd,
      hasBuild,
      dependencyFoldersOf,
    },);
    /**
     Why this package cannot be linted on this runner, when a needed build cannot run there.
     */
    let unavailableReason = '';
    /**
     Whether a build this package needs cannot run on this runner, or failed.
     */
    let unavailable = false;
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
        unavailable = true;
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
          ? `::error::${folder} failed its build before Oxlint with exit status ${String(built.status,)}`
          : `::error::${folder} failed before Oxlint: ${owner} with exit status ${String(built.status,)}`,);
        if (built.stdout !== '') {
          print(withoutTrailingNewline({ text: built.stdout, },),);
        }
        unavailable = true;
        unavailableReason = '';
        break;
      }
    }
    if (unavailable) {
      if (unavailableReason !== '') {
        notLookedAt.push({
          folder,
          reason: unavailableReason,
        },);
        printError(`::error::${folder} was not looked at: its build cannot run on this CI runner (${unavailableReason}); that is neither a pass nor a finding of the package`,);
      }
      continue;
    }
    if ((folder === OXLINT_ROOT_FOLDER) && (rootFiles.length === 0)) {
      failedPackages.push(folder,);
      printError(`::error::${rootFolderLabelOf(folder,)} found no source file to lint, so the check fails instead of linting the whole tree`,);
      continue;
    }
    /**
     What running this package's task left.
     */
    const answer = await runTask({
      folder,
      cwd,
      ...(folder === OXLINT_ROOT_FOLDER ? { paths: rootFiles, } : {}),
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
      if (folder === OXLINT_ROOT_FOLDER) {
        for (const file of rootFiles) print(`Passed ${file}: 0 warnings and 0 errors`,);
      } else print(`Passed ${folder}: 0 warnings and 0 errors`,);
      continue;
    }
    failedPackages.push(folder,);
    /**
     What this run reported, in words the error line can name.
     */
    const actual = counts.present
      ? `${findingsTextOf({ counts: counts.value, },)} (exit status ${String(answer.status,)})`
      : `exit status ${String(answer.status,)} with no Oxlint summary`;
    printError(answer.stoppedAfterMilliseconds === undefined
      ? `::error::${rootFolderLabelOf(folder,)} failed Oxlint with ${actual}`
      : `::error::${rootFolderLabelOf(folder,)} was stopped in Oxlint after ${
        String(answer.stoppedAfterMilliseconds / MILLISECONDS_PER_SECOND,)
      } s, because its linter had not ended`,);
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
  ].toSorted(function byPath(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },);
  if (onRecord !== undefined) await onRecord({ redPackages, },);
  if ((failedPackages.length > 0)
    || (notLookedAt.length > 0)) return 1;
  return 0;
}

//endregion Checking the changed packages
