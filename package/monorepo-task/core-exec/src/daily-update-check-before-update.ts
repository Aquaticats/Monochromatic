/**
 The first pass of the daily update's package checks: every package is checked before anything is updated, so a check
 that already fails is known before the update touches anything.

 @module
 */

import { join, } from 'node:path';

import { LOCK_FILE_NAME, } from './chromapm-lock-read.ts';
import { CHECK_PASS_DEADLINE_MS, } from './daily-update-check-bounds.ts';
import { checkToolchainOverlay, } from './daily-update-check-toolchain.ts';
import {
  CHECK_KINDS,
  runChecks,
} from './daily-update-check-run.ts';
import { FILE_NOT_THERE, } from './daily-update-file-absence.ts';
import { PNPM_LOCK_FILE, } from './daily-update-lock-moves.ts';
import {
  checksFromTasks,
  OXLINT_TASK,
  packageDirectoriesWithTask,
  UNIT_TEST_TASK,
} from './daily-update-package-check-discovery.ts';
import { checksWithBuilds, } from './daily-update-package-built-file.ts';
import type {
  BeforeUpdate,
  CheckEffects,
  PackageCheck,
} from './daily-update-package-check-types.ts';
import type { UpdateGroup, } from './daily-update-plan.ts';
import type { DailyUpdateEffects, } from './daily-update-run-types.ts';

/**
 A file outside the repository with its text.
 */
type ExternalFile = {
  /**
   Absolute path.
   */
  readonly path: string;
  /**
   Text, empty when the file could not be read.
   */
  readonly text: string;
};

/**
 Reads the text of files outside the repository; a file that is not there counts as empty, and so does one that exists
 and cannot be read.

 @param effects - the outside world

 @param paths - absolute paths

 @returns path to text

 @example
 ```ts
 const texts = await readExternal({ effects, paths: ['/config/chromapm.lock.json',], },);
 ```
 */
export async function readExternal({
  effects,
  paths,
}: {
  readonly effects: DailyUpdateEffects;
  readonly paths: readonly string[];
},): Promise<ReadonlyMap<string, string>> {
  // Reading one file does not depend on reading another, so the files are read side by side.
  /**
   Each file with its text.
   */
  const entries = await Promise.all(paths.map(async function readOne(path,): Promise<ExternalFile> {
    try {
      /**
       The file's text, or that nothing is at the path.
       */
      const text = await effects.readText(path,);
      if (text === FILE_NOT_THERE) {
        effects.log(`a file outside the repository is not there, so it counts as empty: ${path}`,);
        return {
          path,
          text: '',
        };
      }
      return {
        path,
        text,
      };
    }
    catch (error) {
      effects.log(
        `a file outside the repository could not be read, so it counts as empty: ${path}: ${String(error,)}`,
      );
      return {
        path,
        text: '',
      };
    }
  },),);
  return new Map(entries.map(function keyed({
    path,
    text,
  },) {
    return [
      path,
      text,
    ] as const;
  },),);
}

/**
 Text of one repository file, empty when it is not there or cannot be read.

 @param effects - the outside world

 @param path - repository-relative path

 @returns the file's text, or the empty string

 @example
 ```ts
 const lock = await repositoryFileText({ effects, path: 'pnpm-lock.yaml', },);
 ```
 */
export async function repositoryFileText({
  effects,
  path,
}: {
  readonly effects: DailyUpdateEffects;
  readonly path: string;
},): Promise<string> {
  try {
    /**
     The file's text, or that nothing is at the path.
     */
    const text = await effects.readText(join(
      effects.repository,
      path,
    ),);
    if (text === FILE_NOT_THERE) {
      effects.log(`a repository file is not there, so it counts as empty: ${path}`,);
      return '';
    }
    return text;
  }
  catch (error) {
    effects.log(`a repository file could not be read, so it counts as empty: ${path}: ${String(error,)}`,);
    return '';
  }
}

