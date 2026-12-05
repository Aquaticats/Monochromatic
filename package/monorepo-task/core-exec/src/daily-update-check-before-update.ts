/**
 The first pass of the daily update's package checks: every package is checked before anything is updated, so a check
 that already fails is known before the update touches anything.

 @module
 */

import { CHECK_PASS_DEADLINE_MS, } from './daily-update-check-bounds.ts';
import { CHECK_KINDS, runChecks, } from './daily-update-check-run.ts';
import { FILE_NOT_THERE, } from './daily-update-file-absence.ts';
import { checksFromTasks, } from './daily-update-package-check-discovery.ts';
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
 const texts = await readExternal({ effects, paths: ['/config/toolchain.lock.json',], },);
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
    },).length} ${kind}`;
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
  /**
   Files outside the repository, as they are before.
   */
  const externalBefore = await readExternal({
    effects,
    paths: groups.flatMap(function outside(group,) {
      return group.externalFiles;
    },),
  },);
  /**
   Every task of every package, as the task listing answers it.
   */
  const tasks = await checkEffects.listTasks();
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
    results: await runChecks({
      effects: checkEffects,
      checks,
      deadlineAt: checkEffects.now() + CHECK_PASS_DEADLINE_MS,
      log: effects.log,
    },),
  };
}
