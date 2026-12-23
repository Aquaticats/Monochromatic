/**
 Scenario validation, key names, source sentence checks and the check command.
 */

import {
  mkdir,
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
import {
  usingTempDirectory,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  main,
} from './cli.ts';
import {
  namedKeyOf,
  typeKeyOf,
} from './keys.ts';
import {
  ScenarioError,
} from './errors.ts';
import {
  validateScenario,
} from './scenario-validation.ts';
import {
  checkScenarioSentences,
  describeSentenceCheck,
  discoverScenarioPaths,
  isTestFileName,
  resolveSourceFolder,
  videoPathOfScenario,
} from './source-check.ts';

/**
 One sentence standing in the invented source.
 */
const PRESENT_SENTENCE = 'Firewall is on for this profile';

/**
 One sentence after the invented source was reworded.
 */
const REWORDED_SENTENCE = 'Firewall is off for this profile';

/**
 Scenario path used in checks.
 */
const SCENARIO_PATH = 'package/demo/cli/asset/readme/videos/demo.scenario.ts';

/**
 Writes an invented repository root with one source file.

 @param root - scratch folder

 @param sourceText - text of the invented tool source

 @returns repository root
 */
async function makeSource(root: string, sourceText: string,): Promise<string> {
  const sourceFolder = join(root, 'package/demo/cli/src',);
  await mkdir(sourceFolder, { recursive: true, },);
  await writeFile(join(sourceFolder, 'tool.ts',), sourceText,);
  return root;
}

/**
 Valid small scenario object.

 @returns scenario value
 */
function scenarioValue() {
  return {
    name: 'demo',
    sentences: [PRESENT_SENTENCE,],
    sourceFolder: 'package/demo/cli/src',
    steps: [{ kind: 'type', text: 'demo', },],
  };
}

/**
 Collects output lines from one CLI run.

 @returns captured stdout and stderr arrays
 */
function captureWriters() {
  const out: string[] = [];
  const err: string[] = [];
  return { out, err, };
}

await describe({
  name: '',
  children: [
    describe({
      name: validateScenario.name,
      children: [
        it({
          name: 'accepts a scenario with one sentence and a type step',
          fn: async () => {
            const scenario = validateScenario(scenarioValue(),);
            expect(scenario.name,).toBe('demo',);
            expect(scenario.sentences,).toStrictEqual([PRESENT_SENTENCE,],);
          },
        },),
        it({
          name: 'refuses a scenario that lists no sentence',
          fn: async () => {
            let caught: unknown;
            try {
              validateScenario({ ...scenarioValue(), sentences: [], },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(ScenarioError,);
            expect((caught as Error).message,).toContain('must list at least one sentence',);
          },
        },),
        it({
          name: 'refuses unknown step kinds and unknown keys',
          fn: async () => {
            for (const steps of [
              [{ kind: 'bogus', },],
              [{ kind: 'key', key: 'Bogus', },],
            ]) {
              let caught: unknown;
              try {
                validateScenario({ ...scenarioValue(), steps, },);
              }
              catch (error) {
                caught = error;
              }
              expect(caught,).toBeInstanceOf(ScenarioError,);
            }
          },
        },),
        it({
          name: 'accepts every step kind',
          fn: async () => {
            const scenario = validateScenario({
              ...scenarioValue(),
              pushFiles: [{ hostPath: 'demo.ps1', guestPath: String.raw`C:\demo.ps1`, },],
              commands: ['Write-Output ready',],
              typeIntervalMs: 10,
              steps: [
                { kind: 'type', text: 'a', enter: false, },
                { kind: 'key', key: 'Left', repeat: 2, },
                { kind: 'wait', ms: 10, },
                { kind: 'waitUntilCommand', command: 'echo ready', contains: 'ready', timeoutMs: 1_000, },
                { kind: 'waitUntilScreenStable', stableMs: 100, timeoutMs: 1_000, },
              ],
            },);
            expect(scenario.steps,).toHaveLength(5,);
          },
        },),
      ],
    },),
    describe({
      name: 'keys',
      children: [
        it({
          name: 'maps letters, digits and punctuation to QEMU names',
          fn: async () => {
            expect(typeKeyOf('a',),).toBe('a',);
            expect(typeKeyOf('A',),).toBe('shift-a',);
            expect(typeKeyOf('7',),).toBe('7',);
            expect(typeKeyOf(':',),).toBe('shift-semicolon',);
            expect(typeKeyOf('\\',),).toBe('backslash',);
            expect(namedKeyOf('Enter',),).toBe('ret',);
            expect(namedKeyOf('Left',),).toBe('left',);
          },
        },),
        it({
          name: 'refuses a character QEMU cannot type',
          fn: async () => {
            expect(() => typeKeyOf('\n',),).toThrow('cannot type',);
            expect(() => namedKeyOf('Bogus',),).toThrow('unknown key',);
          },
        },),
      ],
    },),
    describe({
      name: 'source checks',
      children: [
        it({
          name: 'matches when the sentence stands in a source file',
          fn: async () => {
            await using scratch = await usingTempDirectory({ prefix: 'video-source-match-', },);
            const root = await makeSource(scratch.path, `export const message = '${PRESENT_SENTENCE}';`,);
            const scenario = validateScenario(scenarioValue(),);
            const check = await checkScenarioSentences({
              repositoryRoot: root,
              scenario,
              scenarioPath: SCENARIO_PATH,
            },);
            expect(check.kind,).toBe('match',);
            expect(describeSentenceCheck(check,),).toBe('match: package/demo/cli/asset/readme/videos/demo.mp4',);
          },
        },),
        it({
          name: 'reports outdated with the missing sentence when source was reworded',
          fn: async () => {
            await using scratch = await usingTempDirectory({ prefix: 'video-source-outdated-', },);
            const root = await makeSource(scratch.path, `export const message = '${REWORDED_SENTENCE}';`,);
            const scenario = validateScenario(scenarioValue(),);
            const check = await checkScenarioSentences({
              repositoryRoot: root,
              scenario,
              scenarioPath: SCENARIO_PATH,
            },);
            expect(check.kind,).toBe('outdated',);
            if (check.kind === 'outdated') {
              expect(check.missing,).toStrictEqual([PRESENT_SENTENCE,],);
            }
            expect(describeSentenceCheck(check,),).toContain('outdated: package/demo/cli/asset/readme/videos/demo.mp4',);
            expect(describeSentenceCheck(check,),).toContain(JSON.stringify(PRESENT_SENTENCE,),);
          },
        },),
        it({
          name: 'leaves test files out of the source check',
          fn: async () => {
            await using scratch = await usingTempDirectory({ prefix: 'video-source-tests-', },);
            const root = await makeSource(scratch.path, 'export const other = 1;',);
            const testFolder = join(root, 'package/demo/cli/src/tests',);
            await mkdir(testFolder, { recursive: true, },);
            await writeFile(join(testFolder, 'tool.test.ts',), `export const x = '${PRESENT_SENTENCE}';`,);
            await writeFile(join(root, 'package/demo/cli/src/tool.unit.test.ts',), `export const y = '${PRESENT_SENTENCE}';`,);
            expect(isTestFileName('tool.unit.test.ts',),).toBe(true,);
            expect(isTestFileName('tool.ts',),).toBe(false,);
            const scenario = validateScenario(scenarioValue(),);
            const check = await checkScenarioSentences({
              repositoryRoot: root,
              scenario,
              scenarioPath: SCENARIO_PATH,
            },);
            expect(check.kind,).toBe('outdated',);
          },
        },),
        it({
          name: 'refuses a relative source folder that leaves the repository',
          fn: async () => {
            expect(() => resolveSourceFolder({
              repositoryRoot: '/repo',
              sourceFolder: '../outside',
            },),).toThrow('leaves the repository root',);
            expect(() => videoPathOfScenario('demo.cast',),).toThrow('.scenario.ts',);
          },
        },),
      ],
    },),
    describe({
      name: 'check command',
      children: [
        it({
          name: 'prints match and outdated lines and exits 1 for outdated',
          fn: async () => {
            await using scratch = await usingTempDirectory({ prefix: 'video-check-cli-', },);
            const root = await makeSource(scratch.path, `export const message = '${PRESENT_SENTENCE}';`,);
            await writeFile(join(root, 'pants.toml',), '',);
            const readme = join(root, 'package/demo/cli/asset/readme/videos',);
            await mkdir(readme, { recursive: true, },);
            await writeFile(
              join(readme, 'demo.scenario.ts',),
              `export default ${JSON.stringify(scenarioValue(),)};\n`,
            );
            const found = await discoverScenarioPaths(root,);
            expect(found,).toStrictEqual([SCENARIO_PATH,],);
            const ok = captureWriters();
            const status = await main({
              argv: ['check', SCENARIO_PATH,],
              cwd: root,
              repositoryRoot: root,
              stdout: function stdout(text: string,): void { ok.out.push(text,); },
              stderr: function stderr(text: string,): void { ok.err.push(text,); },
            },);
            expect(status,).toBe(0,);
            expect(ok.out.join('',),).toBe('match: package/demo/cli/asset/readme/videos/demo.mp4\n',);
            await writeFile(join(root, 'package/demo/cli/src/tool.ts',), `export const message = '${REWORDED_SENTENCE}';`,);
            const bad = captureWriters();
            const badStatus = await main({
              argv: ['check', SCENARIO_PATH,],
              cwd: root,
              repositoryRoot: root,
              stdout: function stdout(text: string,): void { bad.out.push(text,); },
              stderr: function stderr(text: string,): void { bad.err.push(text,); },
            },);
            expect(badStatus,).toBe(1,);
            expect(bad.out.join('',),).toContain('outdated: package/demo/cli/asset/readme/videos/demo.mp4',);
          },
        },),
        it({
          name: 'refuses a scenario with no sentence through the check command',
          fn: async () => {
            await using scratch = await usingTempDirectory({ prefix: 'video-check-empty-', },);
            await writeFile(join(scratch.path, 'pants.toml',), '',);
            const readme = join(scratch.path, 'package/demo/cli/asset/readme/videos',);
            await mkdir(readme, { recursive: true, },);
            await writeFile(
              join(readme, 'empty.scenario.ts',),
              `export default ${JSON.stringify({ ...scenarioValue(), sentences: [], },)};\n`,
            );
            const writers = captureWriters();
            const status = await main({
              argv: ['check', 'package/demo/cli/asset/readme/videos/empty.scenario.ts',],
              cwd: scratch.path,
              repositoryRoot: scratch.path,
              stdout: function stdout(text: string,): void { writers.out.push(text,); },
              stderr: function stderr(text: string,): void { writers.err.push(text,); },
            },);
            expect(status,).toBe(1,);
            expect(writers.out,).toStrictEqual([],);
            expect(writers.err.join('',),).toContain('must list at least one sentence',);
          },
        },),
      ],
    },),
  ],
},);
