// Moved 2026-12-20 by the advisor package move into `package/advisor` (`doc/planning/claude-code-mcp-advisor.md`); the path below is historical: `package/agent-harness-shared/advisor` is now `package/advisor/core`.
/**
 Asks Pi, over RPC, whether a reload re-reads a built `.mjs` file whose bytes changed on disk while the session ran.

 This is the question the plugin's reload rests on, and nothing in Pi's documentation answers it: `docs/extensions.md` says
 `ctx.reload()` runs "the same reload flow as `/reload`", and nothing says whether the module itself is imported again. So the probe
 changes the file from outside the session and sends the built-in `/reload` command, with no plugin of this round in the settings.

 The fixture's settings hold one stand-in plugin, under `packages`, from the fixture checkout. Its built file is rewritten to a new word
 at a moment this script chooses, and the session's notifications say which word the module held when Pi imported it.

 Run: `node --experimental-strip-types <this file>`; the home and the checkout are the control's.
 */

import { spawn, } from 'node:child_process';
import { mkdir, readFile, writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

/**
 The round's scratch folder.
 */
const SCRATCH = '~/temp/agent/pi-plugin-refresh-before-load-starts-pi-without-a-wait-refreshes-the-checkout-it-lives-in-and-reloads-when-a-file-was-rebuilt-scratch';

/**
 The fixture checkout.
 */
const CHECKOUT = join(SCRATCH, 'control', 'checkout',);

/**
 The disposable home.
 */
const HOME = join(SCRATCH, 'control', 'home',);

/**
 Pi, the installed 1.7.0 the driver's own runs use.
 */
const PI = '~/Monochromatic/.claude/worktrees/pi-pi-plugin-refresh-before-load-starts-pi-without-a-wait-refreshes-the-checkout-it-lives-in-and-reloads-when-a-file-was-rebuilt/package/agent-harness-shared/advisor/node_modules/.bin/pi';

/**
 The stand-in plugin's built file, which the probe rewrites behind the session's back.
 */
const BUILT_FILE = join(CHECKOUT, 'package', 'pi-plugin', 'standin', 'dist', 'final', 'node', 'index.mjs',);

/**
 How long Pi is given to come up and fire `session_start` before the file is rewritten and `/reload` is sent.
 */
const MILLISECONDS_BEFORE_THE_RELOAD = 6_000;

/**
 How long the whole probe may run.
 */
const MILLISECONDS_OF_THE_PROBE = 20_000;

/**
 Builds the text of the stand-in plugin's built file for a word.

 @param word - the word the module says

 @returns the built file's text
 */
function builtFileOf({ word, }: { readonly word: string },): string {
  return `import { appendFileSync } from 'node:fs';
const WORD = '${word}';
process.stdout.write(\`standin-module: \${WORD}\\n\`);
appendFileSync(process.env.PROBE_LOG ?? '/dev/null', \`\${String(Date.now())} module-evaluated: standin (.mjs, under packages) \${WORD}\\n\`);
function standin(pi) {
  pi.on('session_start', function sayWhichWord(event, context) {
    appendFileSync(process.env.PROBE_LOG ?? '/dev/null', \`\${String(Date.now())} session-start: standin (.mjs, under packages) \${WORD} (\${String(event.reason)}) factory-ran\\n\`);
    context.ui?.notify?.(\`standin-session: \${WORD} (\${event.reason})\`, 'info');
  },);
}
export { standin as default };
`;
}

/**
 Waits a while.

 @param milliseconds - how long

 @returns nothing, once the time has passed
 */
async function wait({ milliseconds, }: { readonly milliseconds: number },): Promise<void> {
  const { promise, resolve, } = Promise.withResolvers<void>();
  setTimeout(resolve, milliseconds,);
  return await promise;
}

// The log this probe's two modules append to, which says when a module was evaluated and when a factory ran.
await mkdir(join(SCRATCH, 'control', 'logs',), { recursive: true, },);

// The session starts on a built file that says BEFORE.
await writeFile(BUILT_FILE, builtFileOf({ word: 'BEFORE', },), { encoding: 'utf8', },);

/**
 Pi, driven over RPC.
 */
const pi = spawn(
  PI,
  ['--mode', 'rpc', '--offline', '--no-session',],
  {
    cwd: CHECKOUT,
    env: {
      ...process.env,
      HOME,
      PROBE_LOG: join(SCRATCH, 'control', 'logs', 'module-imports.log',),
    },
    stdio: ['pipe', 'pipe', 'pipe',],
  },
);

/**
 Everything Pi said on its standard output.
 */
let answer = '';
pi.stdout.setEncoding('utf8',);
pi.stdout.on('data', function keep(part: string,) {
  answer += part;
},);
pi.stderr.setEncoding('utf8',);
pi.stderr.on('data', function keep(part: string,) {
  process.stderr.write(`pi stderr: ${part}`,);
},);

await wait({ milliseconds: MILLISECONDS_BEFORE_THE_RELOAD, },);
// The file changes behind the session's back, exactly as a rebuild would change it.
await writeFile(BUILT_FILE, builtFileOf({ word: 'AFTER', },), { encoding: 'utf8', },);
pi.stdin.write(`${JSON.stringify({ id: 'reload-1', type: 'prompt', message: '/probe-reload', },)}\n`,);
await wait({ milliseconds: MILLISECONDS_OF_THE_PROBE - MILLISECONDS_BEFORE_THE_RELOAD, },);
pi.stdin.end();
pi.kill('SIGTERM',);
await new Promise(function whenExited(done,) {
  pi.once('exit', done,);
},);

process.stdout.write(`--- Pi's records ---\n${answer}\n`,);
process.stdout.write(`--- the built file now holds ---\n${await readFile(BUILT_FILE, { encoding: 'utf8', },)}\n`,);
