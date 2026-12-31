/**
 Controls the environment a unit test file of an opted-in package runs in: a
 fresh home, its XDG folders and its temporary folder before any other import
 of the file loads, no session bus or runtime folder of the runner, and the
 folder removed after the file ends, even when it fails. A file that is killed
 leaves only its own folder under the stand-in real home's `temp/agent`.

 A forgetful test file writes into the home it is given; with the setting it
 leaves the stand-in real home untouched, and without the setting the same
 write lands there, which shows the stand-in is a real target.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  existsSync,
  readdirSync,
} from 'node:fs';
import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { basename, dirname, join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region Fixtures

/**
 The harness entry a fixture test file loads first, by the source path it has
 in this repository so the fixture needs no installed packages.
 */
const HARNESS = new URL('./index.ts', import.meta.url,).href;

/**
 The preload a program that starts test files adds, by its source path.
 */
const REFUSE_A_TEST_FILE_THAT_RAN_NO_TEST = new URL(
  './refuse-a-test-file-that-ran-no-test.ts',
  import.meta.url,
).href;

/**
 Values a fixture module records when its file first loads it.
 */
const READ_HOME_AT_IMPORT = [
  'export const valuesAtImport = {',
  '  bus: process.env.DBUS_SESSION_BUS_ADDRESS ?? null,',
  '  cache: process.env.XDG_CACHE_HOME,',
  '  config: process.env.XDG_CONFIG_HOME,',
  '  data: process.env.XDG_DATA_HOME,',
  '  home: process.env.HOME,',
  '  runtime: process.env.XDG_RUNTIME_DIR,',
  '  state: process.env.XDG_STATE_HOME,',
  '  tmpdir: process.env.TMPDIR,',
  '};',
  '',
].join('\n',);

/**
 Stand-in session places the child would inherit without isolation.
 */
const SESSION_PLACES = {
  DBUS_SESSION_BUS_ADDRESS: 'unix:path=/stand-in/session-bus',
  XDG_RUNTIME_DIR: '/stand-in/session-runtime',
} as const;

/**
 Writes the module a fixture test file imports after the harness.

 @param folder - fixture package folder
 */
async function writeImportReader(folder: string,): Promise<void> {
  await writeFile(
    join(folder, 'src', 'read-home-at-import.mjs',),
    READ_HOME_AT_IMPORT,
  );
}

/**
 Writes a package whose manifest carries the empty-home setting or not, with
 one fixture test file.

 @param root - temporary root holding the package
 @param setting - whether the manifest opts the package in
 @param body - statements of the fixture file after its imports

 @returns path of the fixture test file
 */
async function makePackage({
  body,
  root,
  setting,
}: {
  readonly body: string;
  readonly root: string;
  readonly setting: boolean;
},): Promise<string> {
  const packageFolder = join(root, 'package',);
  await mkdir(join(packageFolder, 'src',), { recursive: true, },);
  await writeFile(
    join(packageFolder, 'package.json',),
    JSON.stringify({
      name: 'fixture-package',
      type: 'module',
      ...(setting ? { emptyHomeForTests: true, } : {}),
    },),
  );
  await writeImportReader(packageFolder,);
  const file = join(packageFolder, 'src', 'a.unit.test.ts',);
  await writeFile(
    file,
    [
      `import { describe, it } from ${JSON.stringify(HARNESS)};`,
      'import { valuesAtImport } from \'./read-home-at-import.mjs\';',
      body,
      '',
    ].join('\n',),
  );
  return file;
}

/**
 Runs one fixture test file and returns its status and streams.

 @param args - Node arguments before the file
 @param file - fixture test file
 @param home - stand-in real home for the child
 */
async function runFixture({
  args = [],
  file,
  home,
}: {
  readonly args?: readonly string[];
  readonly file: string;
  readonly home: string;
}): Promise<{
  readonly status: number | null;
  readonly stderr: string;
  readonly stdout: string;
}> {
  const env = {
    ...process.env,
    ...SESSION_PLACES,
    HOME: home,
    XDG_CACHE_HOME: join(home, 'real-cache',),
    XDG_CONFIG_HOME: join(home, 'real-config',),
    XDG_DATA_HOME: join(home, 'real-data',),
    XDG_STATE_HOME: join(home, 'real-state',),
  };
  delete env.MONOCHROMATIC_TEST_FILE_PROCESS;
  delete env.MONOCHROMATIC_LOG_DIRECTORY;
  const child = spawn(
    process.execPath,
    [...args, file,],
    {
      cwd: dirname(file,),
      env,
      stdio: ['ignore', 'pipe', 'pipe',],
    },
  );
  const stdout: string[] = [];
  const stderr: string[] = [];
  child.stdout.on('data', (chunk: Buffer,) => {
    stdout.push(chunk.toString('utf8',),);
  },);
  child.stderr.on('data', (chunk: Buffer,) => {
    stderr.push(chunk.toString('utf8',),);
  },);
  const [status,] = await once(child, 'close',) as readonly [number | null,];
  return {
    status,
    stderr: stderr.join('',),
    stdout: stdout.join('',),
  };
}

