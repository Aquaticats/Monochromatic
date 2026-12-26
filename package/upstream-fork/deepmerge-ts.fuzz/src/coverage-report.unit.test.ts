/**
 Unit tests for the deepmerge-ts coverage-reachability gate.

 Each case drives the built coverage directory and baseline through `runGate`,
 covering the target file's installed `dist` with one whole-file range so the
 measured coverage equals every code line. The baseline then pins either the
 same version or an older one above, at, or below that measured floor.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  readFile,
  realpath,
  writeFile,
} from 'node:fs/promises';
import { dirname, join, } from 'node:path';
import {
  fileURLToPath,
  pathToFileURL,
} from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  CoverageGateError,
  runGate,
} from './coverage-report.ts';
import { codeLineCount, } from './coverage-v8.ts';

//region Fixtures

/**
 One line of coverage difference between a baseline and the measured counts.
 */
const ONE_LINE = 1;

/**
 Version label for a baseline written by another deepmerge-ts release.
 */
const OTHER_VERSION = 'older-than-installed';

/**
 Baseline shape another fuzz package keeps: covered-function counts by source path.
 */
const OTHER_LIBRARY_BASELINE = { 'src/index.ts': ONE_LINE, };

/**
 Paths and measured counts shared by the gate tests.
 */
type GateFixture = {
  readonly baselinePath: string;
  readonly codeLines: number;
  readonly coverageDir: string;
  readonly installedVersion: string;
};

/**
 Create a coverage directory whose whole-file range covers every code line of
 the installed deepmerge-ts target.

 @param root - Disposable fixture directory.

 @returns Gate inputs and the installed target's version and code line count.
 */
async function createGateFixture(root: string,): Promise<GateFixture> {
  /**
   Coverage directory the gate reads.
   */
  const coverageDir = join(root, 'coverage',);
  await mkdir(coverageDir, { recursive: true, },);
  /**
   Entry URL `deepmerge-ts` resolves to.
   */
  const entryUrl = import.meta.resolve('deepmerge-ts',);
  /**
   Real path of the installed target.
   */
  const targetPath = await realpath(fileURLToPath(entryUrl,),);
  /**
   Target source text.
   */
  const source = await readFile(targetPath, 'utf8',);
  /**
   Manifest beside the target.
   */
  const manifest: unknown = JSON.parse(await readFile(
    join(
      dirname(targetPath,),
      '..',
      'package.json',
    ),
    'utf8',
  ),);
  if (((typeof manifest) !== 'object') || (manifest === null))
    throw new Error(`deepmerge-ts manifest beside ${targetPath} is not an object`,);
  /**
   Installed deepmerge-ts version.
   */
  const installedVersion: unknown = Reflect.get(
    manifest,
    'version',
  );
  if ((typeof installedVersion) !== 'string')
    throw new Error(`deepmerge-ts manifest beside ${targetPath} has no version`,);
  await writeFile(
    join(coverageDir, 'coverage.json',),
    JSON.stringify({
      result: [{
        functions: [{
          functionName: '',
          ranges: [{
            count: 1,
            endOffset: source.length,
            startOffset: 0,
          },],
        },],
        url: pathToFileURL(targetPath,)
          .href,
      },],
    },),
  );
  return {
    baselinePath: join(root, 'coverage-baseline.json',),
    codeLines: codeLineCount(source,),
    coverageDir,
    installedVersion,
  };
}

/**
 Run the gate's check mode against a baseline and return what it threw.

 @param fixture - Gate inputs for the case.

 @param baseline - Baseline JSON the gate reads.

 @returns The thrown error, or undefined when the gate passed.
 */
