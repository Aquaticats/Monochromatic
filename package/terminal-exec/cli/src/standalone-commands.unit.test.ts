/**
 Exercise the installed command names without the checkout, the reference script
 or its system data. Only Node and the command under test are on each PATH.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  cp,
  mkdir,
  mkdtempDisposable,
  readFile,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region Only the installed files and a terminal stand-in are visible

/** GIO looks for this exact spelling, even when the other command is available. */
const GIO_COMMAND = 'xdg-terminal-exec';

/** Command for callers that do not need the GIO spelling. */
const DIRECT_COMMAND = 'terminal-exec';

/** The stand-in reports the actual arguments without interpreting them as a command. */
const TERMINAL_ENTRY = [
  '[Desktop Entry]',
  'Type=Application',
  'Categories=TerminalEmulator;',
  'Exec=node --print "JSON.stringify(process.argv.slice(1))" --',
  '',
].join('\n',);

/** Include arguments that must survive both option parsing and the final spawn. */
const CHILD = ['arch-update', 'two words', 'a;"$b', '', '--print-id',] as const;

/**
 Install only the requested entry point in a disposable home.
 The desktop file deliberately omits its execution flag to exercise the built-in default.

 @param command - name visible to the caller

 @param args - arguments as supplied by the caller

 @returns observed output and status of the command and its child
 */
async function launch({
  command,
  args,
}: {
  readonly command: string;
  readonly args: readonly string[];
},) {
  const metadata = await readFile(new URL('../package.json', import.meta.url,), 'utf8',);
  const manifest = JSON.parse(metadata,) as { readonly bin?: Readonly<Record<string, unknown>>; };
  const target = manifest.bin?.[command];
  if ((typeof target) !== 'string')
    throw new Error(`package.json does not provide ${command}`,);

  await using home = await mkdtempDisposable(join(scratchRoot(), 'terminal-exec-standalone-',),);
  const bin = join(home.path, 'bin',);
  const modules = join(home.path, 'bundle',);
  const data = join(home.path, 'data',);
  const apps = join(data, 'applications',);
  const source = join(import.meta.dirname, '..', target,);
  await Promise.all([
    mkdir(bin,),
    mkdir(apps, { recursive: true, },),
    cp(dirname(source,), modules, { recursive: true, },),
  ],);
  await Promise.all([
    symlink(process.execPath, join(bin, 'node',),),
    symlink(join(modules, basename(target,),), join(bin, command,),),
    writeFile(join(apps, 'example.terminal.desktop',), TERMINAL_ENTRY,),
  ],);

  return spawnSync(command, args, {
    cwd: home.path,
    encoding: 'utf8',
    env: {
      HOME: home.path,
      MONOCHROMATIC_LOG_DIRECTORY: join(home.path, 'logs',),
      PATH: bin,
      XDG_CONFIG_DIRS: join(home.path, 'etc',),
      XDG_DATA_DIRS: join(home.path, 'share',),
      XDG_DATA_HOME: data,
    },
  },);
}

//endregion Only the installed files and a terminal stand-in are visible

await describe({
  name: 'standalone terminal commands without the reference script or its system list',
  children: [
    ...[DIRECT_COMMAND, GIO_COMMAND,].map(function checkCommand(command,) {
      return it({
        name: `${command} runs the selected terminal with only Node on its search path`,
        skip: process.platform === 'win32',
        fn: async () => {
          const result = await launch({ command, args: CHILD, },);
          expect(result.error,).toBeUndefined();
          expect(result.status,).toBe(0,);
          expect(result.stderr,).toBe('',);
          expect(result.stdout.trimEnd(),).toBe(JSON.stringify(['-e', ...CHILD,],),);
        },
      },);
    },),
    ...['--print-id', '--print-cmd=:', '--print-path', '--print-content', '--test',].map(function preview(option,) {
      return it({
        name: `a ${option} preview request never starts a terminal or discloses child arguments`,
        skip: process.platform === 'win32',
        fn: async () => {
          const args = [option, '--', ...CHILD,];
          const result = await launch({ command: GIO_COMMAND, args, },);
          expect(result.stdout,).toBe('',);
          expect(result.stderr,).toContain('preview',);
          expect(result.stderr,).not.toContain(CHILD[0],);
          expect(result.status,).toBe(1,);
        },
      },);
    },),
    it({
      name: 'shows help without running the supplied command',
      skip: process.platform === 'win32',
      fn: async () => {
        const args = ['--help', '--', ...CHILD,];
        const result = await launch({ command: GIO_COMMAND, args, },);
        expect(result.status,).toBe(0,);
        expect(result.stdout,).toContain(DIRECT_COMMAND,);
        expect(result.stdout,).not.toContain(CHILD[0],);
        expect(result.stderr,).toBe('',);
      },
    },),
  ],
},);
