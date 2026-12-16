/**
 Tests that a stream error on the pack-consuming child's stdout becomes a
 measurement failure instead of an uncaught event.
 
 @module
 */

import { spawnSync, } from 'node:child_process';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';

import { fixtureGitEnvironment, } from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Path to the module under test, named as a file URL so the child can import it
 with its module hook installed first.
 */
const PACK_BYTES_URL = pathToFileURL(join(
  import.meta.dirname,
  'pack-bytes.ts',
),).href;

/**
 How long the stand-in child processes stay open before emitting `close`.
 */
const CLOSE_DELAY_MS = 10;

/**
 How long the child running the hook may take before it is killed.
 */
const CHILD_TIMEOUT_MS = 30_000;

/**
 Exit status a killed child reports when it has no own status.
 */
const SIGNALED_CHILD_STATUS = 1;

/**
 A stand-in for `node:child_process`, written by hand: it hands out two
 stand-in children whose streams are the only real behavior this test needs.
 No claim about real `node:child_process` behavior rests on it.
 */
const STAND_IN_CHILD_PROCESS_SOURCE = [
  "import { EventEmitter } from 'node:events';",
  "import { PassThrough, Writable } from 'node:stream';",
  'export const children = [];',
  'export function spawn() {',
  '  const child = new EventEmitter();',
  '  child.stdout = new PassThrough();',
  '  child.stdin = new Writable({ write(_chunk, _encoding, callback) { callback(); } });',
  '  child.exitCode = 0;',
  '  children.push(child);',
  '  return child;',
  '}',
].join('\n',);

/**
 Program run in a child Node process: it registers a module hook that answers
 `node:child_process` with the stand-in, calls `measurePackBytes`, and fails the
 consuming child's stdout stream with an error event.
 */
const CHILD_PROGRAM = [
  "import { registerHooks } from 'node:module';",
  `const standInSource = ${JSON.stringify(STAND_IN_CHILD_PROCESS_SOURCE,)};`,
  "const standInUrl = 'data:text/javascript,' + encodeURIComponent(standInSource);",
  'const hooks = registerHooks({',
  '  resolve(specifier, context, nextResolve) {',
  "    if (specifier === 'node:child_process')",
  '      return { url: standInUrl, shortCircuit: true };',
  '    return nextResolve(specifier, context);',
  '  },',
  '});',
  `const { measurePackBytes } = await import(${JSON.stringify(PACK_BYTES_URL,)});`,
  "const childProcess = await import('node:child_process');",
  "const pending = measurePackBytes({ cwd: '/unused', revListArgs: [], packArgs: [] });",
  'const [producer, consumer] = childProcess.children;',
  "consumer.stdout.destroy(new Error('simulated consumer stdout read failure'));",
  'producer.stdout.end();',
  'setTimeout(() => {',
  "  producer.emit('close', 0);",
  "  consumer.emit('close', 0);",
  `}, ${String(CLOSE_DELAY_MS,)});`,
  'try {',
  '  const bytes = await pending;',
  "  console.log('RESULT', JSON.stringify({ status: 'resolved', bytes }));",
  '}',
  'catch (error) {',
  "  console.log('RESULT', JSON.stringify({ status: 'rejected', name: error.name, message: error.message }));",
  '}',
  'hooks.deregister();',
].join('\n',);

/**
 Result line prefix printed by {@link CHILD_PROGRAM}.
 */
const RESULT_PREFIX = 'RESULT ';

await describe({
  name: 'measurePackBytes stream errors',
  children: [
    it({
      name: 'rejects with CloneSizeError when the consumer stdout emits an error',
      fn: async ({ expect, }) => {
        const child = spawnSync(
          process.execPath,
          [
            '--input-type=module-typescript',
            '--eval',
            CHILD_PROGRAM,
          ],
          {
            cwd: import.meta.dirname,
            encoding: 'utf8',
            env: fixtureGitEnvironment(),
            killSignal: 'SIGKILL',
            timeout: CHILD_TIMEOUT_MS,
          },
        );
        if (child.error !== undefined)
          throw new Error(`the child could not run: ${child.error.message}`,);
        if (child.status !== 0) {
          throw new Error(`the stand-in child exited ${String(child.status ?? SIGNALED_CHILD_STATUS,)}: ${child.stderr}`,);
        }
        const resultLine = child.stdout
          .split('\n',)
          .find(function isResult(line,) {
            return line.startsWith(RESULT_PREFIX,);
          },);
        if (resultLine === undefined)
          throw new Error(`the child printed no result line: ${child.stdout}`,);
        const result = JSON.parse(resultLine.slice(RESULT_PREFIX.length,),) as {
          readonly status: string;
          readonly name?: string;
        };

        expect(result.status,).toBe('rejected',);
        expect(result.name,).toBe('CloneSizeError',);
      },
    }),
  ],
},);
