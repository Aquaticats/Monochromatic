/**
 Tells whether a Pants call builds or tests.

 @module
 */

import { join, } from 'node:path';

import {
  folderOfWord,
  NO_ROOT,
  rootHolding,
} from './heavy-work-paths.ts';
import type { HeavyWorkFiles, } from './heavy-work-types.ts';

//region Constants

/**
 Goals that build or test.
 */
const HEAVY_GOALS: ReadonlySet<string> = new Set([
  'check',
  'package',
  'test',
]);

/**
 Goals whose operand is a target that runs as a task.
 */
const TASK_GOALS: ReadonlySet<string> = new Set([
  'export-codegen',
  'run',
]);

/**
 Parts of a task name that say the task builds or tests.
 */
const HEAVY_NAME_PARTS: readonly string[] = [
  'bench',
  'build',
  'test',
  'verify',
];

/**
 Lint tasks that compile nothing even in a Rust package.
 */
const LIGHT_LINT_PARTS: ReadonlySet<string> = new Set([
  'oxlint',
  'rustfmt',
  'types',
]);

//endregion Constants

//region Pants

/**
 Tells whether one Pants task builds or tests.

 A lint task compiles only in a package that is a Rust crate,
 and the lint of the whole repository lints every crate.

 @param target - target address, such as `//package/x:test.unit`

 @param cwd - folder Pants starts in

 @param files - file system questions

 @returns whether running it compiles or tests

 @example
 ```ts
 await taskIsHeavy({ target: '//package/x:test.unit', cwd: '/repo', files }); // true
 ```
 */
async function taskIsHeavy({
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
    return HEAVY_NAME_PARTS.some(function within(name,) {
      return part.includes(name,);
    },);
  },))
    return true;
  if ((parts[0] !== 'lint') || parts.some(function isLight(part,) {
    return LIGHT_LINT_PARTS.has(part,);
  },))
    return false;
  /**
   Package folder the address names.
   */
  const folder = target.slice(
    0,
    colon,
  );
  if (parts.includes('clippy',) || (folder === '//'))
    return true;
  /**
   Repository an address starting with `//` is relative to.
   */
  const root = await rootHolding({
    folder: cwd,
    marker: 'pants.toml',
    files,
  },);
  if (root === NO_ROOT)
    return false;
  return await files.exists(join(
    folder.startsWith('//',)
      ? join(
        root,
        folder.slice('//'.length,),
      )
      : folderOfWord({
        word: folder,
        cwd,
        home: files.home,
      },),
    'Cargo.toml',
  ),);
}

/**
 Tells whether a `pants` call builds or tests.

 @param args - words after `pants`

 @param cwd - folder it starts in

 @param files - file system questions

 @returns whether any goal or task of the call compiles or tests

 @example
 ```ts
 await pantsBuildsOrTests({ args: ['test', '::'], cwd: '/repo', files }); // true
 ```
 */
async function pantsBuildsOrTests({
  args,
  cwd,
  files,
}: {
  readonly args: readonly string[];
  readonly cwd: string;
  readonly files: HeavyWorkFiles;
},): Promise<boolean> {
  /**
   Words after `--` belong to the task, not to Pants.
   */
  const end = args.indexOf('--',);
  /**
   Pants' own words.
   */
  const own = args.slice(
    0,
    (end === (-1)) ? args.length : end,
  );
  if (own.some(function isHeavyGoal(word,) {
    return HEAVY_GOALS.has(word,);
  },))
    return true;
  /**
   Position of the goal that runs a task.
   */
  const goal = own.findIndex(function runsATask(word,) {
    return TASK_GOALS.has(word,);
  },);
  if (goal === (-1))
    return false;
  /**
   Whether each task named after the goal is heavy.
   */
  const heavy = await Promise.all(own.slice(goal + 1,)
    .map(async function judged(target,) {
      return await taskIsHeavy({
        target,
        cwd,
        files,
      },);
    },),);
  return heavy.includes(true,);
}

//endregion Pants

export { pantsBuildsOrTests, };