async function checkAgainst({
  baseline,
  fixture,
}: {
  readonly baseline: unknown;
  readonly fixture: GateFixture;
},): Promise<unknown> {
  await writeFile(fixture.baselinePath, JSON.stringify(baseline,),);
  try {
    await runGate({
      baselinePath: fixture.baselinePath,
      coverageDir: fixture.coverageDir,
      mode: 'check',
    },);
    return undefined;
  }
  catch (error) {
    return error;
  }
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: runGate.name,
      children: [
        it({
          name: 'same version equal coverage passes',
          fn: async () => {
            await using fixtureDir = await mkdtempDisposable(join(scratchRoot(), 'deepmerge-gate-same-equal-',),);
            const fixture = await createGateFixture(fixtureDir.path,);
            const error = await checkAgainst({
              baseline: {
                codeLines: fixture.codeLines,
                coveredLines: fixture.codeLines,
                version: fixture.installedVersion,
              },
              fixture,
            },);
            expect(error,).toBeUndefined();
          },
        },),
        it({
          name: 'same version better coverage passes and reports growth',
          fn: async () => {
            await using fixtureDir = await mkdtempDisposable(join(scratchRoot(), 'deepmerge-gate-same-better-',),);
            const fixture = await createGateFixture(fixtureDir.path,);
            const error = await checkAgainst({
              baseline: {
                codeLines: fixture.codeLines,
                coveredLines: fixture.codeLines - ONE_LINE,
                version: fixture.installedVersion,
              },
              fixture,
            },);
            expect(error,).toBeUndefined();
          },
        },),
        it({
          name: 'same version worse coverage fails with the counts',
          fn: async () => {
            await using fixtureDir = await mkdtempDisposable(join(scratchRoot(), 'deepmerge-gate-same-worse-',),);
            const fixture = await createGateFixture(fixtureDir.path,);
            /**
             Count the regressed baseline asks for.
             */
            const baselineCovered = fixture.codeLines + ONE_LINE;
            const error = await checkAgainst({
              baseline: {
                codeLines: fixture.codeLines,
                coveredLines: baselineCovered,
                version: fixture.installedVersion,
              },
              fixture,
            },);
            expect(error,).toBeInstanceOf(CoverageGateError,);
            expect((error as Error).message,).toContain(
              `Covered lines fell from ${String(baselineCovered,)} to ${String(fixture.codeLines,)}`,
            );
          },
        },),
        it({
          name: 'new version equal coverage passes without a person',
          fn: async () => {
            await using fixtureDir = await mkdtempDisposable(join(scratchRoot(), 'deepmerge-gate-new-equal-',),);
            const fixture = await createGateFixture(fixtureDir.path,);
            const error = await checkAgainst({
              baseline: {
                codeLines: fixture.codeLines,
                coveredLines: fixture.codeLines,
                version: OTHER_VERSION,
              },
              fixture,
            },);
            expect(error,).toBeUndefined();
          },
        },),
        it({
          name: 'new version better coverage passes without a person',
          fn: async () => {
            await using fixtureDir = await mkdtempDisposable(join(scratchRoot(), 'deepmerge-gate-new-better-',),);
            const fixture = await createGateFixture(fixtureDir.path,);
            const error = await checkAgainst({
              baseline: {
                codeLines: fixture.codeLines,
                coveredLines: fixture.codeLines - ONE_LINE,
                version: OTHER_VERSION,
              },
              fixture,
            },);
            expect(error,).toBeUndefined();
          },
        },),
        it({
          name: 'new version worse coverage fails and names both versions',
          fn: async () => {
            await using fixtureDir = await mkdtempDisposable(join(scratchRoot(), 'deepmerge-gate-new-worse-',),);
            const fixture = await createGateFixture(fixtureDir.path,);
            /**
             Count the old baseline floor asks for, above the new version's coverage.
             */
            const baselineCovered = fixture.codeLines + ONE_LINE;
            const error = await checkAgainst({
              baseline: {
                codeLines: fixture.codeLines,
                coveredLines: baselineCovered,
                version: OTHER_VERSION,
              },
              fixture,
            },);
            expect(error,).toBeInstanceOf(CoverageGateError,);
            expect((error as Error).message,).toContain(`deepmerge-ts@${OTHER_VERSION}`,);
            expect((error as Error).message,).toContain(`installed is ${fixture.installedVersion}`,);
            expect((error as Error).message,).toContain(
              `covered lines fell from ${String(baselineCovered,)} to ${String(fixture.codeLines,)}`,
            );
            expect((error as Error).message,).toContain('--write',);
          },
        },),
        it({
          name: 'a baseline for another library is refused',
          fn: async () => {
            await using fixtureDir = await mkdtempDisposable(join(scratchRoot(), 'deepmerge-gate-other-library-',),);
            const fixture = await createGateFixture(fixtureDir.path,);
            const error = await checkAgainst({
              baseline: OTHER_LIBRARY_BASELINE,
              fixture,
            },);
            expect(error,).toBeInstanceOf(CoverageGateError,);
            expect((error as Error).message,).toContain('is not a coverage baseline',);
          },
        },),
      ],
    },),
  ],
},);
