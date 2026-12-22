/**
 Command orchestration, refusal before rendering, and printed snippet with a
 stand-in asg that records its arguments and writes small SVG files.
 
 @module
 */

import {
  mkdir,
  readFile,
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
  buildReadmeImages,
} from './build-images.ts';
import {
  main,
} from './cli.ts';
import type {
  ProgramRunner,
} from './asg.ts';

/**
 Repository-relative folder used in the scratch fixture repository.
 */
const PACKAGE_ROOT = 'package/example/cli';

/**
 Folder holding the accepted cast and its generated pictures.
 */
const README_FOLDER = `${PACKAGE_ROOT}/asset/readme`;

/**
 Cast path inside the scratch fixture repository.
 */
const CAST_PATH = `${README_FOLDER}/demo.cast`;

/**
 Container work folder used by the stand-in runner.
 */
const CONTAINER_WORK = '/work/';

/**
 Valid cast fixture with two frames.
 */
const VALID_CAST = [
  '{"version":3,"term":{"cols":20,"rows":2},"timestamp":0}',
  String.raw`[0.0,"o","first\r\n"]`,
  String.raw`[0.5,"o","second\r\n"]`,
].join('\n',);

/**
 Creates one scratch fixture repository with a valid cast.
 
 @param parent - scratch directory
 
 @returns fixture repository root
 */
async function createFixtureRepository(parent: string,): Promise<string> {
  /**
   Fixture repository root.
   */
  const root = join(parent, 'repo',);
  /**
   Accepted cast folder.
   */
  const readmeFolder = join(
    root,
    README_FOLDER,
  );
  await mkdir(readmeFolder, { recursive: true, },);
  await writeFile(
    join(root, 'pants.toml',),
    '',
  );
  await writeFile(
    join(readmeFolder, 'demo.cast',),
    VALID_CAST,
  );
  return root;
}

/**
 Creates a stand-in asg that writes tiny SVG files and records every call.
 
 @returns runner and recorded argument lists
 */
function createStandInRunner(): {
  readonly runner: ProgramRunner;
  readonly calls: string[][];
} {
  /**
   Recorded argument lists in call order.
   */
  const calls: string[][] = [];
  /**
   Stand-in process runner.
   */
  const runner: ProgramRunner = async ({ program, args, },) => {
    expect(program,).toBe('podman',);
    calls.push([...args,],);
    /**
     Position of the `asg` argument.
     */
    const asgAt = args.indexOf('asg',);
    expect(asgAt,).toBeGreaterThan(-1,);
    /**
     Output path inside the container.
     */
    const outputInContainer = args[asgAt + 2];
    expect(outputInContainer,).toBeDefined();
    /**
     Host path of the mounted cast folder.
     */
    const volumeAt = args.indexOf('--volume',);
    const mount = args[volumeAt + 1] ?? '';
    const assetDirectory = mount.slice(
      0,
      -`:${CONTAINER_WORK.slice(0, -1,)}:rw`.length,
    );
    /**
     Host output path inside the cast folder.
     */
    const outputHost = join(
      assetDirectory,
      (outputInContainer ?? '').slice(CONTAINER_WORK.length,),
    );
    /**
     Theme argument passed to asg.
     */
    const themeAt = args.indexOf('--theme',);
    const themeArgument = args[themeAt + 1] ?? '';
    /**
     Whether this call is the still frame.
     */
    const isStill = args.includes('--at',);
    await writeFile(
      outputHost,
      `<svg xmlns="http://www.w3.org/2000/svg" width="200" height="44"><desc>${isStill ? 'still' : 'animated'} ${themeArgument}</desc></svg>`,
    );
    return {
      stdout: '',
      stderr: '',
    };
  };
  return {
    runner,
    calls,
  };
}

/**
 Collects output written to one stream.
 
 @returns writer and captured text array
 */
function createWriter(): {
  readonly write: (text: string,) => void;
  readonly lines: string[];
} {
  /**
   Captured pieces in write order.
   */
  const lines: string[] = [];
  return {
    write: (text,) => { lines.push(text,); },
    lines,
  };
}

