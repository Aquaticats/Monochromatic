/**
 Exercise the installed command's resolution order with Node standing in for both
 terminals. Nothing in the fixture opens a real terminal or reads the test runner's home.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  mkdir,
  mkdtempDisposable,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';
import { promisify, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region Disposable desktop entries with distinguishable output

/** Built CLI that desktop applications invoke. */
const CLI = fileURLToPath(new URL('../dist/final/node/index.mjs', import.meta.url,),);

/** Preserve Node's typed callback overloads when adapting execFile. */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/** Run the entry point in a fresh environment per assertion. */
const run = promisifyExecFile(execFile,);

/** Desktop entry stored in the lower priority directory and selected by KDE. */
const PREFERRED = 'example.preferred.desktop';

/** The scan visits the user directory first when the preference was missed. */
const FALLBACK = 'example.fallback.desktop';

/**
 Build a fake terminal that prints which entry was chosen.

 @param expression - Node expression identifying this desktop entry

 @returns desktop entry contents
 */
function entry(expression: string,): string {
  return [
    '[Desktop Entry]',
    'Type=Application',
    'Categories=TerminalEmulator;',
    'X-TerminalArgExec=--',
    `Exec=node --print ${expression}`,
    '',
  ].join('\n',);
}

//endregion Disposable desktop entries with distinguishable output

//region Child environments keep both KDE and XDG resolution independent of the host

/**
 Run a desktop selection with no explicit XDG terminal list unless one is requested.

 @param config - how the launcher discovers the preferred account's config folder

 @param override - whether an explicit terminal list overrides KDE

 @returns final line printed by the selected stand-in
 */
async function chosenTerminal({
  config,
  override = false,
}: {
  readonly config: 'unset' | 'empty' | 'relative' | 'custom';
  readonly override?: boolean;
},): Promise<string> {
  await using fixture = await mkdtempDisposable(join(scratchRoot(), 'terminal-exec-kde-',),);
  const home = fixture.path;
  const system = join(home, 'system',);
  const user = join(home, 'user',);
  const configHome = join(home, config === 'custom' ? 'settings' : '.config',);
  const preferredDir = join(system, 'applications',);
  const fallbackDir = join(user, 'applications',);
  await Promise.all([
    mkdir(configHome,),
    mkdir(preferredDir, { recursive: true, },),
    mkdir(fallbackDir, { recursive: true, },),
  ],);
  await Promise.all([
    writeFile(join(configHome, 'kdeglobals',), `[General]\nTerminalService=${PREFERRED}\n`,),
    writeFile(join(preferredDir, PREFERRED,), entry('process.version',),),
    writeFile(join(fallbackDir, FALLBACK,), entry('process.platform',),),
  ],);
  if (override)
    await writeFile(join(configHome, 'xdg-terminals.list',), FALLBACK,);
  const overrides = {
    unset: {},
    empty: { XDG_CONFIG_HOME: '', },
    relative: { XDG_CONFIG_HOME: 'relative', },
    custom: { XDG_CONFIG_HOME: configHome, },
  };
  const secret = 'private-argument-for-the-child-only';
  const logs = join(home, 'logs',);
  const { stdout, stderr, } = await run(process.execPath, [CLI, '--', secret,], {
    cwd: home,
    env: {
      HOME: home,
      MONOCHROMATIC_LOG_DIRECTORY: logs,
      PATH: dirname(process.execPath,),
      XDG_CURRENT_DESKTOP: 'KDE',
      XDG_CONFIG_DIRS: join(home, 'etc',),
      XDG_DATA_HOME: user,
      XDG_DATA_DIRS: system,
      ...overrides[config],
    },
    encoding: 'utf8',
  },);
  const records = (await readdir(logs, { recursive: true, },)).filter(path => path.endsWith('.log.jsonl',));
  const diagnosticText = await Promise.all(records.map(async path => await readFile(join(logs, path,), 'utf8',)),);
  const diagnostics = diagnosticText.join('\n',);
  expect(diagnostics,).toContain('resolved terminal',);
  expect(diagnostics,).not.toContain(secret,);
  expect(stderr,).not.toContain(secret,);
  expect(stdout,).not.toContain(secret,);
  return stdout.trimEnd();
}

//endregion Child environments keep both KDE and XDG resolution independent of the host

await describe({
  name: 'KDE terminal selection in the built command',
  children: [
    ...(['unset', 'empty', 'relative', 'custom',] as const).map(function checkConfig(config,) {
      return it({
        name: `reads the KDE preference with XDG_CONFIG_HOME ${config}`,
        skip: process.platform === 'win32',
        fn: async () => {
          expect(await chosenTerminal({ config, },),).toBe(process.version,);
        },
      },);
    },),
    it({
      name: 'prefers an explicit XDG terminal list over the KDE preference',
      skip: process.platform === 'win32',
      fn: async () => {
        expect(await chosenTerminal({ config: 'unset', override: true, },),).toBe(process.platform,);
      },
    },),
  ],
},);
