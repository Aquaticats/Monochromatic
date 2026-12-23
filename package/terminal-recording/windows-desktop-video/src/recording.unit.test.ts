/**
 Scenario loading, key mapping and guest refusal before recording.
 */
import { mkdir, writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import type { RecordingEnvironment, } from './host.ts';
import { namedKeyOf, typeKeyOf, } from './keys.ts';
import { recordScenarioToVideo, } from './recording.ts';

const SENTENCE = 'Firewall is on for this profile';
const SCENARIO = 'package/demo/cli/asset/readme/videos/demo.scenario.ts';
await describe({
  name: '',
  children: [
    it({
      name: 'maps keys and refuses an outdated scenario before a guest',
      fn: async () => {
        expect(typeKeyOf('A',),).toBe('shift-a',);
        expect(typeKeyOf('|',),).toBe('shift-backslash',);
        expect(namedKeyOf('enter',),).toBe('ret',);
        expect(() => namedKeyOf('bogus',),).toThrow('unknown named key',);
        await using scratch = await usingTempDirectory({ prefix: 'video-outdated-', },);
        const path = join(scratch.path, SCENARIO,);
        await mkdir(join(scratch.path, 'package/demo/cli/asset/readme/videos',), { recursive: true, },);
        await mkdir(join(scratch.path, 'package/demo/cli/src',), { recursive: true, },);
        await writeFile(join(scratch.path, 'package/demo/cli/src/tool.ts',), 'export const text = "changed";', 'utf8',);
        const scenario = { name: 'demo', sentences: [SENTENCE,], sourceFolder: 'package/demo/cli/src', steps: [], };
        await writeFile(path, `export default ${JSON.stringify(scenario,)}`, 'utf8',);
        const called = { listed: false, created: false, };
        const environment: RecordingEnvironment = {
          listGuestNames: async () => { called.listed = true;
            return []; },
          createGuest: async () => { called.created = true; },
          destroyGuest: async () => {},
          exec: async () => ({ exitCode: 0, stdout: '', stderr: '', }),
          pushFile: async () => {},
          sendKey: async () => {},
          screenshot: async () => {},
        };
        await expect(recordScenarioToVideo({ scenario, scenarioPath: path, outputPath: join(scratch.path, SCENARIO.replace('.scenario.ts', '.mp4'),), repositoryRoot: scratch.path, environment, },),).rejects.toThrow('outdated:',);
        expect(called.created,).toBe(false,);
        expect(called.listed,).toBe(false,);
      },
    },),
    it({
      name: 'pushes files, runs commands and stops with the failed command output',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'video-prepare-', },);
        const scenarioPath = join(scratch.path, SCENARIO.replace('.scenario.ts', '.scenario.ts'),);
        await mkdir(join(scratch.path, 'package/demo/cli/src',), { recursive: true, },);
        await mkdir(join(scratch.path, 'package/demo/cli/asset/readme/videos',), { recursive: true, },);
        await writeFile(join(scratch.path, 'package/demo/cli/src/tool.ts',), `export const text = '${SENTENCE}';`, 'utf8',);
        const scenario = {
          name: 'demo',
          sentences: [SENTENCE,],
          sourceFolder: 'package/demo/cli/src',
          pushFiles: [{ hostPath: 'demo.cmd', guestPath: String.raw`C:\Windows\Temp\demo.cmd`, }],
          commands: ['ok', 'bad',],
          steps: [],
        };
        await writeFile(scenarioPath, `export default ${JSON.stringify(scenario,)}`, 'utf8',);
        const pushed: string[] = [];
        const commands: string[] = [];
        const environment: RecordingEnvironment = {
          listGuestNames: async () => [],
          createGuest: async () => {},
          destroyGuest: async () => {},
          exec: async (command) => {
            commands.push(command,);
            return { exitCode: command === 'bad' ? 3 : 0, stdout: 'out ', stderr: 'err', };
          },
          pushFile: async (file) => { pushed.push(`${file.hostPath} -> ${file.guestPath}`,); },
          sendKey: async () => {},
          screenshot: async () => {},
        };
        await expect(recordScenarioToVideo({
          scenario,
          scenarioPath,
          outputPath: join(scratch.path, 'out.mp4',),
          repositoryRoot: scratch.path,
          environment,
        },),).rejects.toThrow('preparation command failed with exit code 3: bad\nout err',);
        expect(pushed,).toEqual([`${join(scratch.path, 'package/demo/cli/asset/readme/videos/demo.cmd',)} -> C:\\Windows\\Temp\\demo.cmd`,]);
        expect(commands,).toContain('bad',);
      },
    },),
  ],
},);
