/**
 Tests for resolving sample file text beside a scenario, placing it in the
 invented home folder and reading the staged manifest.
 */

import {
  mkdtempDisposable,
  mkdir,
  readFile,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  placeScenarioSampleFiles,
  readStagedSampleFiles,
  resolveScenarioSampleFiles,
  SAMPLE_FILES_MANIFEST_FILE,
  writeSampleFilesManifest,
  type Scenario,
} from '../dist/final/node/index.mjs';

/**
 Builds a scenario that declares an inline sample file and one beside it.

 @returns the sample scenario

 @example
 ```ts
 const scenario = scenarioWithFiles();
 ```
 */
function scenarioWithFiles(): Scenario {
  return {
    name: 'files',
    title: 'Files',
    sampleFiles: [
      { path: 'src/inline.js', content: 'inline text\n', },
      { path: 'src/beside.txt', from: 'files/beside.txt', },
    ],
    steps: [{ kind: 'waitForExit', },],
  };
}

/**
 Calls a manifest reader and returns its error message.

 @param inputDirectory - staged input folder

 @returns error message text
 */
async function manifestFailure(inputDirectory: string,): Promise<string> {
  try {
    await readStagedSampleFiles(inputDirectory,);
    return '';
  }
  catch (error) {
    return (error as Error).message;
  }
}

await describe({
  name: '',
  children: [
    describe({
      name: resolveScenarioSampleFiles.name,
      children: [
        it({
          name: 'reads inline text and a file beside the scenario',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'sample-files-resolve-',),
            );
            const scenarioFilePath = join(directory.path, 'demo.scenario.ts',);
            await mkdir(join(directory.path, 'files',), { recursive: true, },);
            await writeFile(
              join(directory.path, 'files', 'beside.txt',),
              'beside text\n',
              'utf8',
            );
            const resolved = await resolveScenarioSampleFiles({
              scenario: scenarioWithFiles(),
              scenarioFilePath,
            },);
            expect(resolved,).toEqual([
              { path: 'src/inline.js', content: 'inline text\n', },
              { path: 'src/beside.txt', content: 'beside text\n', },
            ],);
          },
        },),
        it({
          name: 'refuses a missing beside file and a source path leaving the scenario folder',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'sample-files-missing-',),
            );
            const scenarioFilePath = join(directory.path, 'demo.scenario.ts',);
            let missing: unknown;
            try {
              await resolveScenarioSampleFiles({
                scenario: scenarioWithFiles(),
                scenarioFilePath,
              },);
            }
            catch (error) {
              missing = error;
            }
            expect((missing as Error).message,).toContain('cannot read sample file');
            expect((missing as Error).message,).toContain('files/beside.txt');
            let escape: unknown;
            try {
              await resolveScenarioSampleFiles({
                scenario: {
                  name: 'escape',
                  title: 'Escape',
                  sampleFiles: [
                    { path: 'a.txt', from: '../outside.txt', },
                  ],
                  steps: [{ kind: 'waitForExit', },],
                },
                scenarioFilePath,
              },);
            }
            catch (error) {
              escape = error;
            }
            expect((escape as Error).message,).toContain('leaves the scenario folder');
          },
        },),
      ],
    },),
    describe({
      name: placeScenarioSampleFiles.name,
      children: [
        it({
          name: 'sets modifiedAt on a sample file and its parent folder',
          fn: async () => {
            await using home = await mkdtempDisposable(
              join(scratchRoot(), 'sample-files-old-',),
            );
            await placeScenarioSampleFiles({
              homeDirectory: home.path,
              files: [
                {
                  path: 'target/verification/test-old-1/log.txt',
                  content: 'old record\n',
                  modifiedAt: '2026-01-01T00:00:00Z',
                },
              ],
            },);
            /**
             Time the sample file and its parent folder must carry.
             */
            const expected = Date.parse('2026-01-01T00:00:00Z',);
            /**
             Record file placed in the invented home.
             */
            const file = await stat(
              join(
                home.path,
                'target',
                'verification',
                'test-old-1',
                'log.txt',
              ),
            );
            /**
             Parent folder holding that record file.
             */
            const folder = await stat(
              join(home.path, 'target', 'verification', 'test-old-1',),
            );
            expect(file.mtimeMs,).toBe(expected,);
            expect(folder.mtimeMs,).toBe(expected,);
          },
        },),
        it({
          name: 'creates parent folders and writes writable files under the invented home',
          fn: async () => {
            await using home = await mkdtempDisposable(
              join(scratchRoot(), 'sample-files-home-',),
            );
            await placeScenarioSampleFiles({
              homeDirectory: home.path,
              files: [
                { path: 'src/server.js', content: 'server\n', },
                { path: 'note.txt', content: 'note\n', },
              ],
            },);
            expect(
              await readFile(join(home.path, 'src', 'server.js',), 'utf8',),
            ).toBe('server\n',);
            expect(
              await readFile(join(home.path, 'note.txt',), 'utf8',),
            ).toBe('note\n',);
            await writeFile(join(home.path, 'note.txt',), 'edited\n', 'utf8',);
            expect(
              await readFile(join(home.path, 'note.txt',), 'utf8',),
            ).toBe('edited\n',);
            let escape: unknown;
            try {
              await placeScenarioSampleFiles({
                homeDirectory: home.path,
                files: [{ path: '../outside.txt', content: 'x', },],
              },);
            }
            catch (error) {
              escape = error;
            }
            expect((escape as Error).message,).toContain('home folder');
          },
        },),
      ],
    },),
    describe({
      name: writeSampleFilesManifest.name,
      children: [
        it({
          name: 'round-trips resolved sample files through the staged manifest',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'sample-files-manifest-',),
            );
            await writeSampleFilesManifest({
              inputDirectory: directory.path,
              files: [
                {
                  path: 'src/a.js',
                  content: 'a\n',
                  modifiedAt: '2026-01-01T00:00:00Z',
                },
              ],
            },);
            expect(await readStagedSampleFiles(directory.path,),).toEqual([
              {
                path: 'src/a.js',
                content: 'a\n',
                modifiedAt: '2026-01-01T00:00:00Z',
              },
            ],);
          },
        },),
      ],
    },),
    describe({
      name: readStagedSampleFiles.name,
      children: [
        it({
          name: 'refuses a missing or malformed manifest and unsafe entries',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'sample-files-bad-manifest-',),
            );
            expect(
              await manifestFailure(directory.path,),
            ).toContain('cannot read staged sample files manifest');
            const manifestPath = join(
              directory.path,
              SAMPLE_FILES_MANIFEST_FILE,
            );
            const cases: readonly (readonly [string, string])[] = [
              ['not-json', 'not JSON'],
              ['{}', 'must be an array'],
              ['[null]', 'must be an object'],
              ['[{"path":1,"content":"x"}]', 'path must be a string'],
              ['[{"path":"a.txt"}]', 'content must be a string'],
              ['[{"path":"../escape.txt","content":"x"}]', 'home folder'],
            ];
            for (const [text, expected,] of cases) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- each case rewrites one manifest before reading it.
              await writeFile(manifestPath, text, 'utf8',);
              /* oxlint-disable eslint/no-await-in-loop -- reads the manifest written for this case. */
              /**
               Error message from this manifest case.
               */
              const failure = await manifestFailure(directory.path,);
              /* oxlint-enable eslint/no-await-in-loop */
              expect(failure,).toContain(expected,);
            }
          },
        },),
      ],
    },),
  ],
},);
