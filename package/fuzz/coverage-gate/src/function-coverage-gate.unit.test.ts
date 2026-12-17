/**
 Consumer tests for the function-count coverage gate (generation A).

 Exercises the built package entry the sidecars call,
 against disposable coverage directories and baselines.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { runFunctionCoverageGate, } from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Repository-relative subject package the fixture gates.
 */
const SUBJECT_PACKAGE_PATH = 'package/fixture/widget';

/**
 Real-looking `file://` URL for a source file under the fixture subject.
 */
function sourceUrl(relativePath: string,): string {
  return pathToFileURL(join(
    '/repo',
    'package',
    'fixture',
    'widget',
    'src',
    relativePath,
  ),)
    .href;
}

/**
 Coverage entry for one script.
 */
type FixtureScript = {
  readonly url: string;
  readonly functions: readonly {
    readonly ranges: readonly {
      readonly count: number;
    }[];
  }[];
};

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
 Script whose whole-function range executed or not.

 @param url - Script URL.

 @param executed - Execution count for its one function range.

 @returns Fixture script entry.
 */
function scriptWithOneFunction(url: string, executed: number,): FixtureScript {
  return {
    url,
    functions: [{ ranges: [{ count: executed, },], },],
  };
}

//endregion Fixtures

await describe({
  name: 'function coverage gate',
  timeout: 120_000,
  children: [
    //region Command line

    it({
      name: 'rejects missing arguments with the usage error',
      fn: async () => {
        let caught: unknown;
        try {
          await runFunctionCoverageGate({
            subjectPackagePath: SUBJECT_PACKAGE_PATH,
            excludedSourcePaths: [],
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
          await runFunctionCoverageGate({
            subjectPackagePath: SUBJECT_PACKAGE_PATH,
            excludedSourcePaths: [],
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

    it({
      name: 'rejects a projection that matched no package source file',
      fn: async () => {
        await using fixtureDir = await mkdtempDisposable(join(scratchRoot(), 'function-gate-empty-',),);
        const coverageDir = join(fixtureDir.path, 'coverage',);
        await mkdir(coverageDir, { recursive: true, },);
        await writeCoverageFile({
          coverageDir,
          name: 'coverage-1.json',
          scripts: [scriptWithOneFunction('node:internal/not-a-file', 1,),],
        },);
        let caught: unknown;
        try {
          await runFunctionCoverageGate({
            subjectPackagePath: SUBJECT_PACKAGE_PATH,
            excludedSourcePaths: [],
            argv: [
              'check',
              coverageDir,
              join(fixtureDir.path, 'baseline.json',),
            ],
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('matched no package source files',);
      },
    },),

    //endregion Command line

    //region Target projection

    it({
      name: 'keeps the maximum function count per target and drops non-target scripts',
      fn: async () => {
        await using fixtureDir = await mkdtempDisposable(join(scratchRoot(), 'function-gate-project-',),);
        const coverageDir = join(fixtureDir.path, 'coverage',);
        const baselinePath = join(fixtureDir.path, 'baseline.json',);
        await mkdir(coverageDir, { recursive: true, },);
        await writeCoverageFile({
          coverageDir,
          name: 'coverage-1.json',
          scripts: [
            scriptWithOneFunction(sourceUrl('widget.ts',), 1,),
            scriptWithOneFunction('file:///elsewhere/package/other/src/other.ts', 1,),
            scriptWithOneFunction(sourceUrl('widget.test.ts',), 1,),
            scriptWithOneFunction(sourceUrl('widget.bench.ts',), 1,),
            scriptWithOneFunction(sourceUrl('bench/probe.ts',), 1,),
            scriptWithOneFunction(sourceUrl('fuzz/probe.ts',), 1,),
            scriptWithOneFunction(sourceUrl('conformance/probe.ts',), 1,),
            scriptWithOneFunction(sourceUrl('test-support.ts',), 1,),
            {
              url: sourceUrl('widget.ts',),
              functions: [
                { ranges: [{ count: 1, },], },
                { ranges: [{ count: 0, },], },
                { ranges: [{ count: 1, },], },
              ],
            },
          ],
        },);
        await writeCoverageFile({
          coverageDir,
          name: 'coverage-2.json',
          scripts: [{
            url: sourceUrl('widget.ts',),
            functions: [
              { ranges: [{ count: 1, },], },
              { ranges: [{ count: 1, },], },
            ],
          },],
        },);
        await runFunctionCoverageGate({
          subjectPackagePath: SUBJECT_PACKAGE_PATH,
          excludedSourcePaths: ['test-support.ts',],
          argv: [
            'write',
            coverageDir,
            baselinePath,
          ],
        },);
        const writtenBaseline: unknown = JSON.parse(await readFile(baselinePath, 'utf8',),);
        expect(writtenBaseline,).toStrictEqual({ 'widget.ts': 2, },);
        await runFunctionCoverageGate({
          subjectPackagePath: SUBJECT_PACKAGE_PATH,
          excludedSourcePaths: ['test-support.ts',],
          argv: [
            'check',
            coverageDir,
            baselinePath,
          ],
        },);
      },
    },),

    //endregion Target projection

    //region Check gate

    it({
      name: 'fails when a file regressed or left the projection',
      fn: async () => {
        await using fixtureDir = await mkdtempDisposable(join(scratchRoot(), 'function-gate-regressed-',),);
        const coverageDir = join(fixtureDir.path, 'coverage',);
        const baselinePath = join(fixtureDir.path, 'baseline.json',);
        await mkdir(coverageDir, { recursive: true, },);
        await writeCoverageFile({
          coverageDir,
          name: 'coverage-1.json',
          scripts: [scriptWithOneFunction(sourceUrl('widget.ts',), 1,),],
        },);
        await writeFile(
          baselinePath,
          JSON.stringify({
            'gone.ts': 1,
            'widget.ts': 2,
          },),
        );
        let caught: unknown;
        try {
          await runFunctionCoverageGate({
            subjectPackagePath: SUBJECT_PACKAGE_PATH,
            excludedSourcePaths: [],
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
        expect((caught as Error).message,).toContain('coverage regressed:',);
        expect((caught as Error).message,).toContain('gone.ts: 0 < baseline 1',);
        expect((caught as Error).message,).toContain('widget.ts: 1 < baseline 2',);
      },
    },),

    it({
      name: 'fails when the committed baseline is missing',
      fn: async () => {
        await using fixtureDir = await mkdtempDisposable(join(scratchRoot(), 'function-gate-missing-',),);
        const coverageDir = join(fixtureDir.path, 'coverage',);
        await mkdir(coverageDir, { recursive: true, },);
        await writeCoverageFile({
          coverageDir,
          name: 'coverage-1.json',
          scripts: [scriptWithOneFunction(sourceUrl('widget.ts',), 1,),],
        },);
        let caught: unknown;
        try {
          await runFunctionCoverageGate({
            subjectPackagePath: SUBJECT_PACKAGE_PATH,
            excludedSourcePaths: [],
            argv: [
              'check',
              coverageDir,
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

    //endregion Check gate
  ],
},);
