/**
 The expectations a check names what it ran, and the counts they parse.
 */

import { glob, } from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';
import {
  checkoutMarkerName,
  type PathKind,
  pathKindOf,
} from './native-gate-paths.ts';

/**
 The files a run of a package's unit tests must report on, which is the pattern the harness discovers with.
 */
export const unitTestFilePattern = '**/*.unit.test.ts';

/**
 Part of a path whose files the harness never runs.
 */
const nodeModulesPart = 'node_modules';

/**
 Part of a file name that marks a test the harness runs only when it is given `--all`, which this check never passes.
 */
const expensiveTestNamePart = '.expensive.';

/**
 The name of the task that runs a package's unit tests.
 */
const unitTestTaskName = 'test.unit';

/**
 The name of the task that type-checks a package.
 */
const typeCheckTaskName = 'lint.types';

/**
 The words a suite line opens with: the console sink's `info` level, then the stamp's own bracket.
 */
const suiteLineOpens = '[info] [';

/**
 The stamp's closing bracket and the space that opens the record's message.
 */
const stampCloses = '] ';

/**
 The tag the harness wraps a suite's pass in, which stands first in that suite's message.
 */
const passTag = ' [PASS] ';

/**
 What a check's own output says it ran, and whether the run counts as passed.

 An empty line list is the answer for a check this module has nothing to add about, which is every check but a package's
 `test.unit` and its `lint.types`.
 */
export type RanLines = {
  /**
   The lines the check prints under its status.
   */
  readonly lines: readonly string[];
  /**
   Whether the output cannot say what the check ran, which makes the run one that does not count as passed.
   */
  readonly refused: boolean;
};

/**
 A package's own unit tests, which must report on every unit test file that package holds.
 */
type PackageUnitTestsRan = {
  /**
   Marks the unit tests of one package.
   */
  readonly kind: 'packageUnitTests';
  /**
   The package's directory, which the harness's pattern is read below.
   */
  readonly packageDirectory: string;
};

/**
 A `test.unit` task that names no package, whose file count this module cannot derive.
 */
type UnitTestsOfNoPackageRan = {
  /**
   Marks a unit test run of no one package.
   */
  readonly kind: 'unitTestsOfNoPackage';
};

/**
 A type check, whose tool reports no count of the files it checked in this run.
 */
type TypeCheckRan = {
  /**
   Marks a type check.
   */
  readonly kind: 'typeCheck';
};

/**
 A `test.unit` task whose path no folder at or above the folder the checks ran in holds.
 */
type PackageNotFoundRan = {
  /**
   Marks a unit test run whose package could not be found.
   */
  readonly kind: 'packageNotFound';
  /**
   The path the task named, which no folder held.
   */
  readonly path: string;
};

/**
 A check whose status alone is all its output can say.
 */
type UnstatedRan = {
  /**
   Marks a check this module adds nothing about.
   */
  readonly kind: 'unstated';
};

/**
 What one check's output has to say, read from the task's own name.

 The task names the package whose files it runs, so the count a unit test run is held against belongs to that package and
 never to a number written down here.
 */
type RanExpectation =
  | PackageUnitTestsRan
    | UnitTestsOfNoPackageRan
    | PackageNotFoundRan
    | TypeCheckRan
    | UnstatedRan;

/**
 One task name's path and task name, split where mise writes the colon.

 @param task - the task as the command line named it

 @returns the path inside the checkout, empty for the repository's own tasks, and the task name

 @example
 ```ts
 taskPartsOf({ task: '//package/a:test.unit' });
 ```
 */
function taskPartsOf({ task }: { readonly task: string; }): {
  readonly path: string;
  readonly name: string;
} {
  /**
   The words that open a path inside the checkout.
   */
  const checkoutPrefix = '//';
  if (!task.startsWith(checkoutPrefix))
    return {
      path: '',
      name: task,
    };
  /**
   Where the path ends and the task name begins.
   */
  const separator = task.indexOf(
    ':',
    checkoutPrefix.length,
  );
  if ((separator === (-1)))
    return {
      path: task.slice(checkoutPrefix.length,),
      name: '',
    };
  return {
    path: task.slice(
      checkoutPrefix.length,
      separator,
    ),
    name: task.slice(separator + 1,),
  };
}

/**
 The folder a task's path names, looked for in the folder the checks ran in and every folder above it up to the checkout.

 `mise` gives a package's own task the package's folder as its working directory, so the folder the checks ran in is often
 the package itself and the task's path is only found above it; a run started at a checkout's root finds it there. The
 nearest folder wins, and the search stops at the first folder that is a checkout's own, so a run never counts the files of
 a package that lies outside the checkout it works in.

 @param path - the path the task named inside a checkout

 @param from - the folder the checks ran in

 @returns the root the path was found below, or that no folder from there up to the filesystem's root holds it

 @example
 ```ts
 await folderHoldingPath({ path: 'package/a', from: '/repo/package/a' });
 ```
 */