/**
 A fixture test file that prints the environment it and its later import saw.
 */
const REPORTING_BODY = [
  'await describe({',
  '  name: \'\',',
  '  children: [it({',
  '    name: \'reports\',',
  '    fn: async () => {',
  '      process.stdout.write(\'REPORT \' + JSON.stringify({',
  '        bus: process.env.DBUS_SESSION_BUS_ADDRESS ?? null,',
  '        cache: process.env.XDG_CACHE_HOME,',
  '        config: process.env.XDG_CONFIG_HOME,',
  '        data: process.env.XDG_DATA_HOME,',
  '        home: process.env.HOME,',
  '        runtime: process.env.XDG_RUNTIME_DIR,',
  '        state: process.env.XDG_STATE_HOME,',
  '        tmpdir: process.env.TMPDIR,',
  '        valuesAtImport,',
  '      }) + \'\\n\');',
  '    },',
  '  })]',
  '});',
].join('\n',);

/**
 Reads the JSON report one fixture printed.

 @param stdout - everything the fixture printed

 @returns the reported values
 */
function reportOf(stdout: string,): Record<string, Record<string, string | null> | string | null> {
  const line = stdout
    .split('\n',)
    .find(entry => entry.startsWith('REPORT ',),);
  if (line === undefined)
    throw new Error(`fixture printed no report: ${stdout}`,);
  return JSON.parse(line.slice('REPORT '.length,),) as Record<
    string,
    Record<string, string | null> | string | null
  >;
}

//endregion Fixtures

