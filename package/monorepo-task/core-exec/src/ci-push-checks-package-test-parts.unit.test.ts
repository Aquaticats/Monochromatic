/**
 Cases for dividing one package's unit test files over several parts: how many parts the measured file times need, the
 partition of every file into exactly one part, the times renewed from a job log, the one part that runs what a package
 has beside its unit test files, the record of a package with several parts, and the part's limit.

 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { dirname, join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  averageFileMillisecondsOf,
  fileMillisecondsOf,
  filePartCommandOf,
  longestFirstFilesOf,
  fileTimesFromJobLog,
  fileTimesJsonOf,
  fileTimeTextOfLine,
  mergePackageRecordStates,
  packageMeasuredMillisecondsOf,
  packageTestsOutputLinesOf,
  packageTestsShardCountOf,
  packageTestsShardWorksOf,
  packageTestWorksOf,
  packageTestWorksOfSelection,
  PACKAGE_PART_TARGET_MILLISECONDS,
  PACKAGE_TESTS_RUNNER_PROCESSORS,
  PART_LIMIT_MILLISECONDS,
  partitionOfPackageTestFiles,
  partitionProblemsOf,
  renewedFileTimesOf,
  renewedFileTimesJsonOf,
  summaryLinesOf,
  targetsIn,
  TESTED_PACKAGE_FILE_MILLISECONDS,
  testPackages,
  TYPE_CHECK_MILLISECONDS,
  unitTestBuildFoldersOf,
  unitTestFilesAtATime,
  unitTestFilesOfPackage,
  unknownFileMillisecondsOf,
  WINDOW_BOUNDARY_PASSED_MARK,
  workKeyOf,
  type BuildTarget,
  type PackageTestRun,
  type PackageTestWork,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';

/**
 The repository root, which a test file does not run from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Targets of a stand-in package that has every kind of task the check runs.
 */
const EVERY_TASK_TARGETS = [
  'adhoc_tool(\n    name="build",\n    execution_dependencies=[":build.js"],\n)\n',
  'adhoc_tool(\n    name="build.js",\n)\n',
  'adhoc_tool(\n    name="test.unit",\n)\n',
  'adhoc_tool(\n    name="test.wayland",\n)\n',
  'adhoc_tool(\n    name="lint.types",\n    args=["-e", "run(\'tsrs-filter\')"],\n)\n',
  'adhoc_tool(\n    name="test.scripts",\n)\n',
].join('',);

/**
 A type check run that passed and printed the compiler's line.
 */
const TYPECHECK_PASSED: PackageTestRun = {
  status: 0,
  output: 'TSFILE: .cache/typescript/tsconfig.tsbuildinfo\n',
};

/**
 A window test run that passed and printed the harness's line.
 */
const WINDOW_PASSED: PackageTestRun = {
  status: 0,
  output: `${WINDOW_BOUNDARY_PASSED_MARK}: 2 observed state(s) matched in the nested compositor.\n`,
};

/**
 Writes a stand-in checkout with one package holding the named unit test files.

 @param folder - the package folder under `package/`

 @param files - the package's unit test files, relative to its folder

 @returns the checkout root and the package folder

 @example
 ```ts
 await fixtureCheckout({ folder: 'big/core', files: ['src/a.unit.test.ts'] });
 ```
 */
async function fixtureCheckout({
  folder,
  files,
}: {
  readonly folder: string;
  readonly files: readonly string[];
}): Promise<{
  readonly root: string;
  readonly pkg: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   The fixture checkout's root.
   */
  const root = await mkdtemp(join(
    scratchRoot(),
    'package-parts-',
  ),);
  /**
   The package folder.
   */
  const pkg = `package/${folder}`;
  await Promise.all(files.map(async function writeFixtureFile(file: string,): Promise<void> {
    /**
     Where the fixture file lies.
     */
    const path = join(
      root,
      pkg,
      file,
    );
    await mkdir(
      dirname(path,),
      { recursive: true, },
    );
    await writeFile(
      path,
      '// fixture\n',
    );
  },),);
  return {
    root,
    pkg,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        root,
        { recursive: true, force: true, },
      );
    },
  };
}

/**
 The stand-ins for one package's tasks that record what ran, in order.

 @param kinds - how one part's files end, by part number, defaulting to passing

 @returns the tools, the events run, and the part files each call ran

 @example
 ```ts
 const world = worldOf({});
 await testPackages({ folders: ['package/big/core'], cwd: root, ...world.tools });
 ```
 */
