/**
 Exercise desktop-entry string escapes in the built command's `Exec` value.
 The Desktop Entry Specification applies the string escape rule before the
 Exec quoting rule, so a quoted executable path can carry \s, \\$ and \\\\ in
 the file and reach the resolver as the real path.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  mkdir,
  mkdtempDisposable,
  symlink,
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

/** Text the escaped terminal prints when selected. */
const ESCAPED_MARKER = 'escaped-terminal';

/** Text the lower-priority terminal prints if the escaped entry is rejected. */
const FALLBACK_MARKER = 'fallback-terminal';

/** File name of the terminal symlink inside each fixture directory. */
const TERMINAL_NAME = 'term';

/**
 One directory name as it appears on disk and as the desktop entry spells it.

 The raw spelling carries the Desktop Entry Specification string escapes:
 \s for a space, \\$ for a quoted dollar sign, and \\\\ for a literal backslash.
 */
const ESCAPED_DIRECTORIES = [
  {
    name: 'a space written as \\s',
    actual: 'My Term',
    raw: String.raw`My\sTerm`,
  },
  {
    name: 'a dollar written as \\\\$',
    actual: 'My$Term',
    raw: String.raw`My\\$Term`,
  },
  {
    name: 'a backslash written as four backslashes',
    actual: 'My\\Term',
    raw: String.raw`My\\\\Term`,
  },
] as const;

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
 Run the built command with an escaped terminal path above a plain fallback.

 @param directory - actual and raw spelling of the directory holding the terminal

 @returns status, stdout and stderr of the run
 */
async function runEscapedEntry({
  directory,
}: {
  readonly directory: (typeof ESCAPED_DIRECTORIES)[number];
},) {
  await using home = await mkdtempDisposable(join(scratchRoot(), 'terminal-exec-escapes-',),);
  const escapedDirectory = join(home.path, directory.actual,);
  const appsHome = join(home.path, 'data', 'applications',);
  const appsSystem = join(home.path, 'share', 'applications',);
  await Promise.all([
    mkdir(escapedDirectory, { recursive: true, },),
    mkdir(appsHome, { recursive: true, },),
    mkdir(appsSystem, { recursive: true, },),
  ],);
  await Promise.all([
    symlink(process.execPath, join(escapedDirectory, TERMINAL_NAME,),),
    writeFile(
      join(appsHome, 'escaped.desktop',),
      desktopEntry(
        `"${join(home.path, directory.raw, TERMINAL_NAME,)}" --print "'${ESCAPED_MARKER}'"`,
      ),
    ),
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
  name: 'desktop entry Exec string escapes',
  children: [
    ...ESCAPED_DIRECTORIES.map(function checkEscapedDirectory(directory,) {
      return it({
        name: `resolves an executable path containing ${directory.name}`,
        fn: async () => {
          const result = await runEscapedEntry({ directory, },);
          expect(result.status,).toBe(0,);
          expect(result.stdout.trimEnd(),).toBe(ESCAPED_MARKER,);
          expect(result.stderr,).toBe('',);
        },
      },);
    },),
  ],
},);
