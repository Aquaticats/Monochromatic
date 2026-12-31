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
import { scratchRoot, } from '../dist/final/node/scratch-root.mjs';

//region Fixtures

/**
 The harness entry a fixture test file loads first, by the source path it has
 in this repository so the fixture needs no installed packages.
 */
const HARNESS = new URL(
  'index.ts',
  import.meta.url,
).href;

/**
 The preload a program that starts test files adds, by its source path.
 */
const REFUSE_A_TEST_FILE_THAT_RAN_NO_TEST = new URL(
  'refuse-a-test-file-that-ran-no-test.ts',
  import.meta.url,
).href;

/**
 Value a fixture prints when a session variable is absent.
 */
const ABSENT = 'absent';

/**
 Values a fixture module records when its file first loads it.
 */
const READ_HOME_AT_IMPORT = [
  String.raw`export const valuesAtImport = {`,
  String.raw`  bus: process.env.DBUS_SESSION_BUS_ADDRESS ?? '${ABSENT}',`,
  String.raw`  cache: process.env.XDG_CACHE_HOME ?? '${ABSENT}',`,
  String.raw`  config: process.env.XDG_CONFIG_HOME ?? '${ABSENT}',`,
  String.raw`  data: process.env.XDG_DATA_HOME ?? '${ABSENT}',`,
  String.raw`  home: process.env.HOME ?? '${ABSENT}',`,
  String.raw`  runtime: process.env.XDG_RUNTIME_DIR ?? '${ABSENT}',`,
  String.raw`  state: process.env.XDG_STATE_HOME ?? '${ABSENT}',`,
  String.raw`  tmpdir: process.env.TMPDIR ?? '${ABSENT}',`,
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
 Creates a temporary root under the harness scratch folder.

 @param prefix - name prefix of the root

 @returns disposable root
 */
async function temporaryRoot(prefix: string,) {
  const folder = join(scratchRoot(), prefix,);
  return await mkdtempDisposable(folder,);
}

/**
 Folder under a stand-in real home where fresh test folders live.

 @param home - stand-in real home

 @returns its `temp/agent` folder
 */
function agentFolderOf(home: string,): string {
  return join(home, 'temp', 'agent',);
}

/**
 Checks that a fresh folder sits under the stand-in real home's `temp/agent`.

 @param fresh - fresh folder reported by the fixture

 @param home - stand-in real home
 */
function expectUnderAgent(fresh: string, home: string,): void {
  const agentFolder = agentFolderOf(home,);
  expect(fresh.startsWith(agentFolder,),).toBe(true,);
}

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
      String.raw`import { valuesAtImport } from './read-home-at-import.mjs';`,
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
  readonly status: number;
  readonly stderr: string;
  readonly stdout: string;
}> {
  const env: NodeJS.ProcessEnv = {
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
  delete env.CARGO_HOME;
  delete env.RUSTUP_HOME;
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
  const [code,] = await once(child, 'close',) as readonly unknown[];
  return {
    status: (typeof code) === 'number' ? code : Number.NaN,
    stderr: stderr.join('',),
    stdout: stdout.join('',),
  };
}

/**
 What a fixture report holds.
 */
type FixtureReport = {
  readonly bus: string;
  readonly cache: string;
  readonly cargo: string;
  readonly config: string;
  readonly data: string;
  readonly home: string;
  readonly importBus: string;
  readonly importCache: string;
  readonly importConfig: string;
  readonly importData: string;
  readonly importHome: string;
  readonly importRuntime: string;
  readonly importState: string;
  readonly importTmpdir: string;
  readonly runtime: string;
  readonly rustup: string;
  readonly state: string;
  readonly tmpdir: string;
};

/**
 A fixture test file that prints the environment it and its later import saw.
 */
const REPORTING_BODY = [
  'await describe({',
  String.raw`  name: '',`,
  '  children: [it({',
  String.raw`    name: 'reports',`,
  '    fn: async () => {',
  String.raw`      process.stdout.write('REPORT ' + JSON.stringify({`,
  String.raw`        bus: process.env.DBUS_SESSION_BUS_ADDRESS ?? '${ABSENT}',`,
  String.raw`        cache: process.env.XDG_CACHE_HOME ?? '${ABSENT}',`,
  String.raw`        cargo: process.env.CARGO_HOME ?? '${ABSENT}',`,
  String.raw`        config: process.env.XDG_CONFIG_HOME ?? '${ABSENT}',`,
  String.raw`        data: process.env.XDG_DATA_HOME ?? '${ABSENT}',`,
  String.raw`        home: process.env.HOME ?? '${ABSENT}',`,
  String.raw`        importBus: valuesAtImport.bus,`,
  String.raw`        importCache: valuesAtImport.cache,`,
  String.raw`        importConfig: valuesAtImport.config,`,
  String.raw`        importData: valuesAtImport.data,`,
  String.raw`        importHome: valuesAtImport.home,`,
  String.raw`        importRuntime: valuesAtImport.runtime,`,
  String.raw`        importState: valuesAtImport.state,`,
  String.raw`        importTmpdir: valuesAtImport.tmpdir,`,
  String.raw`        runtime: process.env.XDG_RUNTIME_DIR ?? '${ABSENT}',`,
  String.raw`        rustup: process.env.RUSTUP_HOME ?? '${ABSENT}',`,
  String.raw`        state: process.env.XDG_STATE_HOME ?? '${ABSENT}',`,
  String.raw`        tmpdir: process.env.TMPDIR ?? '${ABSENT}',`,
  String.raw`      }) + '\n');`,
  '    },',
  '  })]',
  '});',
].join('\n',);

/**
 Reads the JSON report one fixture printed.

 @param stdout - everything the fixture printed

 @returns the reported values
 */
function reportOf(stdout: string,): FixtureReport {
  const line = stdout
    .split('\n',)
    .find(entry => entry.startsWith('REPORT ',),);
  if (line === undefined)
    throw new Error(`fixture printed no report: ${stdout}`,);
  const parsed: unknown = JSON.parse(line.slice('REPORT '.length,),);
  if ((typeof parsed) !== 'object')
    throw new Error('fixture report is not an object',);
  if (parsed === null)
    throw new Error('fixture report is null',);
  const values = new Map<string, string>();
  for (const [key, value,] of Object.entries(parsed,) as readonly (readonly [string, unknown])[]) {
    if ((typeof value) === 'string')
      values.set(key, value,);
  }
  function textOf(key: keyof FixtureReport,): string {
    const value = values.get(key,);
    if (value === undefined)
      throw new Error(`fixture report value for ${key} is missing`,);
    return value;
  }
  return {
    bus: textOf('bus',),
    cache: textOf('cache',),
    cargo: textOf('cargo',),
    config: textOf('config',),
    data: textOf('data',),
    home: textOf('home',),
    importBus: textOf('importBus',),
    importCache: textOf('importCache',),
    importConfig: textOf('importConfig',),
    importData: textOf('importData',),
    importHome: textOf('importHome',),
    importRuntime: textOf('importRuntime',),
    importState: textOf('importState',),
    importTmpdir: textOf('importTmpdir',),
    runtime: textOf('runtime',),
    rustup: textOf('rustup',),
    state: textOf('state',),
    tmpdir: textOf('tmpdir',),
  };
}

//endregion Fixtures

await describe({
  name: 'the empty home of a test file',
  concurrency: 1,
  children: [
    it({
      name: 'gives a file started by hand a fresh home, XDG folders and temporary folder before its later import loads',
      fn: async () => {
        await using root = await temporaryRoot('isolated-home-hand-',);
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
        const fresh = report.home;
        expectUnderAgent(fresh, home,);
        expect(report.cache,).toBe(join(fresh, 'cache',),);
        expect(report.config,).toBe(join(fresh, 'config',),);
        expect(report.data,).toBe(join(fresh, 'data',),);
        expect(report.state,).toBe(join(fresh, 'state',),);
        expect(report.runtime,).toBe(join(fresh, 'run',),);
        expect(report.tmpdir,).toBe(join(fresh, 'tmp',),);
        expect(report.bus,).toBe(ABSENT,);
        expect(report.cargo,).toBe(join(home, '.cargo',),);
        expect(report.rustup,).toBe(join(home, '.rustup',),);
        expect(report.importHome,).toBe(fresh,);
        expect(report.importCache,).toBe(join(fresh, 'cache',),);
        expect(report.importConfig,).toBe(join(fresh, 'config',),);
        expect(report.importData,).toBe(join(fresh, 'data',),);
        expect(report.importState,).toBe(join(fresh, 'state',),);
        expect(report.importRuntime,).toBe(join(fresh, 'run',),);
        expect(report.importTmpdir,).toBe(join(fresh, 'tmp',),);
        expect(report.importBus,).toBe(ABSENT,);
        expect(existsSync(fresh,),).toBe(false,);
      },
    },),
    it({
      name: 'does the same for a file started by the test program with its preload',
      fn: async () => {
        await using root = await temporaryRoot('isolated-home-program-',);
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
        expectUnderAgent(report.home, home,);
        expect(report.bus,).toBe(ABSENT,);
        expect(existsSync(report.home,),).toBe(false,);
      },
    },),
    it({
      name: 'leaves a package without the setting running as before',
      fn: async () => {
        await using root = await temporaryRoot('isolated-home-off-',);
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
        expect(report.cargo,).toBe(ABSENT,);
        expect(report.bus,).toBe(SESSION_PLACES.DBUS_SESSION_BUS_ADDRESS,);
        expect(report.runtime,).toBe(SESSION_PLACES.XDG_RUNTIME_DIR,);
        const agentFolder = agentFolderOf(home,);
        const freshFolders = existsSync(agentFolder,)
          ? readdirSync(agentFolder,).filter(name => !name.startsWith('module-test-logs',),)
          : [];
        expect(freshFolders,).toEqual([],);
      },
    },),
    it({
      name: 'removes the fresh folder when the file fails',
      fn: async () => {
        await using root = await temporaryRoot('isolated-home-fail-',);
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
        const agentFolder = agentFolderOf(home,);
        expect(existsSync(agentFolder,),).toBe(true,);
        expect(readdirSync(agentFolder,),).toEqual([],);
      },
    },),
    it({
      name: 'leaves only its own folder under the real home temp/agent when the file is killed',
      fn: async () => {
        await using root = await temporaryRoot('isolated-home-kill-',);
        const home = join(root.path, 'stand-in-home',);
        await mkdir(home, { recursive: true, },);
        const file = await makePackage({
          body: [
            String.raw`process.stdout.write('READY ' + process.env.HOME + '\n');`,
            'setInterval(function keepAlive() {}, 60_000);',
            'await new Promise(() => {});',
          ].join('\n',),
          root: root.path,
          setting: true,
        },);
        const env: NodeJS.ProcessEnv = {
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
        const fresh = line.slice('READY '.length,).trim();
        expectUnderAgent(fresh, home,);
        const agentFolder = agentFolderOf(home,);
        expect(readdirSync(agentFolder,),).toEqual([basename(fresh,),]);
      },
    },),
    it({
      name: 'gives a test that names a real home folder or the real runtime folder the one of the stand-in person',
      fn: async () => {
        await using root = await temporaryRoot('isolated-home-real-',);
        const home = join(root.path, 'stand-in-home',);
        const realFolder = join(home, '.cache', 'locked-tool',);
        await mkdir(realFolder, { recursive: true, },);
        await writeFile(join(realFolder, 'tool.txt',), 'real tool',);
        const file = await makePackage({
          body: [
            `import { realHomePath, realRuntimeDirectory } from ${JSON.stringify(HARNESS)};`,
            String.raw`import { readFile } from 'node:fs/promises';`,
            String.raw`import { join } from 'node:path';`,
            String.raw`const folder = realHomePath('.cache/locked-tool');`,
            'await describe({',
            String.raw`  name: '',`,
            '  children: [it({',
            String.raw`    name: 'reads',`,
            '    fn: async () => {',
            String.raw`      const text = await readFile(join(folder, 'tool.txt'), 'utf8');`,
            String.raw`      process.stdout.write('REAL ' + folder + ' ' + text.trim() + '\n');`,
            String.raw`      process.stdout.write('RUNTIME ' + realRuntimeDirectory() + '\n');`,
            '    },',
            '  })],',
            '});',
          ].join('\n',),
          root: root.path,
          setting: true,
        },);
        const run = await runFixture({ file, home, },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain(`REAL ${realFolder} real tool`,);
        expect(run.stdout,).toContain(`RUNTIME ${SESSION_PLACES.XDG_RUNTIME_DIR}`,);
        const agentFolder = agentFolderOf(home,);
        expect(readdirSync(agentFolder,),).toEqual([],);
      },
    },),
    it({
      name: 'a forgetful write into the home leaves the stand-in real home untouched, and the same write without the setting lands there',
      fn: async () => {
        await using root = await temporaryRoot('isolated-home-write-',);
        const home = join(root.path, 'stand-in-home',);
        await mkdir(home, { recursive: true, },);
        const writeBody = [
          String.raw`import { writeFile } from 'node:fs/promises';`,
          String.raw`import { homedir } from 'node:os';`,
          String.raw`import { join } from 'node:path';`,
          'await describe({',
          String.raw`  name: '',`,
          '  children: [it({',
          String.raw`    name: 'writes',`,
          '    fn: async () => {',
          String.raw`      await writeFile(join(homedir(), 'forgotten.txt'), 'left behind\n');`,
          '    },',
          '  })]',
          '});',
        ].join('\n',);
        const optedIn = await makePackage({
          body: writeBody,
          root: join(root.path, 'in',),
          setting: true,
        },);
        const forgotten = join(home, 'forgotten.txt',);
        const optedInRun = await runFixture({ file: optedIn, home, },);
        expect(optedInRun.status,).toBe(0,);
        expect(existsSync(forgotten,),).toBe(false,);
        const optedOut = await makePackage({
          body: writeBody,
          root: join(root.path, 'out',),
          setting: false,
        },);
        const optedOutRun = await runFixture({ file: optedOut, home, },);
        expect(optedOutRun.status,).toBe(0,);
        expect(existsSync(forgotten,),).toBe(true,);
      },
    },),
  ],
},);