function worldOf(kinds: Readonly<Record<number, PackageTestRun>> = {},): {
  readonly ran: string[];
  readonly partRuns: (readonly string[])[];
  readonly tools: {
    readonly needsOf: () => Promise<{ readonly ownOutput: boolean; readonly generatedSource: boolean; readonly dependencyFolders: readonly string[]; }>;
    readonly targetsOf: () => Promise<ReadonlyMap<string, BuildTarget>>;
    readonly runBuild: (request: { readonly folder: string; }) => Promise<{ readonly status: number; readonly stdout: string; }>;
    readonly runTypeCheck: () => Promise<PackageTestRun>;
    readonly runWindowTest: () => Promise<PackageTestRun>;
    readonly runTestTask: (request: { readonly task: string; }) => Promise<PackageTestRun>;
    readonly runTest: () => Promise<PackageTestRun>;
    readonly runTestFiles: (request: { readonly folder: string; readonly files: readonly string[]; readonly cwd: string; }) => Promise<PackageTestRun>;
    readonly print: (line: string,) => void;
    readonly printError: (line: string,) => void;
  };
} {
  /**
   What ran, in order.
   */
  const ran: string[] = [];
  /**
   The files each part run received.
   */
  const partRuns: (readonly string[])[] = [];
  return {
    ran,
    partRuns,
    tools: {
      needsOf: async function nothing() {
        return {
          ownOutput: false,
          generatedSource: false,
          dependencyFolders: [],
        };
      },
      targetsOf: async function targets() {
        return targetsIn(EVERY_TASK_TARGETS,);
      },
      runBuild: async function build({ folder, }: { readonly folder: string; }) {
        ran.push(`built ${folder}`,);
        return {
          status: 0,
          stdout: '',
        };
      },
      runTypeCheck: async function typeCheck() {
        ran.push('type checked',);
        return TYPECHECK_PASSED;
      },
      runWindowTest: async function windowed() {
        ran.push('window tested',);
        return WINDOW_PASSED;
      },
      runTestTask: async function other({ task, }: { readonly task: string; }) {
        ran.push(`other ${task}`,);
        return {
          status: 0,
          output: '',
        };
      },
      runTest: async function unit() {
        ran.push('tested whole package',);
        return {
          status: 0,
          output: '',
        };
      },
      runTestFiles: async function part({
        files,
      }: {
        readonly folder: string;
        readonly files: readonly string[];
        readonly cwd: string;
      },) {
        partRuns.push(files,);
        ran.push(`files ${files.join(' ',)}`,);
        return kinds[partRuns.length] ?? {
          status: 0,
          output: '',
        };
      },
      print: function quiet() {
        // The lines go to the step's log in the job.
      },
      printError: function quiet() {
        // The lines go to the step's log in the job.
      },
    },
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: partitionOfPackageTestFiles.name,
      children: [
        it({
          name: 'stays whole under the target, so smaller packages run as before',
          fn: async () => {
            /**
             Each file of the fixture.
             */
            const files = ['src/a.unit.test.ts', 'src/b.unit.test.ts',];
            /**
             Its partition under the target.
             */
            const partition = partitionOfPackageTestFiles({
              folder: 'package/a/core',
              files,
              fileMillisecondsOf: () => Math.round(PACKAGE_PART_TARGET_MILLISECONDS / 4,),
              nonFileMilliseconds: TYPE_CHECK_MILLISECONDS,
              targetMilliseconds: PACKAGE_PART_TARGET_MILLISECONDS,
            },);
            expect(partition.split,).toBe(false,);
            expect(partition.parts,).toStrictEqual([],);
          },
        },),
        it({
          name: 'makes as many parts as the file sum and the target need, from the sum and not a fixed count',
          fn: async () => {
            /**
             Three files that each fit one part alone and together need three parts.
             */
            const files = ['src/a.unit.test.ts', 'src/b.unit.test.ts', 'src/c.unit.test.ts',];
            /**
             One file's measured time.
             */
            const each = Math.round((PACKAGE_PART_TARGET_MILLISECONDS * 3) / 4,);
            /**
             The partition of those files.
             */
            const partition = partitionOfPackageTestFiles({
              folder: 'package/a/core',
              files,
              fileMillisecondsOf: () => each,
              nonFileMilliseconds: TYPE_CHECK_MILLISECONDS,
              targetMilliseconds: PACKAGE_PART_TARGET_MILLISECONDS,
            },);
            expect(partition.split,).toBe(true,);
            // Two files cannot share one part because both together exceed the slowest file and the target.
            expect(partition.parts.length,).toBe(Math.ceil((each * files.length) / PACKAGE_PART_TARGET_MILLISECONDS,),);
            expect(partition.parts.length,).toBeGreaterThan(1,);
            for (const part of partition.parts) {
              expect(part.fileMilliseconds,).toBeLessThanOrEqual(Math.max(
                PACKAGE_PART_TARGET_MILLISECONDS,
                part.longestFileMilliseconds,
              ),);
              expect(part.files.length,).toBeGreaterThan(0,);
            }
            // Only the first part carries what the package has beside its unit test files.
            expect(partition.parts[0]?.includesOtherWork,).toBe(true,);
            for (const part of partition.parts.slice(1,)) {
              expect(part.includesOtherWork,).toBe(false,);
            }
          },
        },),
        it({
          name: 'hands files out longest first, so the slowest file is placed before the small ones',
          fn: async () => {
            /**
             Every file of the stand-in package.
             */
            const files = ['src/slow.unit.test.ts', 'src/medium.unit.test.ts', 'src/fast.unit.test.ts',];
            /**
             Each file's time, from the slowest to the fastest.
             */
            const times = new Map([
              ['src/slow.unit.test.ts', Math.round(PACKAGE_PART_TARGET_MILLISECONDS * 0.8,),],
              ['src/medium.unit.test.ts', Math.round(PACKAGE_PART_TARGET_MILLISECONDS * 0.4,),],
              ['src/fast.unit.test.ts', Math.round(PACKAGE_PART_TARGET_MILLISECONDS * 0.3,),],
            ],);
            /**
             The partition of those files.
             */
            const partition = partitionOfPackageTestFiles({
              folder: 'package/a/core',
              files,
              fileMillisecondsOf: (file: string,) => times.get(file,) ?? 0,
              nonFileMilliseconds: TYPE_CHECK_MILLISECONDS,
              targetMilliseconds: PACKAGE_PART_TARGET_MILLISECONDS,
            },);
            expect(partition.parts[0]?.files,).toStrictEqual(['src/slow.unit.test.ts',],);
            expect(partition.parts[0]?.longestFile,).toBe('src/slow.unit.test.ts',);
            expect(partition.parts.flatMap(function filesOf(part) {
              return part.files;
            },).toSorted(),).toStrictEqual(files.toSorted(),);
          },
        },),
        it({
          name: 'reckons a part on the clock from its file sum divided by how many files the discovery program runs at a time, never less than its slowest file',
          fn: async () => {
            /**
             How many files the discovery program runs at a time on the job's machine.
             */
            const filesAtATime = unitTestFilesAtATime({
              processors: PACKAGE_TESTS_RUNNER_PROCESSORS,
              fileCount: 20,
            },);
            expect(filesAtATime,).toBe(PACKAGE_TESTS_RUNNER_PROCESSORS,);
            /**
             Twenty files each taking a sixteenth of the target, so the sum asks for two parts of ten files whose
             divided sum exceeds their slowest file.
             */
            const files = Array.from(
              { length: 20, },
              function nameAt(_value: unknown, at: number,): string {
                return `src/file-${String(at,)}.unit.test.ts`;
              },
            );
            /**
             Each file's time.
             */
            const each = PACKAGE_PART_TARGET_MILLISECONDS / 16;
            /**
             The partition of those files.
             */
            const partition = partitionOfPackageTestFiles({
              folder: 'package/a/core',
              files,
              fileMillisecondsOf: () => each,
              nonFileMilliseconds: 0,
              targetMilliseconds: PACKAGE_PART_TARGET_MILLISECONDS,
            },);
            expect(partition.parts.length,).toBe(2,);
            for (const part of partition.parts) {
              expect(part.fileMilliseconds,).toBeGreaterThan(part.longestFileMilliseconds,);
              expect(part.milliseconds,).toBe(part.fileMilliseconds / filesAtATime,);
            }
            /**
             A slow file longer than its part's divided sum.
             */
            const slow = (PACKAGE_PART_TARGET_MILLISECONDS * 5) / 6;
            /**
             Each smaller file of that partition.
             */
            const small = PACKAGE_PART_TARGET_MILLISECONDS / 6;
            /**
             The partition whose slow file sets its part's clock time.
             */
            const longestPartition = partitionOfPackageTestFiles({
              folder: 'package/a/core',
              files: ['src/slow.unit.test.ts', 'src/a.unit.test.ts', 'src/b.unit.test.ts',],
              fileMillisecondsOf: (file: string,) => file.includes('slow',) ? slow : small,
              nonFileMilliseconds: 0,
              targetMilliseconds: PACKAGE_PART_TARGET_MILLISECONDS,
            },);
            /**
             The part that holds the slow file.
             */
            const slowPart = longestPartition.parts.find(function holdsSlow(part) {
              return part.files.includes('src/slow.unit.test.ts',);
            },);
            expect(slowPart?.milliseconds,).toBe(slow,);
            expect(slowPart?.milliseconds,).toBeGreaterThan((slowPart?.fileMilliseconds ?? 0) / filesAtATime,);
          },
        },),
        it({
          name: 'counts a file without a known time as the average of its measured siblings',
          fn: async () => {
            /**
             A package folder with the default measured time and four unit test files.
             */
            const folder = 'package/a/core';
            /**
             Every unit test file of that fixture package.
             */
            const files = ['src/a.unit.test.ts', 'src/b.unit.test.ts', 'src/c.unit.test.ts', 'src/d.unit.test.ts',];
            /**
             The package's measured clock time.
             */
            const packageTime = packageMeasuredMillisecondsOf({ folder, },);
            /**
             How many of its files run at a time.
             */
            const workers = unitTestFilesAtATime({
              processors: PACKAGE_TESTS_RUNNER_PROCESSORS,
              fileCount: files.length,
            },);
            /**
             One known file's time, in the same unit as the measured file times.
             */
            const knownTime = Math.round(packageTime / 2,);
            /**
             The times known for the first two files only, the second three times the first.
             */
            const fileTimes = new Map([[folder, new Map([
              ['src/a.unit.test.ts', knownTime,],
              ['src/b.unit.test.ts', knownTime * 3,],
            ],),],],);
            /**
             The average of the two known files, whatever the package's measured time holds beside them.
             */
            const expectedAverage = knownTime * 2;
            expect(unknownFileMillisecondsOf({
              folder,
              fileCount: files.length,
              fileTimes,
            },),).toBe(expectedAverage,);
            expect(fileMillisecondsOf({
              folder,
              file: 'src/c.unit.test.ts',
              fileCount: files.length,
              fileTimes,
            },),).toBe(expectedAverage,);
            expect(fileMillisecondsOf({
              folder,
              file: 'src/a.unit.test.ts',
              fileCount: files.length,
              fileTimes,
            },),).toBe(knownTime,);
            // With no known file, a file counts as its part of the package's clock time times its workers.
            expect(unknownFileMillisecondsOf({
              folder,
              fileCount: files.length,
              fileTimes: new Map(),
            },),).toBe(Math.round((packageTime * workers) / files.length,),);
            /**
             Every unit test file of the measured package.
             */
            const measuredFiles = unitTestFilesOfPackage({
              folder: 'package/mvm/cli',
              cwd: REPOSITORY_ROOT,
            },);
            expect(averageFileMillisecondsOf({
              folder: 'package/mvm/cli',
              fileCount: measuredFiles.length,
            },),).toBe(Math.round((packageMeasuredMillisecondsOf({ folder: 'package/mvm/cli', },) * PACKAGE_TESTS_RUNNER_PROCESSORS) / measuredFiles.length,),);
          },
        },),
        it({
          name: 'keeps a package whole when only new files without a time are added to its short ones',
          fn: async () => {
            /**
             A stand-in for the package whose measured time is mostly builds, with two measured files and three new ones.
             */
            await using fixture = await fixtureCheckout({
              folder: 'monorepo-task/core-exec',
              files: ['a', 'b', 'c', 'd', 'e',].map(function fileOf(name: string,): string {
                return `src/${name}.unit.test.ts`;
              },),
            },);
            /**
             A time far under the target.
             */
            const short = PACKAGE_PART_TARGET_MILLISECONDS / 16;
            expect(packageTestWorksOf({
              folder: fixture.pkg,
              cwd: fixture.root,
              fileTimes: new Map([[fixture.pkg, new Map([
                ['src/a.unit.test.ts', short,],
                ['src/b.unit.test.ts', short,],
              ],),],],),
            },).length,).toBe(1,);
          },
        },),
        it({
          name: 'starts the longest measured files first within a part',
          fn: async () => {
            const folder = 'package/a/core';
            const fileTimes = new Map([[folder, new Map([
              ['src/fast.unit.test.ts', 1_000,],
              ['src/slow.unit.test.ts', 5_000,],
              ['src/mid.unit.test.ts', 3_000,],
            ],),],],);
            expect(longestFirstFilesOf({
              folder,
              files: ['src/fast.unit.test.ts', 'src/mid.unit.test.ts', 'src/slow.unit.test.ts',],
              fileTimes,
            },),).toStrictEqual(['src/slow.unit.test.ts', 'src/mid.unit.test.ts', 'src/fast.unit.test.ts',],);
          },
        },),
        it({
          name: 'builds the other packages a unit test task names before one of its parts runs',
          fn: async () => {
            const targets = targetsIn('adhoc_tool(\n    name="test.unit",\n    execution_dependencies=["//package/a/third:build", ":build", "//package/a/other:build", "//:sources"],\n)\n',);
            expect(unitTestBuildFoldersOf({
              folder: 'package/a/core',
              targets,
            },),).toStrictEqual(['package/a/other', 'package/a/third',],);
          },
        },),
      ],
    },),
    describe({
      name: 'the partition check',
      children: [
        it({
          name: 'accepts every file in exactly one part and refuses a file in none, in two, or in a part of its own',
          fn: async () => {
            /**
             The package's unit test files.
             */
            const files = ['src/a.unit.test.ts', 'src/b.unit.test.ts',];
            /**
             A valid partition of those files.
             */
            const valid = partitionOfPackageTestFiles({
              folder: 'package/a/core',
              files,
              fileMillisecondsOf: () => Math.round(PACKAGE_PART_TARGET_MILLISECONDS * 0.75,),
              nonFileMilliseconds: TYPE_CHECK_MILLISECONDS,
              targetMilliseconds: PACKAGE_PART_TARGET_MILLISECONDS,
            },);
            expect(valid.parts.length,).toBe(2,);
            expect(partitionProblemsOf({
              files,
              parts: valid.parts,
            },),).toStrictEqual([],);
            /**
             The same part named twice, leaving the other file in no part.
             */
            const duplicated = [...valid.parts.slice(0, 1,), ...valid.parts.slice(0, 1,),];
            /**
             The problems it gives.
             */
            const duplicateProblems = partitionProblemsOf({
              files,
              parts: duplicated,
            },);
            expect(duplicateProblems.some(function namesTwice(problem: string,): boolean {
              return problem.includes('is in parts 1 and 1',);
            },),).toBe(true,);
            expect(duplicateProblems.some(function namesNone(problem: string,): boolean {
              return problem.includes('is in no part',);
            },),).toBe(true,);
            /**
             A partition missing the second part.
             */
            const missingProblems = partitionProblemsOf({
              files,
              parts: valid.parts.slice(0, 1,),
            },);
            expect(missingProblems.some(function namesMissing(problem: string,): boolean {
              return problem.includes('is in no part',);
            },),).toBe(true,);
            /**
             A part that holds no file.
             */
            const emptyProblems = partitionProblemsOf({
              files,
              parts: valid.parts.map(function emptyFirst(part, at) {
                return at === 0 ? { ...part, files: [], } : part;
              },),
            },);
            expect(emptyProblems.some(function namesEmpty(problem: string,): boolean {
              return problem.includes('has no files',);
            },),).toBe(true,);
          },
        },),
        it({
          name: 'fails a package whose parts leave a file in none, when the divisions are read',
          fn: async () => {
            /**
             A stand-in checkout with three unit test files.
             */
            await using fixture = await fixtureCheckout({
              folder: 'missing/core',
              files: ['src/a.unit.test.ts', 'src/b.unit.test.ts', 'src/c.unit.test.ts',],
            },);
            /**
             The error thrown when the parts leave a file out.
             */
            let caught: unknown;
            try {
              packageTestWorksOf({
                folder: fixture.pkg,
                cwd: fixture.root,
                fileTimes: new Map([[
                  fixture.pkg,
                  new Map([
                    ['src/a.unit.test.ts', 400_000,],
                    ['src/b.unit.test.ts', 400_000,],
                    ['src/c.unit.test.ts', 400_000,],
                  ],),
                ],],),
                partitionOf: function brokenPartition() {
                  return {
                    split: true,
                    parts: [
                      {
                        folder: fixture.pkg,
                        index: 1,
                        total: 2,
                        files: ['src/a.unit.test.ts',],
                        fileMilliseconds: 400_000,
                        longestFile: 'src/a.unit.test.ts',
                        longestFileMilliseconds: 400_000,
                        includesOtherWork: true,
                        milliseconds: 400_000 + TYPE_CHECK_MILLISECONDS,
                      },
                      {
                        folder: fixture.pkg,
                        index: 2,
                        total: 2,
                        files: ['src/b.unit.test.ts',],
                        fileMilliseconds: 400_000,
                        longestFile: 'src/b.unit.test.ts',
                        longestFileMilliseconds: 400_000,
                        includesOtherWork: false,
                        milliseconds: 400_000,
                      },
                    ],
                  };
                },
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('src/c.unit.test.ts is in no part',);
          },
        },),
      ],
    },),
    describe({
      name: 'renewing the file times from a job log',
      children: [
        it({
          name: 'reads the discovery program\'s pass and fail lines and refuses other text',
          fn: async () => {
            // Built from root-unit-test-discovery.ts, which prints `unit test file <passed|failed>: <name> after <N> s`.
            const passedLine = fileTimeTextOfLine('unit test file passed: src/a.unit.test.ts after 12 s',);
            expect(passedLine.present,).toBe(true,);
            if (passedLine.present) {
              expect(passedLine.value,).toStrictEqual({
                file: 'src/a.unit.test.ts',
                seconds: 12,
              },);
            }
            const failedLine = fileTimeTextOfLine('unit test file failed: src/b.unit.test.ts after 324 s, ended at its limit',);
            expect(failedLine.present,).toBe(true,);
            if (failedLine.present) {
              expect(failedLine.value,).toStrictEqual({
                file: 'src/b.unit.test.ts',
                seconds: 324,
              },);
            }
            expect(fileTimeTextOfLine('unit test file started: src/a.unit.test.ts',).present,).toBe(false,);
            expect(fileTimeTextOfLine('unit test file passed: src/a.unit.test.ts after nope s',).present,).toBe(false,);
          },
        },),
        it({
          name: 'reads a GitHub job log line with its timestamp, colour escapes and group mark',
          fn: async () => {
            // Capture: run 51901013856 package-tests job 160464797093 line 541 and its file lines, which GitHub wrote as
            // `2026-...Z ##[group]package/mvm/cli part 1/4 (1 of 1)` and `2026-...Z unit test file passed: ...`.
            const passedLine = '\uFEFF2026-12-26T05:17:49.3630679Z unit test file passed: package/mvm/cli/src/a.unit.test.ts after 12 s';
            const passed = fileTimeTextOfLine(passedLine,);
            expect(passed.present,).toBe(true,);
            if (passed.present) {
              expect(passed.value,).toStrictEqual({
                file: 'package/mvm/cli/src/a.unit.test.ts',
                seconds: 12,
              },);
            }
            const coloured = '\u001B[32m2026-12-26T05:17:49.3630679Z unit test file failed: src/b.unit.test.ts after 20 s\u001B[0m';
            const failed = fileTimeTextOfLine(coloured,);
            expect(failed.present,).toBe(true,);
            if (failed.present) {
              expect(failed.value,).toStrictEqual({
                file: 'src/b.unit.test.ts',
                seconds: 20,
              },);
            }
            const log = [
              '2026-12-26T05:12:26.0852521Z ##[group]package/mvm/cli part 1/4 (1 of 1)',
              '2026-12-26T05:17:49.3630679Z unit test file passed: package/mvm/cli/src/a.unit.test.ts after 10 s',
              '2026-12-26T05:17:50.3630679Z ##[endgroup]',
            ].join('\n',);
            expect(fileTimesFromJobLog({ text: log, },),).toStrictEqual([{
              folder: 'package/mvm/cli',
              file: 'src/a.unit.test.ts',
              milliseconds: 10_000,
            },],);
          },
        },),
        it({
          name: 'groups the log\'s times by package folder and replaces only the files one log names',
          fn: async () => {
            /**
             A log with one package group and one file named from the repository root.
             */
            const log = [
              '::group::package/mvm/cli part 1/4 (1 of 2)',
              'unit test file passed: package/mvm/cli/src/a.unit.test.ts after 10 s',
              'unit test file failed: package/mvm/cli/src/b.unit.test.ts after 20 s',
              '::endgroup::',
              'unit test file passed: package/not/in/a/group.unit.test.ts after 99 s',
            ].join('\n',);
            /**
             The times the log names.
             */
            const times = fileTimesFromJobLog({ text: log, },);
            expect(times,).toStrictEqual([
              {
                folder: 'package/mvm/cli',
                file: 'src/a.unit.test.ts',
                milliseconds: 10_000,
              },
              {
                folder: 'package/mvm/cli',
                file: 'src/b.unit.test.ts',
                milliseconds: 20_000,
              },
            ],);
            /**
             The previous table, with one other file in the same package.
             */
            const previous = new Map([[
              'package/mvm/cli',
              new Map([
                ['src/old.unit.test.ts', 1_000,],
                ['src/a.unit.test.ts', 5_000,],
              ],),
            ],],);
            /**
             The renewed table.
             */
            const renewed = renewedFileTimesOf({
              previous,
              times,
            },);
            expect(renewed.get('package/mvm/cli',)
              ?.get('src/a.unit.test.ts',),).toBe(10_000,);
            expect(renewed.get('package/mvm/cli',)
              ?.get('src/b.unit.test.ts',),).toBe(20_000,);
            expect(renewed.get('package/mvm/cli',)
              ?.get('src/old.unit.test.ts',),).toBe(1_000,);
            // The previous table is left as it was.
            expect(previous.get('package/mvm/cli',)
              ?.get('src/a.unit.test.ts',),).toBe(5_000,);
            /**
             The JSON the data file holds.
             */
            const json = renewedFileTimesJsonOf(log,);
            /**
             The parsed JSON.
             */
            const parsed: unknown = JSON.parse(json,);
            /**
             The renewed package's file times.
             */
            const parsedTimes = (parsed as Record<string, Record<string, number>>)['package/mvm/cli'] ?? {};
            expect(parsedTimes['src/a.unit.test.ts'],).toBe(10_000,);
            expect(parsedTimes['src/b.unit.test.ts'],).toBe(20_000,);
            for (const file of TESTED_PACKAGE_FILE_MILLISECONDS.get('package/mvm/cli',)
              ?.keys() ?? []) {
              expect(parsedTimes[file],).toBeDefined();
            }
            expect(
              fileTimesJsonOf(new Map(),),
            ).toBe('{}\n',);
          },
        },),
      ],
    },),
    describe({
      name: 'the parts of one package over the machines',
      children: [
        it({
          name: 'gives every file of a divided package to exactly one part and divides the works by time, on one machine or several',
          fn: async () => {
            /**
             A package whose files need three parts, each of three quarters of the target.
             */
            await using fixture = await fixtureCheckout({
              folder: 'big/core',
              files: ['src/a.unit.test.ts', 'src/b.unit.test.ts', 'src/c.unit.test.ts',],
            },);
            /**
             Parts of half the usual size, so one machine has room for more than one of them.
             */
            const targetMilliseconds = PACKAGE_PART_TARGET_MILLISECONDS / 2;
            /**
             Each file's measured time.
             */
            const each = Math.round((targetMilliseconds * 3) / 4,);
            /**
             The measured file times by folder.
             */
            const fileTimes = new Map([[
              fixture.pkg,
              new Map([
                ['src/a.unit.test.ts', each,],
                ['src/b.unit.test.ts', each,],
                ['src/c.unit.test.ts', each,],
              ],),
            ],],);
            /**
             The work items the package makes.
             */
            const works = packageTestWorksOfSelection({
              folders: [fixture.pkg,],
              cwd: fixture.root,
              fileTimes,
              targetMilliseconds,
            },);
            expect(works.length,).toBe(Math.ceil((each * 3) / targetMilliseconds,),);
            expect(works.flatMap(function filesOf(work) {
              return work.files;
            },).toSorted(),).toStrictEqual([
              'src/a.unit.test.ts',
              'src/b.unit.test.ts',
              'src/c.unit.test.ts',
            ],);
            /**
             How many machines the works need.
             */
            const shards = packageTestsShardCountOf({
              packages: fixture.pkg,
              cwd: fixture.root,
              fileTimes,
              works,
            },);
            expect(shards,).toBeGreaterThan(1,);
            expect(shards,).toBeLessThanOrEqual(works.length,);
            /**
             The works each machine runs.
             */
            const dealt = Array.from(
              { length: shards, },
              function at(_value: unknown, index: number,) {
                return packageTestsShardWorksOf({
                  packages: fixture.pkg,
                  cwd: fixture.root,
                  fileTimes,
                  works,
                  shard: {
                    index: index + 1,
                    total: shards,
                  },
                },);
              },
            );
            expect(dealt.flat()
              .map(function keyOf(work) {
                return workKeyOf(work,);
              },)
              .toSorted(),).toStrictEqual(works.map(function keyOf(work) {
                return workKeyOf(work,);
              },)
                .toSorted(),);
            // The dividing puts more than one part of the package on one machine and another part on another.
            expect(dealt.some(function holdsSeveral(part) {
              return part.length > 1;
            },),).toBe(true,);
            expect(dealt.some(function holdsOne(part) {
              return part.length === 1;
            },),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: 'what a part runs',
      children: [
        it({
          name: 'runs type check, build, window test and other tasks once, on the one part that carries them, and builds once on one machine',
          fn: async () => {
            /**
             A stand-in checkout whose package has unit test files in two parts.
             */
            await using fixture = await fixtureCheckout({
              folder: 'other/core',
              files: ['src/a.unit.test.ts', 'src/b.unit.test.ts',],
            },);
            /**
             The stand-ins and what ran.
             */
            const world = worldOf();
            /**
             The two parts this one machine runs.
             */
            const works: readonly PackageTestWork[] = [
              {
                folder: fixture.pkg,
                partIndex: 1,
                partCount: 2,
                files: ['src/a.unit.test.ts',],
                includesOtherWork: true,
                milliseconds: 1_000,
                longestFileMilliseconds: 1_000,
              },
              {
                folder: fixture.pkg,
                partIndex: 2,
                partCount: 2,
                files: ['src/b.unit.test.ts',],
                includesOtherWork: false,
                milliseconds: 1_000,
                longestFileMilliseconds: 1_000,
              },
            ];
            /**
             What became of the parts.
             */
            const outcomes = await testPackages({
              folders: [fixture.pkg,],
              works,
              cwd: fixture.root,
              ...world.tools,
              ownBuilds: [],
            },);
            expect(outcomes.length,).toBe(2,);
            expect(outcomes.every(function passed(outcome) {
              return outcome.verdict === 'passed';
            },),).toBe(true,);
            expect(world.ran.filter(function built(line) {
              return line.startsWith('built ',);
            },).length,).toBe(1,);
            expect(world.ran.filter(function typeChecked(line) {
              return line === 'type checked';
            },).length,).toBe(1,);
            expect(world.ran.filter(function windowTested(line) {
              return line === 'window tested';
            },).length,).toBe(1,);
            expect(world.ran.filter(function other(line) {
              return line.startsWith('other ',);
            },).length,).toBe(1,);
            expect(world.partRuns,).toStrictEqual([
              ['src/a.unit.test.ts',],
              ['src/b.unit.test.ts',],
            ],);
            expect(world.ran.indexOf(`built ${fixture.pkg}`,),).toBeLessThan(world.ran.indexOf('type checked',),);
            expect(world.ran.indexOf('type checked',),).toBeLessThan(world.ran.indexOf('files src/b.unit.test.ts',),);
            // The build ran once, before the first part's type check; type check and window test are on the first part only.
            expect(world.ran.indexOf(`built ${fixture.pkg}`,),).toBeLessThan(world.ran.indexOf('type checked',),);
            expect(world.ran.indexOf('files src/b.unit.test.ts',),).toBeGreaterThan(world.ran.indexOf('other //package/other/core:test:scripts',),);
          },
        },),
        it({
          name: 'builds a package once for each machine that holds one of its parts, since a fresh machine cannot reuse another\'s build',
          fn: async () => {
            /**
             A stand-in checkout whose package has two parts.
             */
            await using fixture = await fixtureCheckout({
              folder: 'legs/core',
              files: ['src/a.unit.test.ts', 'src/b.unit.test.ts',],
            },);
            /**
             One machine's first part only.
             */
            const firstWorld = worldOf();
            /**
             Another machine's second part only.
             */
            const secondWorld = worldOf();
            /**
             One part of the package.
             */
            function partOf(partIndex: number, file: string,): PackageTestWork {
              return {
                folder: fixture.pkg,
                partIndex,
                partCount: 2,
                files: [file,],
                includesOtherWork: partIndex === 1,
                milliseconds: 1_000,
                longestFileMilliseconds: 1_000,
              };
            }
            await testPackages({
              folders: [fixture.pkg,],
              works: [partOf(1, 'src/a.unit.test.ts',),],
              cwd: fixture.root,
              ...firstWorld.tools,
              ownBuilds: [],
            },);
            await testPackages({
              folders: [fixture.pkg,],
              works: [partOf(2, 'src/b.unit.test.ts',),],
              cwd: fixture.root,
              ...secondWorld.tools,
              ownBuilds: [],
            },);
            expect(firstWorld.ran.filter(function built(line) {
              return line.startsWith('built ',);
            },).length,).toBe(1,);
            expect(secondWorld.ran.filter(function built(line) {
              return line.startsWith('built ',);
            },).length,).toBe(1,);
            expect(secondWorld.ran.some(function typeChecked(line) {
              return line === 'type checked';
            },),).toBe(false,);
          },
        },),
        it({
          name: 'runs a package under the target whole through its Pants unit test task, never through a part runner',
          fn: async () => {
            /**
             A stand-in checkout under the target.
             */
            await using fixture = await fixtureCheckout({
              folder: 'small/core',
              files: ['src/a.unit.test.ts', 'src/b.unit.test.ts',],
            },);
            /**
             The works of the package under the target.
             */
            const works = packageTestWorksOf({
              folder: fixture.pkg,
              cwd: fixture.root,
              fileTimes: new Map([[
                fixture.pkg,
                new Map([
                  ['src/a.unit.test.ts', 1_000,],
                  ['src/b.unit.test.ts', 1_000,],
                ],),
              ],],),
            },);
            expect(works.length,).toBe(1,);
            expect(works[0]?.partCount,).toBe(1,);
            /**
             The stand-ins and what ran.
             */
            const world = worldOf();
            /**
             What became of it.
             */
            const outcomes = await testPackages({
              folders: [fixture.pkg,],
              works,
              cwd: fixture.root,
              ...world.tools,
              ownBuilds: [],
            },);
            expect(outcomes.every(function passed(outcome) {
              return outcome.verdict === 'passed';
            },),).toBe(true,);
            expect(world.partRuns,).toStrictEqual([],);
            expect(world.ran.some(function whole(line) {
              return line === 'tested whole package';
            },),).toBe(true,);
          },
        },),
        it({
          name: 'fails a part that holds no unit test file without starting any',
          fn: async () => {
            /**
             A stand-in checkout whose package has a file, though the part given has none.
             */
            await using fixture = await fixtureCheckout({
              folder: 'empty/core',
              files: ['src/a.unit.test.ts', 'src/b.unit.test.ts',],
            },);
            /**
             The stand-ins and what ran.
             */
            const world = worldOf();
            /**
             What became of the empty part.
             */
            const outcomes = await testPackages({
              folders: [fixture.pkg,],
              works: [{
                folder: fixture.pkg,
                partIndex: 1,
                partCount: 2,
                files: [],
                includesOtherWork: true,
                milliseconds: 1_000,
                longestFileMilliseconds: 0,
              },],
              cwd: fixture.root,
              ...world.tools,
              ownBuilds: [],
            },);
            expect(outcomes[0]?.verdict,).toBe('failed',);
            expect(outcomes[0]?.reason,).toContain('has no unit test files',);
            expect(world.partRuns,).toStrictEqual([],);
            expect(world.ran.some(function built(line) {
              return line.startsWith('built ',);
            },),).toBe(false,);
          },
        },),
        it({
          name: 'stops each part at the part limit, longer than the slowest file and the part target',
          fn: async () => {
            expect(PART_LIMIT_MILLISECONDS,).toBeGreaterThan(PACKAGE_PART_TARGET_MILLISECONDS,);
            /**
             The command that runs one part again from the checkout root.
             */
            const command = filePartCommandOf({
              folder: 'package/a/core',
              files: ['src/a.unit.test.ts', 'src/b.unit.test.ts',],
            },);
            expect(command,).toBe('pants --no-pantsd run //package/monorepo-task/core-exec:unit.files -- package/a/core/src/a.unit.test.ts package/a/core/src/b.unit.test.ts',);
          },
        },),
      ],
    },),
    describe({
      name: 'the record of a package with several parts',
      children: [
        it({
          name: 'passes the package only when every part passed, names a red part\'s files and command, and carries the whole package to the next push',
          fn: async () => {
            /**
             A stand-in checkout whose package has two parts.
             */
            await using fixture = await fixtureCheckout({
              folder: 'record/core',
              files: ['src/a.unit.test.ts', 'src/b.unit.test.ts',],
            },);
            /**
             One part of that package.
             */
            function partOf(partIndex: number, file: string,): PackageTestWork {
              return {
                folder: fixture.pkg,
                partIndex,
                partCount: 2,
                files: [file,],
                includesOtherWork: partIndex === 1,
                milliseconds: 1_000,
                longestFileMilliseconds: 1_000,
              };
            }
            /**
             A passing run of both parts.
             */
            const passing = worldOf();
            /**
             What became of them.
             */
            const passingOutcomes = await testPackages({
              folders: [fixture.pkg,],
              works: [partOf(1, 'src/a.unit.test.ts',), partOf(2, 'src/b.unit.test.ts',),],
              cwd: fixture.root,
              ...passing.tools,
              ownBuilds: [],
            },);
            expect(summaryLinesOf({ outcomes: passingOutcomes, },)[0],).toBe('1 package(s) passed, 0 red',);
            expect(packageTestsOutputLinesOf({
              outcomes: passingOutcomes,
              shardToken: '',
            },),).toStrictEqual(['record-state=state=0',],);
            /**
             A red second part with a failing assertion.
             */
            const failing = worldOf({
              2: {
                status: 1,
                output: ' AssertionError: expected 1 to equal 2\n',
              },
            },);
            /**
             What became of the two parts.
             */
            const failedOutcomes = await testPackages({
              folders: [fixture.pkg,],
              works: [partOf(1, 'src/a.unit.test.ts',), partOf(2, 'src/b.unit.test.ts',),],
              cwd: fixture.root,
              ...failing.tools,
              ownBuilds: [],
            },);
            /**
             The red part.
             */
            const redOutcome = failedOutcomes.find(function isRed(outcome) {
              return outcome.verdict !== 'passed';
            },);
            /**
             The command for the red part.
             */
            const redCommand = filePartCommandOf({
              folder: fixture.pkg,
              files: ['src/b.unit.test.ts',],
            },);
            expect(redOutcome?.files,).toStrictEqual(['src/b.unit.test.ts',],);
            expect(redOutcome?.redCommands,).toStrictEqual([redCommand,],);
            expect(redOutcome?.failingLines?.some(function namesFiles(line: string,): boolean {
              return line.includes('src/b.unit.test.ts',);
            },),).toBe(true,);
            expect(redOutcome?.reason,).toContain(redCommand,);
            /**
             The run's last lines.
             */
            const summary = summaryLinesOf({ outcomes: failedOutcomes, },);
            expect(summary[0],).toBe('0 package(s) passed, 1 red',);
            expect(summary.some(function namesPart(line: string,): boolean {
              return line.includes('part 2/2',);
            },),).toBe(true,);
            /**
             The record lines of the leg.
             */
            const outputLines = packageTestsOutputLinesOf({
              outcomes: failedOutcomes,
              shardToken: '',
            },);
            expect(outputLines[0],).toBe(`record-state=state=1:${fixture.pkg}`,);
            expect(outputLines[1],).toBe(`repeat=${JSON.stringify([redCommand,],)}`,);
            // The whole package is selected again: merging a green other motor with the red one keeps it red.
            expect(mergePackageRecordStates({
              states: [`state=1:${fixture.pkg}`, 'state=0',],
            },),).toBe(`state=1:${fixture.pkg}`,);
          },
        },),
      ],
    },),
  ],
},);
