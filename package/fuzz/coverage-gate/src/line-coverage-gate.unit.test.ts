/**
 Consumer tests for the line-count coverage gate (generation B).

 Exercises the built package entry the sidecars call,
 against disposable package trees,
 coverage directories,
 and baselines.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { dirname, join, } from 'node:path';
import { pathToFileURL, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { runLineCoverageGate, } from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Summary title the fixture sidecar uses.
 */
const SUMMARY_TITLE = 'fixture fuzz coverage (runtime src files, V8 line coverage):';

/**
 Ranges one fixture script reports.
 */
type FixtureRange = {
  readonly startOffset: number;
  readonly endOffset: number;
  readonly count: number;
};

/**
 Coverage entry for one fixture script.
 */
type FixtureScript = {
  readonly url: string;
  readonly functions: readonly {
    readonly ranges: readonly FixtureRange[];
  }[];
};

/**
 One script entry whose single function has the given ranges.

 @param url - Script URL.

 @param ranges - Function ranges for the script.

 @returns Fixture script entry.
 */
function scriptWithRanges(url: string, ranges: readonly FixtureRange[],): FixtureScript {
  return {
    url,
    functions: [{ ranges, },],
  };
}

/**
 Write a source file under a fixture package.

 @param packageRoot - Fixture package root.

 @param relativePath - Package-relative file path.

 @param content - Source text to write.
 */
async function writePackageFile(packageRoot: string, relativePath: string, content: string,): Promise<void> {
  const path = join(packageRoot, relativePath,);
  await mkdir(
    dirname(path,),
    { recursive: true, },
  );
  await writeFile(path, content,);
}

/**
 Write one `NODE_V8_COVERAGE` JSON file into a fixture coverage directory.

 @param coverageDir - Directory the gate reads.

 @param name - Coverage JSON file name.

 @param scripts - Scripts the coverage file reports.
 */
async function writeCoverageFile({
  coverageDir,
  name,
  scripts,
}: {
  readonly coverageDir: string;
  readonly name: string;
  readonly scripts: readonly FixtureScript[];
},): Promise<void> {
  await writeFile(
    join(
      coverageDir,
      name,
    ),
    JSON.stringify({ result: scripts, },),
  );
}

/**
 Fixture package tree and coverage inputs shared by the line-gate tests.
 */
type LineFixture = {
  readonly coverageDir: string;
  readonly baselinePath: string;
  readonly packageRoot: string;
  readonly subjectEntryUrl: string;
};

/**
 Create a fixture package with target and non-target source files and two
 coverage processes that together cover the expected lines.

 @param root - Disposable fixture directory.

 @returns Paths and entry URL the gate is driven with.
 */