await describe({
  name: '',
  children: [
    it({
      name: 'renders four pictures, prints the snippet and sends two themes with still options',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'readme-images-build-', },);
        const root = await createFixtureRepository(scratch.path,);
        const { runner, calls, } = createStandInRunner();
        const hostileDescription = 'run "demo" </picture> <script>x</script>';
        const built = await buildReadmeImages({
          inputPath: CAST_PATH,
          description: hostileDescription,
          stillTime: '0.75',
          repositoryRoot: root,
          cwd: root,
          runProgram: runner,
        },);
        expect(calls,).toHaveLength(4,);
        expect(calls.filter((args) => args.includes('--at',)),).toHaveLength(2,);
        expect(calls.filter((args) => !args.includes('--at',)),).toHaveLength(2,);
        for (const args of calls) {
          expect(args,).toContain('--network=none',);
          expect(args,).toContain('--theme',);
          if (args.includes('--at',)) {
            expect(args,).toContain('0.75',);
            expect(args,).toContain('--no-cursor',);
          }
        }
        const readmeFolder = join(root, README_FOLDER,);
        const firstBytes = await Promise.all(Object.values(built.files,).map((name,) => readFile(join(readmeFolder, name,), 'utf8',),));
        built.snippet.split('\n',).forEach((line) => {
          expect(line,).not.toContain('undefined',);
        });
        expect(built.snippet,).toContain('&lt;/picture&gt;',);
        expect(built.snippet,).toContain('&lt;script&gt;x&lt;/script&gt;',);
        const { runner: secondRunner, } = createStandInRunner();
        const second = await buildReadmeImages({
          inputPath: CAST_PATH,
          description: hostileDescription,
          stillTime: '0.75',
          repositoryRoot: root,
          cwd: root,
          runProgram: secondRunner,
        },);
        const secondBytes = await Promise.all(Object.values(second.files,).map((name,) => readFile(join(readmeFolder, name,), 'utf8',),));
        expect(secondBytes,).toStrictEqual(firstBytes,);
      },
    },),
    it({
      name: 'refuses a cast outside asset/readme before running asg',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'readme-images-build-', },);
        const root = await createFixtureRepository(scratch.path,);
        const { runner, calls, } = createStandInRunner();
        let caught: unknown;
        try {
          await buildReadmeImages({
            inputPath: `${PACKAGE_ROOT}/outside.cast`,
            description: 'Running the demo',
            stillTime: '0',
            repositoryRoot: root,
            cwd: root,
            runProgram: runner,
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect(calls,).toHaveLength(0,);
      },
    },),
    it({
      name: 'prints the snippet on stdout and diagnostics on stderr',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'readme-images-build-', },);
        const root = await createFixtureRepository(scratch.path,);
        const { runner, } = createStandInRunner();
        const stdout = createWriter();
        const stderr = createWriter();
        const status = await main({
          argv: [CAST_PATH, 'Running the demo', '0.5',],
          stdout: stdout.write,
          stderr: stderr.write,
          repositoryRoot: root,
          cwd: root,
          runProgram: runner,
        },);
        expect(status,).toBe(0,);
        expect(stderr.lines,).toStrictEqual([],);
        expect(stdout.lines.join('',),).toContain('href="https://aquaticats.github.io/Monochromatic/?recording=',);
        expect(stdout.lines.join('',),).toContain('alt="Running the demo"',);
        const badStdout = createWriter();
        const badStderr = createWriter();
        const badStatus = await main({
          argv: [CAST_PATH,],
          stdout: badStdout.write,
          stderr: badStderr.write,
          repositoryRoot: root,
          cwd: root,
          runProgram: runner,
        },);
        expect(badStatus,).toBe(1,);
        expect(badStderr.lines.join('',),).toContain('Usage:',);
        const missingStdout = createWriter();
        const missingStderr = createWriter();
        const missingStatus = await main({
          argv: [`${README_FOLDER}/missing.cast`, 'Missing cast', '0',],
          stdout: missingStdout.write,
          stderr: missingStderr.write,
          repositoryRoot: root,
          cwd: root,
          runProgram: runner,
        },);
        expect(missingStatus,).toBe(1,);
        expect(missingStderr.lines.join('',),).toContain('missing.cast',);
        const helpStdout = createWriter();
        const helpStderr = createWriter();
        const helpStatus = await main({
          argv: ['--help',],
          stdout: helpStdout.write,
          stderr: helpStderr.write,
        },);
        expect(helpStatus,).toBe(0,);
        expect(helpStdout.lines.join('',),).toContain('Usage:',);
        expect(helpStderr.lines,).toStrictEqual([],);
      },
    },),
  ],
},);