/**
 The toolchain environment every check of a pass runs with, read from `chromapm.lock.json` as it stands at the pass.

 @param effects - the outside world of the update

 @returns the `RUSTUP_TOOLCHAIN` overlay the lock names, or an empty overlay when it names no usable Rust row

 @example
 ```ts
 const environment = await passToolchainEnvironment({ effects, },);
 ```
 */
export async function passToolchainEnvironment({ effects, }: {
  readonly effects: DailyUpdateEffects;
},): Promise<Readonly<Record<string, string>>> {
  /**
   The lock as the repository has it now.
   */
  const lockText = await repositoryFileText({
    effects,
    path: LOCK_FILE_NAME,
  },);
  return checkToolchainOverlay({
    lockText,
    log: effects.log,
  },);
}

/**
 How many checks of each kind a pass found, as `46 rust and 219 typescript`, so the journal shows which kind each
 check was given.

 @param checks - the checks of one pass

 @returns the counts, in the order of {@link CHECK_KINDS}

 @example
 ```ts
 const counts = kindCounts(checks,); // '46 rust and 219 typescript'
 ```
 */
function kindCounts(checks: readonly PackageCheck[],): string {
  return CHECK_KINDS.map(function countOf(kind,) {
    return `${checks.filter(function isKind(check,) {
      return check.kind === kind;
    },)
      .length} ${kind}`;
  },)
    .join(' and ',);
}

/**
 Checks every package before the update.

 @param effects - the outside world of the update

 @param checkEffects - the outside world of the checks

 @param groups - the update's groups, whose outside files are read

 @returns what is needed after the update

 @example
 ```ts
 const before = await checkBeforeUpdate({ effects, checkEffects, groups, },);
 ```
 */
export async function checkBeforeUpdate({
  effects,
  checkEffects,
  groups,
}: {
  readonly effects: DailyUpdateEffects;
  readonly checkEffects: CheckEffects;
  readonly groups: readonly UpdateGroup[];
},): Promise<BeforeUpdate> {
  /**
   Commit the repository is at before the update.
   */
  const headBefore = await effects.headCommit();
  // The outside files and the pnpm lock do not depend on each other, so they are read side by side.
  /**
   Files outside the repository, as they are before, and the pnpm lock before the update.
   */
  const [externalBefore, pnpmLockBefore, checkEnvironment,] = await Promise.all([
    readExternal({
      effects,
      paths: groups.flatMap(function outside(group,) {
        return group.externalFiles;
      },),
    },),
    repositoryFileText({
      effects,
      path: PNPM_LOCK_FILE,
    },),
    passToolchainEnvironment({ effects, }),
  ],);
  /**
   Every task of every package, as the task listing answers it.
   */
  const tasks = await checkEffects.listTasks();
  /**
   Packages whose task listing declares a unit test suite, read after the update for forks with a moved original.
   */
  const unitTestPackages = packageDirectoriesWithTask({
    tasks,
    task: UNIT_TEST_TASK,
  },);
  /**
   Packages whose task listing declares `lint:oxlint`, run after the update when the linter moves.
   */
  const oxlintPackages = packageDirectoriesWithTask({
    tasks,
    task: OXLINT_TASK,
  },);
  /**
   Checks of every package, each with the build that runs before it when its package's check reads a built file.
   */
  const checks = await checksWithBuilds({
    checks: checksFromTasks({ tasks, },),
    tasks,
    checkEffects,
  },);
  effects.log(`checking ${checks.length} package checks before the update: ${kindCounts(checks,)}`,);
  return {
    headBefore,
    externalBefore,
    checks,
    unitTestPackages,
    oxlintPackages,
    pnpmLockBefore,
    results: await runChecks({
      effects: checkEffects,
      checks,
      environment: checkEnvironment,
      deadlineAt: checkEffects.now() + CHECK_PASS_DEADLINE_MS,
      log: effects.log,
    },),
  };
}
