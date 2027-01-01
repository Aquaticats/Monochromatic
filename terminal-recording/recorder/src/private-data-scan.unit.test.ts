/**
 Tests for the private-data scan with planted values.
 */

import {
  access,
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  scratchRoot,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  assertNoPrivateData,
  defaultHostPrivateValues,
  describePrivateDataFindings,
  recordScenarioToReadme,
  scanCastText,
  validateReadmeCastPath,
  writeScannedCast,
  type RecordingEnvironment,
} from '../dist/final/node/index.mjs';

/**
 Built cast text with one event per line.

 @param lines - text placed into separate output events

 @returns cast text
 */
function castWithLines(lines: readonly string[],): string {
  const header = JSON.stringify({
    version: 3,
    term: { cols: 100, rows: 30, type: 'xterm-256color', },
    timestamp: 100,
    title: 'Demo',
    env: { USER: 'recorder', },
  },);
  const events = lines.map(function toEvent(line,): string {
    return JSON.stringify([0.1, 'o', `${line}\n`,],);
  },);
  return [header, ...events,].join('\n',);
}

/**
 A made-up credential-shaped token for the planted scan test.

 @returns a string matching the GitHub token shape without being a real token
 */
function plantedToken(): string {
  return `ghp_${'A'.repeat(30,)}${'B'.repeat(6,)}`;
}

/**
 Checks whether a path exists.

 @param path - file to check
 @returns whether access succeeded
 */
