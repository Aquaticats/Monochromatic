/**
 The line a check that passed prints to say what it ran, and the refusal when its own output cannot say.

 This repository counts a green test run only when its output holds the expected suite and test names (`AGENTS.md`,
 rule `TRV`): a suite that is never awaited exits 0 having run nothing. `bin/native-ts-checks.ts` keeps a check's own
 lines only when it failed, so a passing check printed its status and nothing else, and a run that executed no test read
 the same as one that ran them all (issue 6613).

 What one `[PASS]` line stands for is the harness's own answer. Every named `describe` logs one `info` line when its
 children all passed, carrying the `PASS` tag and the names of the children it ran
 (`package/test-harness/core/src/describe.ts`, `runOnce`; the tag is `createVerdictLoggers` of
 `package/test-harness/core/src/verdict.ts`). A per-test `PASS` is logged at `debug`, which the console sink writes to
 standard error and hides unless `MONOCHROMATIC_VERBOSE` is set, so a line this module counts stands for one suite and
 names the tests that suite held, never for one test and never for one file: a file holds one or more suites.

 The count of unit test files a package holds is the harness's own discovery (`BUILD`,
 `[task_templates."test.unit"]`): `**\/*.unit.test.ts` below the package, never a file under `node_modules`, and never a
 `*.expensive.*` file, which a run counts only when it is given `--all`. That count is read below the folder the task's
 path names, which is looked for in the folder the checks ran in and every folder above it up to the checkout, because
 mise gives a package's own task the package's folder as its working directory (`bin/native-ts-checks.ts` takes that
 folder by default). The harness's two further exclusions are not copied because neither can apply to a package's own
 task: a file the run drops as inactive is dropped by its package-relative path, which never holds a paused tree's name,
 and the files a package's `test` task owns are dropped only when the glob runs above that package.
 */

import { countedText, } from './native-check-scope-bound-lines.ts';

import {
  type RanLines,
  expectationOfTask,
  unitTestFilesOf,
  suitePassCountOf,
} from './native-check-ran-what-it-says-the-ran-expectations.ts';

export {
  type RanLines,
  unitTestFilePattern,
  unitTestFilesOf,
  suitePassCountOf,
} from './native-check-ran-what-it-says-the-ran-expectations.ts';

/**
 The lines a check that passed prints when its output cannot say what it ran.

 @param lines - the lines the refusal prints

 @returns the lines, refused

 @example
 ```ts
 refusalOf({ lines: ['//package/a:b: exit 0, but its output holds no [PASS] suite line'] });
 ```
 */
function refusalOf({ lines }: { readonly lines: readonly string[]; },): RanLines {
  return {
    lines,
    refused: true,
  };
}

/**
 The lines a passing type check prints: what the tool reports about the files it checked.

 Before the move to `tsrs`, `tsc --build` printed one line when it passed, the `TSFILE: <path>` record `listEmittedFiles` asks for
 (`package/config/typescript/tsconfig.options.json:132`), which names the build-info file it wrote and says nothing about
 the files it read. The count it can report is asked for with `--extendedDiagnostics`, which the repository's `lint.types`
 task does not pass; measured on 2026-11-27 in this package, `tsc --build --force --extendedDiagnostics` printed
 `Aggregate Files: 755` beside its `TSFILE:` line, and the same command without the flag printed the `TSFILE:` line alone.

 @param task - the check, as the command line named it

 @returns the lines that say what the type checker does and does not report

 @example
 ```ts
 typeCheckCountLines({ task: '//package/a:lint.types' });
 ```
 */
function typeCheckCountLines({ task }: { readonly task: string; },): readonly string[] {
  return [
    `${task}: the type checker reports no count of the files it checked`,
    `${task}: a build that passes prints one TSFILE line, which listEmittedFiles asks for, naming the build-info file it wrote`,
    `${task}: --extendedDiagnostics is the flag that reports the count as Aggregate Files, and lint.types passes none`,
  ];
}

/**
 The lines a passing `test.unit` of one package prints, and the refusal when its output reports too few suites.

 @param task - the check, as the command line named it

 @param output - everything the check printed, on both streams

 @param packageDirectory - the package's directory

 @returns the counts, or the refusal that names the count reported and the count expected

 @example
 ```ts
 await packageUnitTestLines({ task: '//package/a:test.unit', output, packageDirectory: '/repo/package/a' });
 ```
 */
