/**
 Exercise the built command's executable checks for both PATH names and absolute
 paths. A candidate that exists without the execute bit, or an absolute path
 that names a directory, must not hide a later valid terminal.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/** Built CLI invoked by each case. */
const CLI = fileURLToPath(new URL('../dist/final/node/index.mjs', import.meta.url,),);

/** Text the valid fallback terminal prints when selected. */
const FALLBACK_MARKER = 'fallback-terminal';

/** Name of the non-executable PATH candidate the fixtures create. */
const BAD_PATH_NAME = 'probe-terminal';

/** File mode of a regular file without any execute bit. */
const NON_EXECUTABLE_MODE = 0o644;

/**
 Build a desktop entry that runs the given Exec line.

 @param exec - value placed after `Exec=`

 @returns desktop entry contents with the terminal category

 @example
 ```ts
 const entry = desktopEntry('node --print "\'marker\'"');
 ```
 */
function desktopEntry(exec: string,): string {
  return [
    '[Desktop Entry]',
    'Type=Application',
    'Name=Probe',
    'Categories=TerminalEmulator;',
    `Exec=${exec}`,
    '',
  ].join('\n',);
}

/**
 Run the built CLI in a disposable home whose higher-priority entry names an
 unusable candidate and whose lower-priority entry names a valid terminal.

 @param prepare - creates the bad candidate and answers the Exec value naming it

 @returns status, stdout and stderr of the run
 */
async function runWithBadCandidate({
  prepare,
}: {
  readonly prepare: (home: string,) => Promise<string>;
},) {
  await using home = await mkdtempDisposable(join(scratchRoot(), 'terminal-exec-validate-',),);
  const bin = join(home.path, 'bin',);
  const appsHome = join(home.path, 'data', 'applications',);
  const appsSystem = join(home.path, 'share', 'applications',);
  await Promise.all([
    mkdir(bin, { recursive: true, },),
    mkdir(appsHome, { recursive: true, },),
    mkdir(appsSystem, { recursive: true, },),
  ],);
  const badExec = await prepare(home.path,);
  await Promise.all([
    writeFile(join(appsHome, 'bad.desktop',), desktopEntry(badExec,),),
    writeFile(
      join(appsSystem, 'good.desktop',),
      desktopEntry(`${process.execPath} --print "'${FALLBACK_MARKER}'"`,),
    ),
  ],);

  return spawnSync(
    process.execPath,
    [CLI,],
    {
      cwd: home.path,
      encoding: 'utf8',
      env: {
        HOME: home.path,
        MONOCHROMATIC_LOG_DIRECTORY: join(home.path, 'logs',),
        PATH: bin,
        XDG_CONFIG_DIRS: join(home.path, 'etc',),
        XDG_CONFIG_HOME: join(home.path, '.config',),
        XDG_DATA_DIRS: join(home.path, 'share',),
        XDG_DATA_HOME: join(home.path, 'data',),
      },
    },
  );
}

await describe({
  name: 'terminal executable validation',
  children: [
    it({
      name: 'skips a PATH candidate that exists without the execute bit',
      fn: async () => {
        const result = await runWithBadCandidate({
          async prepare(home,) {
            const candidate = join(home, 'bin', BAD_PATH_NAME,);
            await writeFile(candidate, 'not executable\n',);
            await chmod(candidate, NON_EXECUTABLE_MODE,);
            return BAD_PATH_NAME;
          },
        },);
        expect(result.status,).toBe(0,);
        expect(result.stdout.trimEnd(),).toBe(FALLBACK_MARKER,);
        expect(result.stderr,).toBe('',);
      },
    },),
    it({
      name: 'skips an absolute candidate that names a directory',
      fn: async () => {
        const result = await runWithBadCandidate({
          async prepare(home,) {
            const candidate = join(home, 'candidate-directory',);
            await mkdir(candidate,);
            return candidate;
          },
        },);
        expect(result.status,).toBe(0,);
        expect(result.stdout.trimEnd(),).toBe(FALLBACK_MARKER,);
        expect(result.stderr,).toBe('',);
      },
    },),
    it({
      name: 'skips an absolute file that exists without the execute bit',
      fn: async () => {
        const result = await runWithBadCandidate({
          async prepare(home,) {
            const candidate = join(home, 'candidate-file',);
            await writeFile(candidate, 'not executable\n',);
            await chmod(candidate, NON_EXECUTABLE_MODE,);
            return candidate;
          },
        },);
        expect(result.status,).toBe(0,);
        expect(result.stdout.trimEnd(),).toBe(FALLBACK_MARKER,);
        expect(result.stderr,).toBe('',);
      },
    },),
  ],
},);