async function folderHoldingPath({
  path,
  from,
}: {
  readonly path: string;
  readonly from: string;
},): Promise<{
  readonly kind: 'found';
  readonly root: string;
} | {
  readonly kind: 'missing';
}> {
  /**
   The folder the search starts at and every folder above it, up to the filesystem's root.
   */
  const folders: string[] = [];
  for (let folder = resolve(from,); ;) {
    folders.push(folder,);
    /**
     The folder above this one, which is this one at the root of the filesystem.
     */
    const above = resolve(
      folder,
      '..',
    );
    if (above === folder)
      break;
    folder = above;
  }
  /**
   What each folder holds under the task's path, and whether it is a checkout's own folder.
   */
  const looked = await Promise.all(folders.map(async function kindUnder(folder): Promise<{
    readonly folder: string;
    readonly kind: PathKind;
    readonly marker: PathKind;
  }> {
    return {
      folder,
      kind: await pathKindOf({ path: join(
        folder,
        path
      ), }),
      marker: await pathKindOf({ path: join(
        folder,
        checkoutMarkerName
      ), }),
    };
  },));
  for (const candidate of looked) {
    // The nearest folder that holds the path is the one the task named, and nothing above it belongs to this run.
    if (candidate.kind === 'folder')
      return {
        kind: 'found',
        root: candidate.folder,
      };
    // A checkout's own folder ends the search, so a package outside the checkout the run works in is never counted.
    if (candidate.marker !== 'missing')
      return { kind: 'missing', };
  }
  return { kind: 'missing', };
}

/**
 What a check's output has to say, read from the task's name and the folder the checks ran in.

 @param task - the check, as the command line named it

 @param worktree - the folder the checks ran in

 @returns what the check's output has to say

 @example
 ```ts
 await expectationOfTask({ task: '//package/a:test.unit', worktree: '/repo' });
 ```
 */
export async function expectationOfTask({
  task,
  worktree,
}: {
  readonly task: string;
  readonly worktree: string;
},): Promise<RanExpectation> {
  /**
   The task's own path and name.
   */
  const parts = taskPartsOf({ task, });
  if (parts.name === typeCheckTaskName)
    return { kind: 'typeCheck', };
  if (parts.name !== unitTestTaskName)
    return { kind: 'unstated', };
  if (parts.path === '')
    return { kind: 'unitTestsOfNoPackage', };
  /**
   Where the task's path was found.
   */
  const found = await folderHoldingPath({
    path: parts.path,
    from: worktree,
  },);
  if (found.kind === 'missing')
    return {
      kind: 'packageNotFound',
      path: parts.path,
    };
  return {
    kind: 'packageUnitTests',
    packageDirectory: join(
      found.root,
      parts.path,
    ),
  };
}

/**
 The unit test files a package holds, counted the way the harness discovers them.

 @param packageDirectory - the package's directory

 @returns the files' paths relative to the package, in code unit order

 @throws Error when the folder cannot be read, which is no answer about what it holds

 @example
 ```ts
 await unitTestFilesOf({ packageDirectory: '/repo/package/a' });
 ```
 */
export async function unitTestFilesOf({
  packageDirectory,
}: {
  readonly packageDirectory: string;
},): Promise<readonly string[]> {
  /**
   The files the harness would run, which a file under `node_modules` and an expensive file are not.
   */
  const files: string[] = [];
  for await (const file of glob(
    unitTestFilePattern,
    {
      cwd: packageDirectory,
      exclude: function outsideNodeModules(name) {
        return name.includes(nodeModulesPart);
      },
    },
  )) {
    if (!file.includes(expensiveTestNamePart))
      files.push(file,);
  }
  return files.toSorted();
}

/**
 How many suites one check's output says reported `[PASS]`.

 A suite line is the console sink's `info` record whose message opens with the `PASS` tag: `formatRecord` writes the
 level and the ISO stamp (`package/logger/core/src/sink/console.ts:214`), and a named suite's pass is one `info` record
 (`package/test-harness/core/src/describe.ts`, `runOnce`; `createVerdictLoggers` in
 `package/test-harness/core/src/verdict.ts`). A per-test `PASS` is logged at `debug`, which the sink writes to standard
 error and hides, so none of those is counted here.

 @param output - everything the check printed, on both streams

 @returns the number of suite lines holding the harness's `PASS`

 @example
 ```ts
 suitePassCountOf({ output: '[info] [2026-11-27T17:18:33.609Z] [a] [PASS] b (13ms)\n' });
 ```
 */
export function suitePassCountOf({ output }: { readonly output: string; },): number {
  /**
   How many suite lines the output held so far.
   */
  let count = 0;
  for (const line of output.split('\n',)) {
    if (!line.startsWith(suiteLineOpens))
      continue;
    /**
     Where the stamp ends and the record's message begins.
     */
    const messageStarts = line.indexOf(
      stampCloses,
      suiteLineOpens.length,
    );
    if ((messageStarts === (-1)))
      continue;
    if (line.includes(
      passTag,
      messageStarts,
    ))
      count += 1;
  }
  return count;
}
