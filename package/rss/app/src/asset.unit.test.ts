/**
 Regression coverage for issue 2637: the client bundle read used the
 cwd-relative path `./dist/client/client.js` while the sibling CSS read was
 module-relative, so starting the server from any other working directory threw
 ENOENT at module load.
 */

import { execFile, } from 'node:child_process';
import { mkdtempDisposable, readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { promisify, } from 'node:util';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Built test entry the child process imports from the foreign working directory.
 */
const TESTING_MODULE_URL = new URL('../dist/final/node/testing.mjs', import.meta.url).href;

/**
 Built client bundle whose text the module must read regardless of the process
 working directory.
 */
const CLIENT_BUNDLE_URL = new URL('../dist/client/client.js', import.meta.url);

/**
 Expected client bundle text, read from a module-relative URL in the test.
 */
const EXPECTED_JS = await readFile(CLIENT_BUNDLE_URL, 'utf8',);

/**
 `execFile` with a promise result, typed through Node's own adapter contract.

 The generic `promisify(execFile)` form trips `strict-void-return`
 (`doc/troubleshooting/oxlint-promisify-void-return.md`).
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs one child process and waits for its end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 Milliseconds one child process may take: far above a Node start on a loaded
 host, so a slow start is reported as a slow start and never waits forever.
 */
const CHILD_DEADLINE_MS = 30_000;

await describe({
  name: 'asset client bundle read',
  children: [
    it({
      name: 'loads the module from a working directory outside the package and reads the full client bundle',
      fn: async () => {
        await using foreignDirectory = await mkdtempDisposable(
          join(scratchRoot(), 'rss-asset-cwd-',),
        );
        const script = `try {
  const m = await import(${JSON.stringify(TESTING_MODULE_URL)});
  process.stdout.write("OK " + String(m.js.length));
} catch (error) {
  process.stdout.write("ERROR " + (error && error.code ? error.code : "Error"));
}`;
        const done = await execFileAsync(
          process.execPath,
          [
            '--input-type=module',
            '--eval',
            script,
          ],
          {
            encoding: 'utf8',
            timeout: CHILD_DEADLINE_MS,
            killSignal: 'SIGKILL',
            cwd: foreignDirectory.path,
          },
        );
        const line = done.stdout.trim();

        expect(line,).toBe(`OK ${String(EXPECTED_JS.length,)}`,);
      },
    },),
  ],
},);
