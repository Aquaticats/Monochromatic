/**
 Makes the fixture of this round's controls: a throwaway Git checkout holding one stand-in plugin, a copy of this plugin, and the
 driver's own refresh program; and a disposable home whose Pi settings have the account's shape (stand-in plugins under `packages`,
 this plugin under `extensions`).

 Every path here is absolute and inside the round's scratch folder. The account's `~/.pi` is never read, copied or written.

 Run: `node --experimental-strip-types <this file>`.
 */

import {
  cp,
  lstat,
  mkdir,
  readFile,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { dirname, join, } from 'node:path';

/**
 The round's scratch folder.
 */
const SCRATCH = '/home/user/temp/agent/pi-plugin-refresh-before-load-starts-pi-without-a-wait-refreshes-the-checkout-it-lives-in-and-reloads-when-a-file-was-rebuilt-scratch';

/**
 The worktree this round works in, whose packages the fixture copies.
 */
const WORKTREE = '/home/user/Monochromatic/.claude/worktrees/pi-pi-plugin-refresh-before-load-starts-pi-without-a-wait-refreshes-the-checkout-it-lives-in-and-reloads-when-a-file-was-rebuilt';

/**
 The fixture checkout, which stands in for this repository's main checkout.
 */
const CHECKOUT = join(SCRATCH, 'control', 'checkout',);

/**
 The disposable home Pi and the driver run with.
 */
const HOME = join(SCRATCH, 'control', 'home',);

/**
 The stand-in plugin's folder.
 */
const STANDIN = join(CHECKOUT, 'package', 'pi-plugin', 'standin',);

/**
 The copy of the plugin under test, at the place the refresh program expects to find it.
 */
const PLUGIN = join(CHECKOUT, 'package', 'pi-plugin', 'refresh-before-load',);

/**
 The copy of the driver, which holds the refresh program the plugin runs.
 */
const DRIVER = join(CHECKOUT, 'package', 'pi-shared', 'subagent-driver',);

/**
 Writes a file, making its folder first.

 @param path - the file to write

 @param text - what it holds
 */
async function write({ path, text, }: { readonly path: string; readonly text: string },): Promise<void> {
  await mkdir(dirname(path,), { recursive: true, },);
  await writeFile(path, text, { encoding: 'utf8', },);
}

/**
 Links a folder the worktree's own install made, and leaves a link a previous run of this script made alone.

 @param from - the folder to link to

 @param to - the link to make
 */
async function link({ from, to, }: { readonly from: string; readonly to: string },): Promise<void> {
  await mkdir(dirname(to,), { recursive: true, },);
  try {
    await lstat(to,);
    return;
  }
  catch {
    await symlink(from, to, 'dir',);
  }
}

/**
 Copies a folder tree.

 @param from - the folder to copy

 @param to - where it goes
 */
async function copy({ from, to, }: { readonly from: string; readonly to: string },): Promise<void> {
  await mkdir(dirname(to,), { recursive: true, },);
  await cp(from, to, { recursive: true, force: true, },);
}

/**
 The text of the stand-in plugin's source, which names the word its built file must hold after a rebuild.

 @param word - the word the source says

 @returns the source
 */
function standinSource({ word, }: { readonly word: string },): string {
  return `// A stand-in Pi plugin for this round's controls. It says which word its own module held when Pi imported it, on the plugin's
// standard output and in one notification, so a session that re-imports it after a rebuild shows the new word and a session that keeps
// the old file shows the old one. Nothing here claims anything about a real plugin's behaviour.

const WORD = '${word}';

process.stdout.write(\`standin-module: \${WORD}\\n\`);

export default function standin(pi) {
  pi.on('session_start', function sayWhichWord(event, context) {
    context.ui?.notify?.(\`standin-session: \${WORD} (\${event.reason})\`, 'info');
  },);
}
`;
}

/**
 The text of the stand-in plugin's built file, in the shape a build emits: the same module, already bundled.

 @param word - the word the built file says

 @returns the built file's text
 */
function standinBuilt({ word, }: { readonly word: string },): string {
  return `const WORD = '${word}';
process.stdout.write(\`standin-module: \${WORD}\\n\`);
function standin(pi) {
  pi.on('session_start', function sayWhichWord(event, context) {
    context.ui?.notify?.(\`standin-session: \${WORD} (\${event.reason})\`, 'info');
  },);
}
export { standin as default };
`;
}

/**
 The stand-in plugin's manifest, which names the built file Pi loads.
 */
const STANDIN_MANIFEST = `${JSON.stringify(
  {
    name: '@monochromatic-dev/pi-plugin-standin',
    description: 'A stand-in Pi plugin for the refresh-before-load control, which says which word its module held',
    type: 'module',
    private: true,
    version: '0.0.1',
    pi: { extensions: ['./dist/final/node/index.mjs',], },
    files: ['dist/final', 'src',],
  },
  null,
  2,
)}\n`;

/**
 The bundler configuration the driver's refresh runs in a plugin's folder, which emits the file the manifest names.
 */
const STANDIN_BUNDLER_CONFIG = `// The build the driver's refresh runs: \`node <checkout>/node_modules/rolldown/bin/cli.mjs --configLoader native --config
// rolldown.node.config.ts\`, in this folder. It imports nothing, so the fixture needs no workspace package of its own.
export default {
  input: ['src/index.ts'],
  output: {
    file: 'dist/final/node/index.mjs',
    format: 'esm',
  },
};
`;

/**
 The `.gitignore` of the fixture checkout, which keeps the built file out of Git exactly as this repository does.
 */
const FIXTURE_GITIGNORE = `dist/
node_modules
.cache/
`;

//region The checkout

await copy({ from: join(WORKTREE, 'package', 'pi-plugin', 'refresh-before-load', 'src',), to: join(PLUGIN, 'src',), },);
await write({ path: join(PLUGIN, 'package.json',), text: await readFile(join(WORKTREE, 'package', 'pi-plugin', 'refresh-before-load', 'package.json',), { encoding: 'utf8', },), },);
// The plugin imports `@monochromatic-dev/caught-value-core/ts`, which Node resolves from the package's own `node_modules`, so the
// copy gets the link the worktree's install made rather than an install of its own.
await link({
  from: join(WORKTREE, 'package', 'pi-plugin', 'refresh-before-load', 'node_modules',),
  to: join(PLUGIN, 'node_modules',),
},);

await copy({ from: join(WORKTREE, 'package', 'pi-shared', 'subagent-driver', 'src',), to: join(DRIVER, 'src',), },);
await write({ path: join(DRIVER, 'package.json',), text: await readFile(join(WORKTREE, 'package', 'pi-shared', 'subagent-driver', 'package.json',), { encoding: 'utf8', },), },);
await link({
  from: join(WORKTREE, 'package', 'pi-shared', 'subagent-driver', 'node_modules',),
  to: join(DRIVER, 'node_modules',),
},);

await write({ path: join(STANDIN, 'package.json',), text: STANDIN_MANIFEST, },);
await write({ path: join(STANDIN, 'rolldown.node.config.ts',), text: STANDIN_BUNDLER_CONFIG, },);
await write({ path: join(STANDIN, 'src', 'index.ts',), text: standinSource({ word: 'SECOND', },), },);
await write({ path: join(STANDIN, 'dist', 'final', 'node', 'index.mjs',), text: standinBuilt({ word: 'FIRST', },), },);

await write({ path: join(CHECKOUT, '.gitignore',), text: FIXTURE_GITIGNORE, },);
await link({
  from: join(WORKTREE, 'node_modules', 'rolldown',),
  to: join(CHECKOUT, 'node_modules', 'rolldown',),
},);

//endregion The checkout

//region The home

/**
 The agent folder of the disposable home, which is the settings folder Pi reads.
 */
const AGENT_FOLDER = join(HOME, '.pi', 'agent',);

await write({
  path: join(AGENT_FOLDER, 'settings.json',),
  text: `${JSON.stringify(
    {
      // The account's shape, counted on 2026-11-30: the repository's plugin folders under `packages`, and no `extensions` key.
      // This control adds this plugin under `extensions` and keeps the stand-in plugins under `packages`.
      extensions: [PLUGIN,],
      packages: [STANDIN,],
    },
    null,
    2,
  )}\n`,
},);

await write({
  path: join(AGENT_FOLDER, 'models.json',),
  text: `${JSON.stringify(
    {
      // A provider of this fixture's own, answering on the loopback address from a script the control starts. Nothing here reaches
      // a real model.
      providers: {
        'standin-model': {
          baseUrl: `http://127.0.0.1:${process.env.STANDIN_MODEL_PORT ?? '8731'}/v1`,
          api: 'openai-completions',
          apiKey: 'a-made-up-key-for-the-fixture',
          models: [
            {
              id: 'standin-model',
              name: 'Stand-in model of the refresh-before-load control',
              reasoning: false,
              input: ['text',],
              cost: {
                input: 0,
                output: 0,
                cacheRead: 0,
                cacheWrite: 0,
              },
              contextWindow: 200000,
              maxTokens: 4096,
            },
          ],
        },
      },
    },
    null,
    2,
  )}\n`,
},);

//endregion The home

process.stdout.write(`fixture checkout: ${CHECKOUT}\nfixture home: ${HOME}\n`,);