await describe({
  name: 'the empty home of a test file',
  concurrency: 1,
  children: [
    it({
      name: 'gives a file started by hand a fresh home, XDG folders and temporary folder before its later import loads',
      fn: async () => {
        await using root = await mkdtempDisposable(join(scratchRoot(), 'isolated-home-hand-',),);
        const home = join(root.path, 'stand-in-home',);
        await mkdir(home, { recursive: true, },);
        const file = await makePackage({
          body: REPORTING_BODY,
          root: root.path,
          setting: true,
        },);
        const run = await runFixture({ file, home, },);
        expect(run.status,).toBe(0,);
        expect(run.stderr,).toContain('[PASS] a.unit.test.ts: 1 test',);
        const report = reportOf(run.stdout,);
        const homeSeen = report.home as string;
        const fresh = dirname(homeSeen,);
        expect(fresh.startsWith(join(home, 'temp', 'agent',),),).toBe(true,);
        expect(report.cache,).toBe(join(fresh, 'cache',),);
        expect(report.config,).toBe(join(fresh, 'config',),);
        expect(report.data,).toBe(join(fresh, 'data',),);
        expect(report.state,).toBe(join(fresh, 'state',),);
        expect(report.runtime,).toBe(join(fresh, 'run',),);
        expect(report.tmpdir,).toBe(join(fresh, 'tmp',),);
        expect(report.bus,).toBeNull();
        expect(report.valuesAtImport,).toEqual({
          bus: null,
          cache: join(fresh, 'cache',),
          config: join(fresh, 'config',),
          data: join(fresh, 'data',),
          home: homeSeen,
          runtime: join(fresh, 'run',),
          state: join(fresh, 'state',),
          tmpdir: join(fresh, 'tmp',),
        },);
        expect(existsSync(fresh,),).toBe(false,);
      },
    },),
    it({
      name: 'does the same for a file started by the test program with its preload',
      fn: async () => {
        await using root = await mkdtempDisposable(join(scratchRoot(), 'isolated-home-program-',),);
        const home = join(root.path, 'stand-in-home',);
        await mkdir(home, { recursive: true, },);
        const file = await makePackage({
          body: REPORTING_BODY,
          root: root.path,
          setting: true,
        },);
        const run = await runFixture({
          args: [`--import=${REFUSE_A_TEST_FILE_THAT_RAN_NO_TEST}`,],
          file,
          home,
        },);
        expect(run.status,).toBe(0,);
        const report = reportOf(run.stdout,);
        const fresh = dirname(report.home as string,);
        expect(fresh.startsWith(join(home, 'temp', 'agent',),),).toBe(true,);
        expect(report.bus,).toBeNull();
        expect(existsSync(fresh,),).toBe(false,);
      },
    },),
    it({
      name: 'leaves a package without the setting running as before',
      fn: async () => {
        await using root = await mkdtempDisposable(join(scratchRoot(), 'isolated-home-off-',),);
        const home = join(root.path, 'stand-in-home',);
        await mkdir(home, { recursive: true, },);
        const file = await makePackage({
          body: REPORTING_BODY,
          root: root.path,
          setting: false,
        },);
        const run = await runFixture({ file, home, },);
        expect(run.status,).toBe(0,);
        const report = reportOf(run.stdout,);
        expect(report.home,).toBe(home,);
        expect(report.bus,).toBe(SESSION_PLACES.DBUS_SESSION_BUS_ADDRESS,);
        expect(report.runtime,).toBe(SESSION_PLACES.XDG_RUNTIME_DIR,);
        const agentFolder = join(home, 'temp', 'agent',);
        expect(existsSync(agentFolder,)
          ? readdirSync(agentFolder,).filter(name => name.startsWith('test-',),)
          : [],).toEqual([],);
      },
    },),
    it({
      name: 'removes the fresh folder when the file fails',
      fn: async () => {
        await using root = await mkdtempDisposable(join(scratchRoot(), 'isolated-home-fail-',),);
        const home = join(root.path, 'stand-in-home',);
        await mkdir(home, { recursive: true, },);
        const file = await makePackage({
          body: 'throw new Error(\'fixture fails\');',
          root: root.path,
          setting: true,
        },);
        const run = await runFixture({ file, home, },);
        expect(run.status,).not.toBe(0,);
        expect(run.stderr,).toContain('fixture fails',);
        expect(existsSync(join(home, 'temp', 'agent',),),).toBe(true,);
        expect(readdirSync(join(home, 'temp', 'agent',),),).toEqual([],);
      },
    },),
    it({
      name: 'leaves only its own folder under the real home temp/agent when the file is killed',
      fn: async () => {
        await using root = await mkdtempDisposable(join(scratchRoot(), 'isolated-home-kill-',),);
        const home = join(root.path, 'stand-in-home',);
        await mkdir(home, { recursive: true, },);
        const file = await makePackage({
          body: [
            'process.stdout.write(\'READY \' + process.env.HOME + \'\\n\');',
            'setInterval(function keepAlive() {}, 60_000);',
            'await new Promise(() => {});',
          ].join('\n',),
          root: root.path,
          setting: true,
        },);
        const env = {
          ...process.env,
          ...SESSION_PLACES,
          HOME: home,
        };
        delete env.MONOCHROMATIC_TEST_FILE_PROCESS;
        const child = spawn(
          process.execPath,
          [file,],
          {
            cwd: dirname(file,),
            env,
            stdio: ['ignore', 'pipe', 'inherit',],
          },
        );
        const line = await new Promise<string>((resolve,) => {
          child.stdout.once('data', (chunk: Buffer,) => {
            resolve(chunk.toString('utf8',),);
          },);
        });
        child.kill('SIGKILL',);
        await once(child, 'close',);
        const seenHome = line.slice('READY '.length,).trim();
        const fresh = dirname(seenHome,);
        expect(fresh.startsWith(join(home, 'temp', 'agent',),),).toBe(true,);
        expect(readdirSync(join(home, 'temp', 'agent',),),).toEqual([basename(fresh,),]);
      },
    },),
    it({
      name: 'a forgetful write into the home leaves the stand-in real home untouched, and the same write without the setting lands there',
      fn: async () => {
        await using root = await mkdtempDisposable(join(scratchRoot(), 'isolated-home-write-',),);
        const home = join(root.path, 'stand-in-home',);
        await mkdir(home, { recursive: true, },);
        const writeBody = [
          'import { writeFile } from \'node:fs/promises\';',
          'import { homedir } from \'node:os\';',
          'import { join } from \'node:path\';',
          'await describe({',
          '  name: \'\',',
          '  children: [it({',
          '    name: \'writes\',',
          '    fn: async () => {',
          '      await writeFile(join(homedir(), \'forgotten.txt\'), \'left behind\\n\');',
          '    },',
          '  })]',
          '});',
        ].join('\n',);
        const optedIn = await makePackage({
          body: writeBody,
          root: join(root.path, 'in',),
          setting: true,
        },);
        const optedInRun = await runFixture({ file: optedIn, home, },);
        expect(optedInRun.status,).toBe(0,);
        expect(existsSync(join(home, 'forgotten.txt',),),).toBe(false,);
        const optedOut = await makePackage({
          body: writeBody,
          root: join(root.path, 'out',),
          setting: false,
        },);
        const optedOutRun = await runFixture({ file: optedOut, home, },);
        expect(optedOutRun.status,).toBe(0,);
        expect(existsSync(join(home, 'forgotten.txt',),),).toBe(true,);
      },
    },),
  ],
},);
