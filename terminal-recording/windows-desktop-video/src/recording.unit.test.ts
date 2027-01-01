/**
 Scenario loading, key mapping and guest refusal before recording.
 */
import { mkdir, writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { LIMITS, type RecordingEnvironment, } from './host.ts';
import { namedKeyOf, typeKeyOf, } from './keys.ts';
import { pointerEventsAt, pointerPath, } from './pointer.ts';
import { QUIET_WINDOWS_NOTICES, } from './quiet-windows-notices.ts';
import { frameShownAt, recordScenarioToVideo, } from './recording.ts';
import { WRITE_TERMINAL_SETTINGS, } from './terminal-settings.ts';

const SENTENCE = 'Firewall is on for this profile';
const SCENARIO = 'package/demo/cli/asset/readme/videos/demo.scenario.ts';
await describe({
  name: '',
  children: [
    it({
      name: 'moves the pointer in even steps that end on the target',
      fn: async () => {
        const corner = { x: LIMITS.screenWidth, y: LIMITS.screenHeight, };
        const path = pointerPath({ from: { x: 0, y: 0, }, to: corner, },);
        expect(path.length,).toBe(LIMITS.pointerMoves,);
        expect(path[0],).toEqual({ x: corner.x / LIMITS.pointerMoves, y: corner.y / LIMITS.pointerMoves, },);
        expect(path.at(-1,),).toEqual(corner,);
        expect(pointerEventsAt(corner,),).toEqual([
          { type: 'abs', data: { axis: 'x', value: LIMITS.pointerAxisMaximum, }, },
          { type: 'abs', data: { axis: 'y', value: LIMITS.pointerAxisMaximum, }, },
        ],);
        expect(pointerEventsAt({ x: 0, y: 0, },),).toEqual([
          { type: 'abs', data: { axis: 'x', value: 0, }, },
          { type: 'abs', data: { axis: 'y', value: 0, }, },
        ],);
      },
    },),
    it({
      name: 'picks the picture shown at a moment counted from the first picture',
      fn: async () => {
        const start = Date.now();
        const [first, second, third,] = [
          { path: 'first', timeMs: start, },
          { path: 'second', timeMs: start + 1_000, },
          { path: 'third', timeMs: start + 2_000, },
        ];
        const frames = [first, second, third,];
        expect(frameShownAt({ atMs: 0, frames, },),).toBe(first,);
        expect(frameShownAt({ atMs: second.timeMs - start, frames, },),).toBe(second,);
        expect(frameShownAt({ atMs: third.timeMs - start - 1, frames, },),).toBe(second,);
        expect(frameShownAt({ atMs: third.timeMs, frames, },),).toBe(third,);
        expect(() => frameShownAt({ atMs: 0, frames: [], },),).toThrow('no screen picture was captured',);
      },
    },),
    it({
      name: 'opens every tab with PowerShell 7 and refuses a guest without it before it stores the settings',
      fn: async () => {
        const [, stored,] = WRITE_TERMINAL_SETTINGS.split("-Value '",);
        const settings = JSON.parse(String(stored,).slice(0, -1,),) as {
          readonly defaultProfile: string;
          readonly profiles: { readonly list: readonly { readonly guid: string; readonly commandline: string }[] };
        };
        const programs = settings.profiles.list
          .filter((profile,) => profile.guid === settings.defaultProfile,)
          .map((profile,) => profile.commandline.split(' ',)[0],);
        expect(programs,).toEqual(['pwsh.exe',],);
        const refusal = WRITE_TERMINAL_SETTINGS.indexOf('This guest has no PowerShell 7.',);
        expect(refusal,).toBeGreaterThan(0,);
        expect(WRITE_TERMINAL_SETTINGS.indexOf('New-Item -ItemType Directory',),).toBeGreaterThan(refusal,);
      },
    },),
    it({
      name: 'maps keys and refuses an outdated scenario before a guest',
      fn: async () => {
        expect(typeKeyOf('A',),).toBe('shift-a',);
        expect(typeKeyOf('|',),).toBe('shift-backslash',);
        expect(typeKeyOf('\\',),).toBe('backslash',);
        expect(typeKeyOf('.',),).toBe('dot',);
        expect(namedKeyOf('newtab',),).toBe('ctrl-shift-t',);
        expect(namedKeyOf('enter',),).toBe('ret',);
        expect(() => namedKeyOf('bogus',),).toThrow('unknown named key',);
        await using scratch = await usingTempDirectory({ prefix: 'video-outdated-', },);
        const path = join(scratch.path, SCENARIO,);
        await mkdir(join(scratch.path, 'package/demo/cli/asset/readme/videos',), { recursive: true, },);
        await mkdir(join(scratch.path, 'package/demo/cli/src',), { recursive: true, },);
        await writeFile(join(scratch.path, 'package/demo/cli/src/tool.ts',), 'export const text = "changed";', 'utf8',);
        const scenario = { name: 'demo', sentences: [SENTENCE,], sourceFolder: 'package/demo/cli/src', posterAtMs: 0, steps: [], };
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
          sendPointerEvents: async () => {},
          screenshot: async () => {},
        };
        await expect(recordScenarioToVideo({ scenario, scenarioPath: path, outputPath: join(scratch.path, SCENARIO.replace('.scenario.ts', '.mp4'),), repositoryRoot: scratch.path, environment, },),).rejects.toThrow('outdated:',);
        expect(called.created,).toBe(false,);
        expect(called.listed,).toBe(false,);
      },
    },),
    it({
      name: 'runs the quieting of Windows notices before it writes the terminal settings and the scenario commands',
      fn: async () => {
        expect(QUIET_WINDOWS_NOTICES,).toContain('ToastEnabled',);
        expect(QUIET_WINDOWS_NOTICES,).toContain(`-TaskName 'Backup'`,);
        await using scratch = await usingTempDirectory({ prefix: 'video-notices-', },);
        const scenarioPath = join(scratch.path, SCENARIO,);
        await mkdir(join(scratch.path, 'package/demo/cli/src',), { recursive: true, },);
        await mkdir(join(scratch.path, 'package/demo/cli/asset/readme/videos',), { recursive: true, },);
        await writeFile(join(scratch.path, 'package/demo/cli/src/tool.ts',), `export const text = '${SENTENCE}';`, 'utf8',);
        const scenario = { name: 'demo', sentences: [SENTENCE,], sourceFolder: 'package/demo/cli/src', posterAtMs: 0, commands: ['bad',], steps: [], };
        await writeFile(scenarioPath, `export default ${JSON.stringify(scenario,)}`, 'utf8',);
        const commands: string[] = [];
        const environment: RecordingEnvironment = {
          listGuestNames: async () => [],
          createGuest: async () => {},
          destroyGuest: async () => {},
          exec: async (command) => {
            commands.push(command,);
            return { exitCode: command === 'bad' ? 3 : 0, stdout: '', stderr: '', };
          },
          pushFile: async () => {},
          sendKey: async () => {},
          sendPointerEvents: async () => {},
          screenshot: async () => {},
        };
        await expect(recordScenarioToVideo({
          scenario,
          scenarioPath,
          outputPath: join(scratch.path, 'out.mp4',),
          repositoryRoot: scratch.path,
          environment,
        },),).rejects.toThrow('preparation command failed with exit code 3: bad',);
        const quiet = commands.indexOf(QUIET_WINDOWS_NOTICES,);
        expect(quiet,).toBeGreaterThanOrEqual(0,);
        expect(quiet,).toBeLessThan(commands.indexOf(WRITE_TERMINAL_SETTINGS,),);
        expect(commands.indexOf(WRITE_TERMINAL_SETTINGS,),).toBeLessThan(commands.indexOf('bad',),);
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
          posterAtMs: 0,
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
          sendPointerEvents: async () => {},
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