async function createLineFixture(root: string,): Promise<LineFixture> {
  const packageRoot = join(root, 'pkg',);
  const coverageDir = join(root, 'coverage',);
  await mkdir(coverageDir, { recursive: true, },);
  await writePackageFile(packageRoot, 'src/widget.ts', 'a\n\nb\nc\n',);
  await writePackageFile(packageRoot, 'src/partial.ts', 'p\nq\n',);
  await writePackageFile(packageRoot, 'src/blank.ts', '   \n\t\n',);
  await writePackageFile(packageRoot, 'src/widget.test.ts', 't\n',);
  await writePackageFile(packageRoot, 'src/conformance/adapter.ts', 'x\n',);
  await writePackageFile(packageRoot, 'src/data.json', '{}\n',);
  await writePackageFile(join(root, 'other',), 'src/outside.ts', 'y\n',);
  const widgetUrl = pathToFileURL(join(packageRoot, 'src/widget.ts',),).href;
  const partialUrl = pathToFileURL(join(packageRoot, 'src/partial.ts',),).href;
  const blankUrl = pathToFileURL(join(packageRoot, 'src/blank.ts',),).href;
  await writeCoverageFile({
    coverageDir,
    name: 'coverage-1.json',
    scripts: [
      scriptWithRanges(widgetUrl, [
        {
          startOffset: 0,
          endOffset: 7,
          count: 1,
        },
        {
          startOffset: 5,
          endOffset: 6,
          count: 0,
        },
      ],),
      scriptWithRanges(partialUrl, [{
        startOffset: 0,
        endOffset: 1,
        count: 1,
      },],),
      scriptWithRanges(blankUrl, [{
        startOffset: 0,
        endOffset: 1,
        count: 1,
      },],),
      scriptWithRanges(
        pathToFileURL(join(packageRoot, 'src/widget.test.ts',),).href,
        [{
          startOffset: 0,
          endOffset: 1,
          count: 1,
        },],
      ),
      scriptWithRanges(
        pathToFileURL(join(packageRoot, 'src/conformance/adapter.ts',),).href,
        [{
          startOffset: 0,
          endOffset: 1,
          count: 1,
        },],
      ),
      scriptWithRanges(
        pathToFileURL(join(packageRoot, 'src/data.json',),).href,
        [{
          startOffset: 0,
          endOffset: 1,
          count: 1,
        },],
      ),
      scriptWithRanges(
        pathToFileURL(join(root, 'other', 'src', 'outside.ts',),).href,
        [{
          startOffset: 0,
          endOffset: 1,
          count: 1,
        },],
      ),
      scriptWithRanges('node:internal/not-a-file', [{
        startOffset: 0,
        endOffset: 1,
        count: 1,
      },],),
    ],
  },);
  await writeCoverageFile({
    coverageDir,
    name: 'coverage-2.json',
    scripts: [scriptWithRanges(widgetUrl, [{
      startOffset: 5,
      endOffset: 6,
      count: 1,
    },],),],
  },);
  return {
    coverageDir,
    baselinePath: join(root, 'baseline.json',),
    packageRoot,
    subjectEntryUrl: pathToFileURL(join(packageRoot, 'src/index.ts',),).href,
  };
}

//endregion Fixtures