async function exists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if ((Error.isError(error,)) && ('code' in error) && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

await describe({
  name: '',
  children: [
    describe({
      name: scanCastText.name,
      children: [
        it({
          name: 'finds a value that a color change or the end of an output event cuts in two',
          fn: async () => {
            const host = 'PLANTED-HOST-NAME-7';
            const options = {
              forbiddenValues: [{ label: 'host name', value: host, },],
              allowedHomePaths: ['/home/recorder',],
            };
            const header = '{"version":3}';
            const colored = [header, JSON.stringify([0, 'o', 'on PLANTED-\u001B[1mHOST-NAME-7\u001B[0m\r\n',],),].join('\n',);
            const cut = [
              header,
              JSON.stringify([0, 'o', 'on PLANTED-HO',],),
              JSON.stringify([0, 'o', 'ST-NAME-7\r\nnext',],),
            ].join('\n',);
            const apart = [header, JSON.stringify([0, 'o', 'PLANTED-HOST\r\n-NAME-7',],),].join('\n',);
            const linesFound = [colored, cut, apart,].map((text,) =>
              scanCastText({ text, options, },).map(({ kind, line, },) => `${kind} ${String(line,)}`)
            );
            expect(linesFound,).toStrictEqual([['forbidden-value 2',], ['forbidden-value 3',], [],],);
          },
        },),
        it({
          name: 'finds planted host values, home paths and secrets without echoing them',
          fn: async () => {
            const token = plantedToken();
            const plantedHost = 'PLANTED-HOST-NAME-7';
            const text = castWithLines([
              'host is PLANTED-HOST-NAME-7',
              'home is /home/planted-person/work',
              'other home /Users/planted-person',
              `token ${token}`,
              '-----BEGIN OPENSSH PRIVATE KEY-----',
            ],);
            const findings = scanCastText({
              text,
              options: {
                forbiddenValues: [
                  { label: 'host name', value: plantedHost, },
                ],
                allowedHomePaths: ['/home/recorder',],
              },
            },);
            expect(findings.map(function kindOf(finding,) {
              return finding.kind;
            },),).toEqual([
              'forbidden-value',
              'home-path',
              'home-path',
              'secret',
              'secret',
            ],);
            expect(findings[0],).toMatchObject({
              kind: 'forbidden-value',
              line: 2,
            },);
            expect(findings[1],).toMatchObject({
              kind: 'home-path',
              line: 3,
            },);
            expect(findings[2],).toMatchObject({
              kind: 'home-path',
              line: 4,
            },);
            const description = describePrivateDataFindings({
              findings,
              sourceName: 'demo.cast',
            },);
            expect(description,).toContain('demo.cast: line 2: forbidden-value',);
            expect(description,).toContain('host name',);
            expect(description,).not.toContain(plantedHost,);
            expect(description,).not.toContain(token,);
            expect(description,).not.toContain('/home/planted-person',);
          },
        },),
        it({
          name: 'also forbids the host boot id without hyphens',
          fn: async () => {
            const values = await defaultHostPrivateValues();
            const bootId = values.find(function isBootId(entry,): boolean {
              return entry.label === 'host boot id';
            },);
            if ((bootId === undefined) || (!bootId.value.includes('-',)))
              return;
            const bare = values.find(function isBareBootId(entry,): boolean {
              return entry.label === 'host boot id without hyphens';
            },);
            expect(bare?.value,).toBe(bootId.value.replaceAll('-', '',),);
            const findings = scanCastText({
              text: castWithLines([`session bootid=${bare?.value ?? ''}`,],),
              options: {
                forbiddenValues: bare === undefined ? [] : [bare,],
              },
            },);
            expect(findings,).toHaveLength(1,);
            expect(findings[0]?.kind,).toBe('forbidden-value',);
          },
        },),
        it({
          name: 'accepts the invented recording home and a clean cast',
          fn: async () => {
            const findings = scanCastText({
              text: castWithLines([
                'recorder@recording:~$ echo hello',
                'hello',
                '/home/recorder',
              ],),
              options: {
                forbiddenValues: [
                  { label: 'host name', value: 'PLANTED-HOST-NAME-7', },
                ],
              },
            },);
            expect(findings,).toEqual([],);
          },
        },),
        it({
          name: 'accepts the invented home before sentence punctuation and still finds another home',
          fn: async () => {
            const findings = scanCastText({
              text: castWithLines([
                'warning: workspace at /home/recorder.',
                'other home is /home/planted-person.',
                'dotted home is /home/planted.person',
              ],),
              options: {
                allowedHomePaths: ['/home/recorder',],
              },
            },);
            expect(findings.map(function lineOf(finding,) {
              return finding.line;
            },),).toEqual([
              3,
              4,
            ],);
            expect(findings.every(function isHomePath(finding,): boolean {
              return finding.kind === 'home-path';
            },),).toBe(true,);
          },
        },),
        it({
          name: 'throws PrivateDataError with a line reference and no matched value',
          fn: async () => {
            const text = castWithLines(['secret PLANTED-VALUE-42',],);
            let caught: unknown;
            try {
              assertNoPrivateData({
                text,
                options: {
                  forbiddenValues: [
                    { label: 'host name', value: 'PLANTED-VALUE-42', },
                  ],
                },
                sourceName: 'demo.cast',
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            const {message} = (caught as Error);
            expect(message,).toContain('line 2: forbidden-value',);
            expect(message,).not.toContain('PLANTED-VALUE-42',);
          },
        },),
      ],
    },),
    describe({
      name: writeScannedCast.name,
      children: [
        it({
          name: 'leaves the destination untouched when a planted value is found',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'scan-write-',),);
            const destination = join(directory.path, 'clean.cast',);
            let caught: unknown;
            try {
              await writeScannedCast({
                text: castWithLines(['/home/planted-person',],),
                destinationPath: destination,
                options: {
                  forbiddenValues: [],
                  allowedHomePaths: ['/home/recorder',],
                },
                sourceName: 'clean.cast',
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect(await exists(destination,),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: recordScenarioToReadme.name,
      children: [
        it({
          name: 'validates cast paths under asset/readme and .cast',
          fn: async () => {
            expect(validateReadmeCastPath('/repo/pkg/asset/readme/demo.cast',),)
              .toBe('/repo/pkg/asset/readme/demo.cast',);
            const failures: string[] = [];
            for (const path of [
              '/repo/pkg/demo.cast',
              '/repo/pkg/asset/demo.cast',
              '/repo/pkg/asset/readme/demo.txt',
              '/repo/pkg/asset/readme/.cast',
            ]) {
              try {
                validateReadmeCastPath(path,);
              }
              catch (error) {
                failures.push(caughtValueText(error,),);
              }
            }
            expect(failures,).toHaveLength(4,);
            expect(failures[0],).toContain('asset/readme',);
          },
        },),
        it({
          name: 'records through an environment seam and scans the cast before writing',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'record-flow-',),);
            const scenarioPath = join(directory.path, 'scenario.ts',);
            await writeFile(
              scenarioPath,
              `export default {\n  name: 'fake',\n  title: 'Fake',\n  steps: [{ kind: 'waitForExit' }],\n};\n`,
              'utf8',
            );
            const cliPath = join(directory.path, 'cli.mjs',);
            await writeFile(cliPath, '// fake built CLI\n', 'utf8',);
            const environment: RecordingEnvironment = {
              name: 'fake',
              async recordScenario(request,): Promise<{
                readonly castPath: string;
                readonly imageReference: string;
              }> {
                const castPath = join(
                  request.stagingDirectory,
                  'output',
                  request.castFileName,
                );
                await mkdir(join(request.stagingDirectory, 'output',), { recursive: true, },);
                await writeFile(
                  castPath,
                  castWithLines(['recorder@recording:~$ ', '/home/planted-person',],),
                  'utf8',
                );
                return {
                  castPath,
                  imageReference: 'fake-image@sha256:0',
                };
              },
            };
            const destination = join(
              directory.path,
              'pkg',
              'asset',
              'readme',
              'demo.cast',
            );
            let caught: unknown;
            try {
              await recordScenarioToReadme({
                shell: 'zsh',
                scenarioFilePath: scenarioPath,
                cliExecutablePath: cliPath,
                commandName: 'demo',
                outputPath: destination,
                recorderBundlePath: cliPath,
                environment,
                scanOptions: {
                  forbiddenValues: [],
                  allowedHomePaths: ['/home/recorder',],
                },
                stagingRoot: join(directory.path, 'staging',),
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('private data found',);
            expect(await exists(destination,),).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
