/**
 Exercise the built command's exit status when its child ends normally or by a
 signal. A normal code passes through; death by signal N follows the shell's
 `128 + N` convention instead of the command-not-found code 127.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { constants, } from 'node:os';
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

/** Exit status a shell reports for a child killed by a signal offset. */
const SIGNAL_EXIT_CODE_OFFSET = 128;

/** Ordinary nonzero exit code the normal-exit control passes through. */
const NORMAL_EXIT_CODE = 7;

/**
 Run the built command with one terminal entry that executes the given Node
 expression.

 @param expression - JavaScript source passed to `node --eval`

 @returns status, stdout and stderr of the run
 */
async function runTerminalExpression(expression: string,) {
  await using home = await mkdtempDisposable(join(scratchRoot(), 'terminal-exec-exit-',),);
  const apps = join(home.path, 'data', 'applications',);
  await mkdir(apps, { recursive: true, },);
  await writeFile(
    join(apps, 'probe.desktop',),
    [
      '[Desktop Entry]',
      'Type=Application',
      'Name=Probe',
      'Categories=TerminalEmulator;',
      `Exec=${process.execPath} --eval "${expression}" --`,
      '',
    ].join('\n',),
  );
  return spawnSync(
    process.execPath,
    [CLI,],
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
  name: 'child exit status propagation',
  children: [
    it({
      name: 'passes through a normal nonzero exit code',
      fn: async () => {
        const result = await runTerminalExpression(`process.exit(${String(NORMAL_EXIT_CODE,)})`,);
        expect(result.status,).toBe(NORMAL_EXIT_CODE,);
        expect(result.stdout,).toBe('',);
        expect(result.stderr,).toBe('',);
      },
    },),
    it({
      name: 'reports death by SIGTERM as 128 + the signal number',
      fn: async () => {
        const result = await runTerminalExpression("process.kill(process.pid, 'SIGTERM')",);
        expect(result.status,).toBe(SIGNAL_EXIT_CODE_OFFSET + constants.signals.SIGTERM,);
        expect(result.status,).not.toBe(127,);
        expect(result.stdout,).toBe('',);
        expect(result.stderr,).toBe('',);
      },
    },),
  ],
},);