async function packageUnitTestLines({
  task,
  output,
  packageDirectory,
}: {
  readonly task: string;
  readonly output: string;
  readonly packageDirectory: string;
},): Promise<RanLines> {
  /**
   The unit test files the package holds.
   */
  const files = await unitTestFilesOf({ packageDirectory, });
  /**
   The suites the check's own output says reported.
   */
  const suites = suitePassCountOf({ output, });
  /**
   How many files the package holds, said as a sentence needs it.
   */
  const expected = countedText({
    count: files.length,
    singular: 'unit test file',
    plural: 'unit test files',
  },);
  if (files.length === 0)
    return refusalOf({
      lines: [
        `${task}: exit 0, but the package holds no unit test file, so this check ran no test`,
        `${task}: this run does not count as passed`,
      ],
    },);
  /**
   What a refusal says a real run would have reported, which is the count the harness prints for one.
   */
  const expectation = `${task}: the harness prints a [PASS] line for each suite it runs, so a real run of ${expected} reports at least ${String(files.length)}, and this run does not count as passed`;
  if (suites === 0)
    return refusalOf({
      lines: [
        `${task}: exit 0, but its output holds no [PASS] suite line, where the package holds ${expected}`,
        expectation,
      ],
    },);
  if (suites < files.length)
    return refusalOf({
      lines: [
        `${task}: exit 0, but ${countedText({
          count: suites,
          singular: 'suite reported',
          plural: 'suites reported',
        },)} [PASS], where the package holds ${expected}`,
        expectation,
      ],
    },);
  return {
    lines: [`${task}: ${expected}, and ${countedText({
      count: suites,
      singular: 'suite',
      plural: 'suites',
    },)} reported [PASS]`,],
    refused: false,
  };
}

/**
 The lines a passing `test.unit` that names no package prints: the count of suites, and the file count this module cannot
 derive for it.

 @param task - the check, as the command line named it

 @param output - everything the check printed, on both streams

 @returns the count of suites, or the refusal that nothing reported at all

 @example
 ```ts
 unitTestsOfNoPackageLines({ task: '//:test.unit', output });
 ```
 */
function unitTestsOfNoPackageLines({
  task,
  output,
}: {
  readonly task: string;
  readonly output: string;
},): RanLines {
  /**
   The suites the check's own output says reported.
   */
  const suites = suitePassCountOf({ output, });
  if (suites === 0)
    return refusalOf({
      lines: [
        `${task}: exit 0, but its output holds no [PASS] suite line, so it checked nothing`,
        `${task}: this run does not count as passed`,
      ],
    },);
  return {
    lines: [`${task}: ${countedText({
      count: suites,
      singular: 'suite reported',
      plural: 'suites reported',
    },)} [PASS], and no count of unit test files is derived for a task that names no package`,],
    refused: false,
  };
}

/**
 The lines a check that passed prints to say what it ran, and the refusal when its own output cannot say.

 A check that failed keeps exactly what it printed before (`bin/native-ts-checks.ts` never asks this module about one),
 and a check this module knows nothing to ask of answers no lines.

 @param task - the check, as the command line named it

 @param output - everything the check printed, on both streams

 @param worktree - the checkout the check ran in

 @returns the lines to print under the check's status, and whether the run counts as passed

 @throws NativeGateError when a folder the task's path is looked for cannot be looked at

 @example
 ```ts
 const ran = await ranWhatItSaysOf({ task: '//package/a:test.unit', output, worktree: '/repo' });
 ```
 */
export async function ranWhatItSaysOf({
  task,
  output,
  worktree,
}: {
  readonly task: string;
  readonly output: string;
  readonly worktree: string;
},): Promise<RanLines> {
  /**
   What this check's output has to say, read from the task's own name.
   */
  const expectation = await expectationOfTask({
    task,
    worktree,
  },);
  if (expectation.kind === 'unstated')
    return {
      lines: [],
      refused: false,
    };
  if (expectation.kind === 'typeCheck')
    return {
      lines: typeCheckCountLines({ task, }),
      refused: false,
    };
  if (expectation.kind === 'unitTestsOfNoPackage')
    return unitTestsOfNoPackageLines({
      task,
      output,
    },);
  if (expectation.kind === 'packageNotFound')
    return refusalOf({
      lines: [
        `${task}: exit 0, but no folder at or above ${worktree} holds the path ${expectation.path} the task names`,
        `${task}: this run does not count as passed`,
      ],
    },);
  return await packageUnitTestLines({
    task,
    output,
    packageDirectory: expectation.packageDirectory,
  },);
}
