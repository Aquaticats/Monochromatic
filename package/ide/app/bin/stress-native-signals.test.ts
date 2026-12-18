/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// Checks of how the stress runner answers SIGINT and SIGTERM.
// What: both signals remove the containers, set the conventional signal exit code, and end through a thrown error
//       instead of process.exit; a child process proves the handler path.
// Why: process.exit skips unwinding and hides the failure from the error channel, while the cleanup must still run.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { waitForChildExit } from './child-process-events.ts';
import { once } from 'node:events';
import { test } from 'node:test';
import { pathToFileURL } from 'node:url';
import { stopForSignal } from './stress-native-signals.ts';

void test('SIGINT and SIGTERM clean up, set their exit code, and throw a failure', () => {
  const previous = process.exitCode;
  let cleaned = 0;
  function cleanUp(): void {
    cleaned += 1;
  }
  {
    using _finallyCleanup = {
      [Symbol.dispose](): void {

        process.exitCode = previous;
  
      }
    };

    for (const [signal, code] of [['SIGINT', 130], ['SIGTERM', 143]] as const) {
      let caught: unknown;
      try {
        stopForSignal({ signal, cleanUp });
      } catch (error) {
        caught = error;
      }
      assert.equal(cleaned, signal === 'SIGINT' ? 1 : 2, `${signal} runs the cleanup`);
      assert.equal(process.exitCode, code, `${signal} sets the signal exit code`);
      assert.ok((Error.isError(caught,)) && caught.message.includes(signal), `${signal} throws an error naming it`);
    }
  
  }
});

void test('a process receiving SIGTERM runs cleanup and exits through the thrown error', async () => {
  const moduleUrl = pathToFileURL(new URL('stress-native-signals.ts', import.meta.url).pathname).href;
  const child = spawn(process.execPath, ['--input-type=module-typescript', '-e', `const { registerStopHandlers } = await import(${JSON.stringify(moduleUrl)}); registerStopHandlers(() => console.log('CLEANED')); console.log('READY'); setInterval(() => {}, 1000);`], { stdio: ['ignore', 'pipe', 'pipe'] });
  let stdout = '';
  let stderr = '';
  child.stdout.on('data', chunk => {
    stdout += chunk; 
  });
  child.stderr.on('data', chunk => {
    stderr += chunk; 
  });
  const exited = waitForChildExit(child);
  {
    using _finallyCleanup = {
      [Symbol.dispose](): void {

        if ((child.exitCode === null) && (child.signalCode === null)) child.kill('SIGKILL');
  
      }
    };

    const readyDeadline = Date.now() + 10_000;
    while (!stdout.includes('READY')) {
      if (Date.now() > readyDeadline) throw new Error(`child did not become ready: ${  stderr}`);
      await new Promise(function waitTick(_resolve) {
        setTimeout(_resolve, 50); 
      });
    }
    child.kill('SIGTERM');
    const timer: { current?: ReturnType<typeof setTimeout> } = {};
    const { code, signal } = await Promise.race([
      exited,
      new Promise<never>((_resolve, reject) => { timer.current = setTimeout(() => reject(new Error('child did not exit')), 10_000); }),
    ]);
    if (timer.current !== undefined) clearTimeout(timer.current);
    assert.equal(signal, null, 'the child exited through Node, not by the signal');
    assert.notEqual(code, 0, 'the thrown error fails the process');
    assert.ok(stdout.includes('CLEANED'), 'cleanup ran before the error ended the process');
    assert.ok(stderr.includes('stopped by SIGTERM'), 'the failure names the signal');
  
  }
});
/* oxlint-enable eslint/no-await-in-loop */
/* oxlint-enable test-import/require-eventual-artifact */
