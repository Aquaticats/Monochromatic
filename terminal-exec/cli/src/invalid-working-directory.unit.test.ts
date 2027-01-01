/**
 Exercise the built command's `--dir` fallback on a terminal entry that declares
 no TerminalArgDir. A missing directory must fail as a diagnostic naming `--dir`
 rather than as an unhandled chdir stack, and an existing directory must become
 the child's working directory.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  mkdir,
  mkdtempDisposable,
  realpath,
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

/** Desktop entry with a terminal stand-in that reports its own working directory. */
const TERMINAL_ENTRY = [
  '[Desktop Entry]',
  'Type=Application',
  'Name=Probe',
  'Categories=TerminalEmulator;',
  `Exec=${process.execPath} --print "process.cwd()"`,
  '',
].join('\n',);

/**
 Run the built command against a disposable home with one plain terminal entry.

 @param args - command arguments for the launcher

 @param prepare - creates any directory the arguments name and answers its path

 @returns status, stdout and stderr of the run
 */
async function runWithDir({
  args,
  prepare,
}: {
  readonly args: (directory: string,) => readonly string[];
  readonly prepare: (home: string,) => Promise<string>;
},) {
  await using home = await mkdtempDisposable(join(scratchRoot(), 'terminal-exec-dir-',),);
  const apps = join(home.path, 'data', 'applications',);
  await mkdir(apps, { recursive: true, },);
  await writeFile(join(apps, 'plain.desktop',), TERMINAL_ENTRY,);
  const directory = await prepare(home.path,);
  return spawnSync(
    process.execPath,
    [CLI, ...args(directory,),],
    {
      cwd: home.path,
      encoding: 'utf8',
      env: {
        HOME: home.path,
        MONOCHROMATIC_LOG_DIRECTORY: join(home.path, 'logs',),
        PATH: join(home.path, 'bin',),
        XDG_CONFIG_DIRS: join(home.path, 'etc',),
        XDG_CONFIG_HOME: join(home.path, '.config',),
        XDG_DATA_DIRS: join(home.path, 'share',),
        XDG_DATA_HOME: join(home.path, 'data',),
      },
    },
  );
}

await describe({
  name: 'working directory fallback for --dir',
  children: [
    it({
      name: 'names --dir and the missing path without a chdir stack trace',
      fn: async () => {
        let missing = '';
        const result = await runWithDir({
          args: directory => [`--dir=${directory}`,],
          async prepare(home,) {
            missing = join(home, 'no-such-directory',);
            return missing;
          },
        },);
        expect(result.status,).toBe(2,);
        expect(result.stdout,).toBe('',);
        expect(result.stderr,).toContain('--dir',);
        expect(result.stderr,).toContain(missing,);
        expect(result.stderr,).not.toContain('    at ',);
      },
    },),
    it({
      name: 'changes to an existing --dir directory before launching',
      fn: async () => {
        let expected = '';
        const result = await runWithDir({
          args: directory => [`--dir=${directory}`,],
          async prepare(home,) {
            const existing = join(home, 'working-directory',);
            await mkdir(existing,);
            expected = await realpath(existing,);
            return existing;
          },
        },);
        expect(result.status,).toBe(0,);
        expect(result.stdout.trimEnd(),).toBe(expected,);
        expect(result.stderr,).toBe('',);
      },
    },),
  ],
},);