await describe({
  name: 'line coverage gate',
  timeout: 120_000,
  children: [
    //region Command line

    it({
      name: 'rejects missing arguments with the usage error',
      fn: async () => {
        let caught: unknown;
        try {
          await runLineCoverageGate({
            subjectEntryUrl: 'file:///fixture/pkg/src/index.ts',
            summaryTitle: SUMMARY_TITLE,
            nonTargetFragments: ['.test.'],
            argv: ['check',],
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('<check|write>',);
      },
    },),

    it({
      name: 'rejects an unknown mode before reading coverage',
      fn: async () => {
        let caught: unknown;
        try {
          await runLineCoverageGate({
            subjectEntryUrl: 'file:///fixture/pkg/src/index.ts',
            summaryTitle: SUMMARY_TITLE,
            nonTargetFragments: ['.test.'],
            argv: [
              'writ',
              '/absent-coverage',
              '/absent-baseline.json',
            ],
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('unknown mode writ',);
        expect((caught as Error).message,).not.toContain('ENOENT',);
      },
    },),

    //endregion Command line

    //region Coverage projection

    it({
      name: 'unions covered lines across processes and ignores non-target scripts',
      fn: async () => {
        await using fixtureDir = await mkdtempDisposable(join(scratchRoot(), 'line-gate-project-',),);
        const fixture = await createLineFixture(fixtureDir.path,);
        await runLineCoverageGate({
          subjectEntryUrl: fixture.subjectEntryUrl,
          summaryTitle: SUMMARY_TITLE,
          nonTargetFragments: ['/conformance/', '.test.',],
          argv: [
            'write',
            fixture.coverageDir,
            fixture.baselinePath,
          ],
        },);
        const writtenBaseline: unknown = JSON.parse(await readFile(fixture.baselinePath, 'utf8',),);
        expect(writtenBaseline,).toStrictEqual({
          'src/blank.ts': 0,
          'src/partial.ts': 1,
          'src/widget.ts': 3,
        },);
        await runLineCoverageGate({
          subjectEntryUrl: fixture.subjectEntryUrl,
          summaryTitle: SUMMARY_TITLE,
          nonTargetFragments: ['/conformance/', '.test.',],
          argv: [
            'check',
            fixture.coverageDir,
            fixture.baselinePath,
          ],
        },);
      },
    },),

    it({
      name: 'uses each sidecar\'s non-target fragments',
      fn: async () => {
        await using fixtureDir = await mkdtempDisposable(join(scratchRoot(), 'line-gate-fragments-',),);
        const packageRoot = join(fixtureDir.path, 'pkg',);
        const coverageDir = join(fixtureDir.path, 'coverage',);
        await mkdir(coverageDir, { recursive: true, },);
        await writePackageFile(packageRoot, 'src/conformance/adapter.ts', 'x\n',);
        await writeCoverageFile({
          coverageDir,
          name: 'coverage-1.json',
          scripts: [scriptWithRanges(
            pathToFileURL(join(packageRoot, 'src/conformance/adapter.ts',),).href,
            [{
              startOffset: 0,
              endOffset: 1,
              count: 1,
            },],
          ),],
        },);
        const baselinePath = join(fixtureDir.path, 'baseline.json',);
        await runLineCoverageGate({
          subjectEntryUrl: pathToFileURL(join(packageRoot, 'src/index.ts',),).href,
          summaryTitle: SUMMARY_TITLE,
          nonTargetFragments: ['.test.',],
          argv: [
            'write',
            coverageDir,
            baselinePath,
          ],
        },);
        const writtenBaseline: unknown = JSON.parse(await readFile(baselinePath, 'utf8',),);
        expect(writtenBaseline,).toStrictEqual({ 'src/conformance/adapter.ts': 1, },);
        let caught: unknown;
        try {
          await runLineCoverageGate({
            subjectEntryUrl: pathToFileURL(join(packageRoot, 'src/index.ts',),).href,
            summaryTitle: SUMMARY_TITLE,
            nonTargetFragments: ['/conformance/', '.test.',],
            argv: [
              'check',
              coverageDir,
              baselinePath,
            ],
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('No target coverage found',);
      },
    },),

    it({
      name: 'rejects malformed coverage JSON and an empty target projection',
      fn: async () => {
        await using fixtureDir = await mkdtempDisposable(join(scratchRoot(), 'line-gate-malformed-',),);
        const packageRoot = join(fixtureDir.path, 'pkg',);
        const coverageDir = join(fixtureDir.path, 'coverage',);
        await mkdir(coverageDir, { recursive: true, },);
        await writeFile(join(coverageDir, 'coverage-1.json',), JSON.stringify({ notAResult: [], },),);
        let malformed: unknown;
        try {
          await runLineCoverageGate({
            subjectEntryUrl: pathToFileURL(join(packageRoot, 'src/index.ts',),).href,
            summaryTitle: SUMMARY_TITLE,
            nonTargetFragments: ['.test.'],
            argv: [
              'check',
              coverageDir,
              join(fixtureDir.path, 'baseline.json',),
            ],
          },);
        }
        catch (error) {
          malformed = error;
        }
        expect(malformed,).toBeInstanceOf(Error,);
        expect((malformed as Error).message,).toContain('Malformed V8 coverage JSON',);

        await using emptyDir = await mkdtempDisposable(join(scratchRoot(), 'line-gate-empty-',),);
        const emptyPackageRoot = join(emptyDir.path, 'pkg',);
        const emptyCoverageDir = join(emptyDir.path, 'coverage',);
        await mkdir(emptyCoverageDir, { recursive: true, },);
        await writeCoverageFile({
          coverageDir: emptyCoverageDir,
          name: 'coverage-1.json',
          scripts: [scriptWithRanges(
            pathToFileURL(join(emptyPackageRoot, 'src/widget.test.ts',),).href,
            [{
              startOffset: 0,
              endOffset: 1,
              count: 1,
            },],
          ),],
        },);
        let empty: unknown;
        try {
          await runLineCoverageGate({
            subjectEntryUrl: pathToFileURL(join(emptyPackageRoot, 'src/index.ts',),).href,
            summaryTitle: SUMMARY_TITLE,
            nonTargetFragments: ['.test.'],
            argv: [
              'check',
              emptyCoverageDir,
              join(emptyDir.path, 'baseline.json',),
            ],
          },);
        }
        catch (error) {
          empty = error;
        }
        expect(empty,).toBeInstanceOf(Error,);
        expect((empty as Error).message,).toContain('No target coverage found',);
      },
    },),

    //endregion Coverage projection

    //region Check gate

    it({
      name: 'fails when a file regressed or left the projection',
      fn: async () => {
        await using fixtureDir = await mkdtempDisposable(join(scratchRoot(), 'line-gate-regressed-',),);
        const fixture = await createLineFixture(fixtureDir.path,);
        await writeFile(
          fixture.baselinePath,
          JSON.stringify({
            'src/gone.ts': 1,
            'src/partial.ts': 0,
            'src/widget.ts': 4,
          },),
        );
        let caught: unknown;
        try {
          await runLineCoverageGate({
            subjectEntryUrl: fixture.subjectEntryUrl,
            summaryTitle: SUMMARY_TITLE,
            nonTargetFragments: ['/conformance/', '.test.',],
            argv: [
              'check',
              fixture.coverageDir,
              fixture.baselinePath,
            ],
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('Coverage regressed in 2 file(s):',);
        expect((caught as Error).message,).toContain('src/gone.ts: 1 -> 0 covered lines',);
        expect((caught as Error).message,).toContain('src/widget.ts: 4 -> 3 covered lines',);
        expect((caught as Error).message,).toContain(':fuzz.coverage -- --write',);
      },
    },),

    it({
      name: 'names the uncovered lines of each regressed file',
      fn: async () => {
        await using fixtureDir = await mkdtempDisposable(join(scratchRoot(), 'line-gate-uncovered-',),);
        const packageRoot = join(fixtureDir.path, 'pkg',);
        const coverageDir = join(fixtureDir.path, 'coverage',);
        await mkdir(coverageDir, { recursive: true, },);
        await writePackageFile(packageRoot, 'src/widget.ts', 'a\nb\nc\n',);
        await writeCoverageFile({
          coverageDir,
          name: 'coverage-1.json',
          scripts: [scriptWithRanges(
            pathToFileURL(join(packageRoot, 'src/widget.ts',),).href,
            [{
              startOffset: 0,
              endOffset: 1,
              count: 1,
            },],
          ),],
        },);
        const baselinePath = join(fixtureDir.path, 'baseline.json',);
        await writeFile(
          baselinePath,
          JSON.stringify({ 'src/widget.ts': 2, },),
        );
        let caught: unknown;
        try {
          await runLineCoverageGate({
            subjectEntryUrl: pathToFileURL(join(packageRoot, 'src/index.ts',),).href,
            summaryTitle: SUMMARY_TITLE,
            nonTargetFragments: ['.test.'],
            argv: [
              'check',
              coverageDir,
              baselinePath,
            ],
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('src/widget.ts: 2 -> 1 covered lines',);
        expect((caught as Error).message,).toContain('uncovered lines now: 2, 3',);
      },
    },),

    it({
      name: 'fails when the committed baseline is missing',
      fn: async () => {
        await using fixtureDir = await mkdtempDisposable(join(scratchRoot(), 'line-gate-missing-',),);
        const fixture = await createLineFixture(fixtureDir.path,);
        let caught: unknown;
        try {
          await runLineCoverageGate({
            subjectEntryUrl: fixture.subjectEntryUrl,
            summaryTitle: SUMMARY_TITLE,
            nonTargetFragments: ['/conformance/', '.test.',],
            argv: [
              'check',
              fixture.coverageDir,
              join(fixtureDir.path, 'absent-baseline.json',),
            ],
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('ENOENT',);
      },
    },),

    it({
      name: 'fails when the committed baseline is not an object',
      fn: async () => {
        await using fixtureDir = await mkdtempDisposable(join(scratchRoot(), 'line-gate-bad-baseline-',),);
        const fixture = await createLineFixture(fixtureDir.path,);
        await writeFile(fixture.baselinePath, 'null\n',);
        let caught: unknown;
        try {
          await runLineCoverageGate({
            subjectEntryUrl: fixture.subjectEntryUrl,
            summaryTitle: SUMMARY_TITLE,
            nonTargetFragments: ['/conformance/', '.test.',],
            argv: [
              'check',
              fixture.coverageDir,
              fixture.baselinePath,
            ],
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('Malformed baseline JSON: expected an object',);
      },
    },),

    //endregion Check gate
  ],
},);
