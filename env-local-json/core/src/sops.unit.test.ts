/**
 sops decrypt capture: the decrypt seam returns the child's whole stdout,
 and a child that ends non-zero still classifies as a decrypt failure.

 The capture regression this guards: joining captured chunks at the child's
 `exit` event truncates the tail, because the stdout pipe can still hold
 unread data after `exit` fires. A truncated join surfaces upstream as
 "decrypted env store ... is not valid JSON" whenever the document spans more
 than one pipe read.

 @module
 */

import { once, } from 'node:events';
import {
  chmod,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { PassThrough, } from 'node:stream';
import { setTimeout as delay, } from 'node:timers/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createTempRoot,
  readerEnvironment,
} from './fixture.ts';
import {
  collectChildStdout,
  EnvLocalJsonDecryptError,
  MAX_SOPS_OUTPUT_BYTES,
  runSopsDecrypt,
  SOPS_TIMEOUT_MS,
} from '../dist/final/node/testing.mjs';

//region Constants

/**
 Payload text length: three quarters of a mebibyte in text, far beyond one
 pipe buffer so the capture spans many reads, and under
 `MAX_SOPS_OUTPUT_BYTES` (1 MiB) so no overflow path can fire.
 */
const PAYLOAD_TEXT_BYTES = 3 * (2 ** 18);

/**
 Concurrent decrypt count: the live failure surfaced while a pi startup ran
 several store reads at once, so the guard reproduces that shape.
 */
const CONCURRENT_DECRYPTS = 8;

/**
 Payload text length of each concurrent decrypt: large enough to span pipe
 reads while the parent juggles every child at once.
 */
const CONCURRENT_PAYLOAD_TEXT_BYTES = 2 ** 18;

/**
 Output bound handed to the synthetic capture seam: far above the tiny
 synthetic document so no overflow path can fire.
 */
const SYNTHETIC_CAPTURE_BOUND = 2 ** 16;

/**
 How long a caller-abort synthetic child stays alive if no signal ends it.
 */
const CALLER_ABORT_CHILD_LIFETIME_MS = 1_500;

/**
 How often the test looks for a synthetic child's process id marker while it
 waits for the child to start. One hundredth of the child's finite lifetime,
 so a started child is seen long before it ends itself.
 */
const CHILD_PID_POLL_INTERVAL_MS = CALLER_ABORT_CHILD_LIFETIME_MS / 100;

/**
 How long the test waits for a synthetic child to record its process id. The
 product's own sops timeout bounds the same run.
 */
const CHILD_PID_WAIT_TIMEOUT_MS = SOPS_TIMEOUT_MS;

/**
 Extra time a late-reply child lives past the real sops timeout.
 */
const LATE_REPLY_EXTRA_MS = 10_000;

/**
 Grace above the real sops timeout for the timed-out read to settle.
 */
const TIMEOUT_SETTLE_GRACE_MS = 5_000;

/**
 How long an oversized-output child stays alive if no signal ends it.
 */
const OVERFLOW_CHILD_LIFETIME_MS = 8_000;

/**
 Grace for the oversized-output read to settle and stop its child.
 */
const OVERFLOW_SETTLE_GRACE_MS = 5_000;

/**
 Marker inside fake reply documents that must never reach an error.
 */
const SYNTHETIC_REPLY_MARKER = 'synthetic-dummy-reply-marker';

//endregion Constants

//region Helpers

/**
 Writes a fake `sops` executable that prints one fixed document in two large
 chunks and then ends, the shape that left the tail unflushed at `exit`.

 @param root - disposable directory that holds the fake executable

 @param payload - document the fake prints to stdout

 @param exitCode - exit status the fake reports

 @returns path of the fake executable

 @example
 ```ts
 const fake = await writeFakeSops({ root, payload, exitCode: 0 });
 ```
 */
async function writeFakeSops({
  root,
  payload,
  exitCode,
}: {
  readonly root: string;
  readonly payload: string;
  readonly exitCode: number;
},): Promise<string> {
  /**
   Path of the fake executable.
   */
  const path = join(
    root,
    'fake-sops',
  );
  /**
   Script that rebuilds the payload from its length and prints it in halves.
   */
  const script = [
    '#!/usr/bin/env node',
    `const payload = JSON.stringify('x'.repeat(${String(payload.length - 2,)}));`,
    'process.stdout.write(payload.slice(0, Math.floor(payload.length / 2)));',
    'process.stdout.write(payload.slice(Math.floor(payload.length / 2)));',
    `process.exitCode = ${String(exitCode,)};`,
    '',
  ]
    .join('\n',);
  await writeFile(
    path,
    script,
    {
      mode: 0o700,
    },
  );
  await chmod(
    path,
    0o700,
  );
  return path;
}

/**
 Paths a synthetic child uses to leave process evidence in its disposable root.
 */
type SyntheticChildPaths = {
  /**
   Executable script path.
   */
  readonly executablePath: string;

  /**
   File holding the child's own process id, written once its SIGTERM handler is
   installed.
   */
  readonly pidPath: string;

  /**
   File the child writes when its finite lifetime ends naturally.
   */
  readonly finishedPath: string;
};

/**
 Writes a finite synthetic executable that ignores SIGTERM, records its process
 id once that handler is installed, prints a fixed reply, and marks only a
 natural end.

 @param root - disposable directory holding the executable and markers

 @param fileName - unique name prefix for the executable and marker files

 @param stdoutText - text the executable prints to standard output

 @param lifetimeMilliseconds - how long it waits before ending naturally

 @returns executable and evidence paths

 @example
 ```ts
 const fake = await writeSyntheticSops({ root, fileName: 'fake', stdoutText: '{}', lifetimeMilliseconds: 0 });
 ```
 */
async function writeSyntheticSops({
  root,
  fileName,
  stdoutText,
  lifetimeMilliseconds,
}: {
  readonly root: string;
  readonly fileName: string;
  readonly stdoutText: string;
  readonly lifetimeMilliseconds: number;
},): Promise<SyntheticChildPaths> {
  /**
   Path of the synthetic executable.
   */
  const executablePath = join(
    root,
    `${fileName}.mjs`,
  );
  /**
   Marker files this synthetic child writes under the disposable root.
   */
  const paths = {
    executablePath,
    finishedPath: join(
      root,
      `${fileName}.finished`,
    ),
    pidPath: join(
      root,
      `${fileName}.pid`,
    ),
  };
  /**
   Script that ignores SIGTERM, prints the reply, and ends only after its
   finite lifetime so a leaked process eventually stops on its own.
   */
  const script = [
    '#!/usr/bin/env node',
    'import { writeFileSync } from "node:fs";',
    `const root = ${JSON.stringify(root,)};`,
    `process.on('SIGTERM', () => { writeFileSync(root + '/${fileName}.sigterm', String(Date.now())); });`,
    'process.stdout.on(\'error\', () => {});',
    `writeFileSync(root + '/${fileName}.pid', String(process.pid));`,
    `process.stdout.write(${JSON.stringify(stdoutText,)});`,
    `setTimeout(() => { writeFileSync(root + '/${fileName}.finished', String(Date.now())); process.exitCode = 0; }, ${String(lifetimeMilliseconds,)});`,
    '',
  ]
    .join('\n',);
  await writeFile(
    executablePath,
    script,
    { mode: 0o700, },
  );
  await chmod(
    executablePath,
    0o700,
  );
  return paths;
}

/**
 Tells whether a synthetic child's process record still exists.

 @param pid - process id the child wrote at startup

 @returns `true` while `/proc` still holds the process record
 */
async function processIsAlive(pid: number,): Promise<boolean> {
  try {
    await readFile(
      `/proc/${String(pid,)}/stat`,
      'utf8',
    );
    return true;
  }
  catch (error) {
    if (Error.isError(error,))
      return false;
    throw error;
  }
}

/**
 Tells whether a marker file exists.

 @param path - marker path

 @returns `true` when the file can be read
 */
async function markerExists(path: string,): Promise<boolean> {
  try {
    await readFile(
      path,
      'utf8',
    );
    return true;
  }
  catch (error) {
    if (Error.isError(error,))
      return false;
    throw error;
  }
}

/**
 Reads the process id a synthetic child wrote at startup.

 @param pidPath - pid marker path

 @returns numeric process id
 */
async function childPid(pidPath: string,): Promise<number> {
  return Number(
    await readFile(
      pidPath,
      'utf8',
    ),
  );
}

/**
 Waits, bounded, for a synthetic child to record its process id.

 @param pidPath - pid marker path

 @param timeoutMilliseconds - bound on the wait

 @returns numeric process id

 @throws Error when the marker is still absent at the bound
 */
async function waitForChildPid(
  pidPath: string,
  timeoutMilliseconds: number,
): Promise<number> {
  /**
   Moment the bounded wait started.
   */
  const startedAt = performance.now();
  /* oxlint-disable eslint/no-await-in-loop -- the marker is written by another process, so the test looks again after a pause. */
  while ((performance.now() - startedAt) <= timeoutMilliseconds) {
    try {
      /**
       Process id the child wrote at startup.
       */
      const pid = await childPid(pidPath,);
      if (Number.isSafeInteger(pid,) && (pid > 0))
        return pid;
    }
    catch (error) {
      if (!(Error.isError(error,)))
        throw error;
      if (!('code' in error))
        throw error;
      if (error.code !== 'ENOENT')
        throw error;
    }
    await delay(CHILD_PID_POLL_INTERVAL_MS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  throw new Error(
    `synthetic child did not record its pid at ${pidPath} within ${String(timeoutMilliseconds,)} ms`,
  );
}

/**
 Captures the rejection of a decrypt run.

 @param options - decrypt options for the expected-failure run

 @returns rejection value

 @throws Error when the decrypt unexpectedly resolves

 @example
 ```ts
 const error = await captureDecryptError({ sopsPath, storePath, childEnv });
 ```
 */
async function captureDecryptError(
  options: Readonly<{
    readonly sopsPath: string;
    readonly storePath: string;
    readonly childEnv: Readonly<Record<string, string>>;
    readonly signal?: AbortSignal;
  }>,
): Promise<unknown> {
  try {
    await runSopsDecrypt(options,);
  }
  catch (error) {
    return error;
  }
  throw new Error('expected the sops decrypt to fail',);
}

/**
 Writes the distinct dummy store file a synthetic decrypt run names.

 @param root - disposable directory holding the dummy file

 @returns path of the dummy store file
 */
async function writeDummyStore(root: string,): Promise<string> {
  /**
   Distinct dummy file path, never a real store.
   */
  const storePath = join(
    root,
    'dummy-store.json',
  );
  await writeFile(
    storePath,
    'synthetic dummy file, not a real store\n',
    'utf8',
  );
  return storePath;
}

//endregion Helpers

await describe({
  children: [
    it({
      fn: async () => {
        /**
         Document the synthetic child prints across its completion events.
         */
        const whole = '{"values":{"a":"b"}}';
        /**
         Stream carrying the synthetic child's stdout.
         */
        const stdout = new PassThrough();
        /**
         Synthetic child whose completion events the case dispatches itself.
         */
        const child = new EventTarget();
        /**
         Whether the overflow callback ran; the tiny document must not trip it.
         */
        let overflowed = false;
        const capture = collectChildStdout({
          completionSource: child,
          stdoutSource: { stdout, },
          onOverflow: function recordOverflow() {
            overflowed = true;
          },
          maxBytes: SYNTHETIC_CAPTURE_BOUND,
        },);
        stdout.write(whole.slice(0, 10),);
        child.dispatchEvent(new Event('exit',),);
        /**
         Macrotask boundary: the seam's completion handling runs here, so the
         tail below reaches stdout strictly after it.
         */
        await delay(0,);
        stdout.end(whole.slice(10),);
        await once(
          stdout,
          'end',
        );
        child.dispatchEvent(new Event('close',),);
        const captured = await capture;
        expect(captured.output)
          .toBe(whole,);
        expect(overflowed)
          .toBe(false,);
      },
      name: 'returns the tail that reaches stdout after the exit event once the child closes',
    },),
    it({
      fn: async () => {
        await using temp = await createTempRoot({ prefix: 'env-local-json-sops-', },);
        /**
         Document the fake prints and the seam must return whole.
         */
        const payload = JSON.stringify(
          'x'
            .repeat(PAYLOAD_TEXT_BYTES,),
        );
        const sopsPath = await writeFakeSops({
          root: temp.root,
          payload,
          exitCode: 0,
        },);
        const decrypted = await runSopsDecrypt({
          sopsPath,
          storePath: join(
            temp.root,
            'unused-store.json',
          ),
          childEnv: readerEnvironment({ home: temp.root, }),
        },);
        expect(decrypted)
          .toBe(payload,);
      },
      name: 'returns the child\'s whole stdout when the child writes two large chunks and ends immediately',
    },),
    it({
      fn: async () => {
        await using temp = await createTempRoot({ prefix: 'env-local-json-sops-', },);
        /**
         Document every concurrent fake prints.
         */
        const payload = JSON.stringify(
          'x'
            .repeat(CONCURRENT_PAYLOAD_TEXT_BYTES,),
        );
        const sopsPath = await writeFakeSops({
          root: temp.root,
          payload,
          exitCode: 0,
        },);
        /**
         Every decrypt result of the concurrent burst.
         */
        const results = await Promise.all(
          Array.from(
            {
              length: CONCURRENT_DECRYPTS,
            },
            function oneDecrypt() {
              return runSopsDecrypt({
                sopsPath,
                storePath: join(
                  temp.root,
                  'unused-store.json',
                ),
                childEnv: readerEnvironment({ home: temp.root, }),
              },);
            },
          ),
        );
        for (const decrypted of results) {
          expect(decrypted)
            .toBe(payload,);
        }
      },
      name: 'returns every whole document while concurrent decrypts jostle for the parent event loop',
    },),
    it({
      fn: async () => {
        await using temp = await createTempRoot({ prefix: 'env-local-json-sops-', },);
        /**
         Document the fake prints before reporting failure.
         */
        const payload = JSON.stringify(
          'x'
            .repeat(PAYLOAD_TEXT_BYTES,),
        );
        const sopsPath = await writeFakeSops({
          root: temp.root,
          payload,
          exitCode: 3,
        },);
        const error = await captureDecryptError({
          sopsPath,
          storePath: join(
            temp.root,
            'unused-store.json',
          ),
          childEnv: readerEnvironment({ home: temp.root, }),
        },);
        expect(error instanceof EnvLocalJsonDecryptError,)
          .toBe(true,);
        if (!(error instanceof EnvLocalJsonDecryptError))
          return;
        expect(error.kind)
          .toBe('exit',);
        expect(error.exitCode)
          .toBe(3,);
      },
      name: 'classifies a non-zero child end as a decrypt failure carrying its exit code',
    },),
    it({
      fn: async () => {
        await using temp = await createTempRoot({ prefix: 'env-local-json-sops-', },);
        /**
         Distinct dummy file named by the synthetic run.
         */
        const storePath = await writeDummyStore(temp.root,);
        /**
         Reply the synthetic child prints before its finite end.
         */
        const payload = `{"dummy":"${SYNTHETIC_REPLY_MARKER}-ordinary"}`;
        const fake = await writeSyntheticSops({
          root: temp.root,
          fileName: 'ordinary-child',
          stdoutText: payload,
          lifetimeMilliseconds: 0,
        },);
        const decrypted = await runSopsDecrypt({
          sopsPath: fake.executablePath,
          storePath,
          childEnv: readerEnvironment({ home: temp.root, }),
        },);
        expect(decrypted,)
          .toBe(payload,);
        /**
         Process id the child left behind.
         */
        const pid = await childPid(fake.pidPath,);
        expect(await processIsAlive(pid,),)
          .toBe(false,);
        expect(await markerExists(fake.finishedPath,),)
          .toBe(true,);
      },
      name: 'returns an ordinary reply whole and leaves no child process behind',
    },),
    it({
      fn: async () => {
        await using temp = await createTempRoot({ prefix: 'env-local-json-sops-', },);
        /**
         Distinct dummy file named by the synthetic run.
         */
        const storePath = await writeDummyStore(temp.root,);
        const fake = await writeSyntheticSops({
          root: temp.root,
          fileName: 'pre-aborted-child',
          stdoutText: `{"dummy":"${SYNTHETIC_REPLY_MARKER}-pre-aborted"}`,
          lifetimeMilliseconds: 0,
        },);
        const controller = new AbortController();
        controller.abort(new Error('synthetic pre-start abort'),);
        const error = await captureDecryptError({
          sopsPath: fake.executablePath,
          storePath,
          childEnv: readerEnvironment({ home: temp.root, }),
          signal: controller.signal,
        },);
        expect(error instanceof EnvLocalJsonDecryptError,)
          .toBe(true,);
        if (!(error instanceof EnvLocalJsonDecryptError))
          throw new Error('expected aborted decrypt error',);
        expect(error.kind,)
          .toBe('aborted',);
        expect(await markerExists(fake.pidPath,),)
          .toBe(false,);
      },
      name: 'rejects an already aborted caller signal without starting the child',
    },),
    it({
      fn: async () => {
        await using temp = await createTempRoot({ prefix: 'env-local-json-sops-', },);
        /**
         Distinct dummy file named by the synthetic run.
         */
        const storePath = await writeDummyStore(temp.root,);
        const fake = await writeSyntheticSops({
          root: temp.root,
          fileName: 'caller-abort-child',
          stdoutText: `{"dummy":"${SYNTHETIC_REPLY_MARKER}-late-after-abort"}`,
          lifetimeMilliseconds: CALLER_ABORT_CHILD_LIFETIME_MS,
        },);
        const controller = new AbortController();
        /**
         Rejection of the decrypt run started before the caller abort.
         */
        const decrypt = captureDecryptError({
          sopsPath: fake.executablePath,
          storePath,
          childEnv: readerEnvironment({ home: temp.root, }),
          signal: controller.signal,
        },);
        /**
         Process id the child leaves behind, taken only once it has recorded it.
         */
        let pid: number;
        try {
          pid = await waitForChildPid(fake.pidPath, CHILD_PID_WAIT_TIMEOUT_MS,);
        }
        catch (error) {
          controller.abort(new Error('synthetic caller abort',),);
          await Promise.allSettled([decrypt,],);
          throw error;
        }
        controller.abort(new Error('synthetic caller abort',),);
        const error = await decrypt;
        expect(error instanceof EnvLocalJsonDecryptError,)
          .toBe(true,);
        if (!(error instanceof EnvLocalJsonDecryptError))
          throw new Error('expected aborted decrypt error',);
        expect(error.kind,)
          .toBe('aborted',);
        expect(error.message,)
          .not.toContain(SYNTHETIC_REPLY_MARKER,);
        /**
         Whether the child still exists after the aborted read settled.
         */
        const alive = await processIsAlive(pid,);
        if (alive) {
          // Let the finite child end naturally so a red run leaks no process.
          await delay(CALLER_ABORT_CHILD_LIFETIME_MS,);
        }
        expect(alive,)
          .toBe(false,);
        expect(await markerExists(fake.finishedPath,),)
          .toBe(false,);
      },
      name: 'rejects a caller abort and kills a child that ignores SIGTERM',
    },),
    it({
      fn: async () => {
        await using temp = await createTempRoot({ prefix: 'env-local-json-sops-', },);
        /**
         Distinct dummy file named by the synthetic run.
         */
        const storePath = await writeDummyStore(temp.root,);
        const fake = await writeSyntheticSops({
          root: temp.root,
          fileName: 'late-timeout-child',
          stdoutText: `{"dummy":"${SYNTHETIC_REPLY_MARKER}-late-after-timeout"}`,
          lifetimeMilliseconds: SOPS_TIMEOUT_MS + LATE_REPLY_EXTRA_MS,
        },);
        const started = performance.now();
        const error = await captureDecryptError({
          sopsPath: fake.executablePath,
          storePath,
          childEnv: readerEnvironment({ home: temp.root, }),
        },);
        /**
         Milliseconds the timed read took to settle.
         */
        const elapsed = performance.now() - started;
        expect(error instanceof EnvLocalJsonDecryptError,)
          .toBe(true,);
        if (!(error instanceof EnvLocalJsonDecryptError))
          throw new Error('expected timeout decrypt error',);
        expect(error.kind,)
          .toBe('timeout',);
        expect(error.message,)
          .not.toContain(SYNTHETIC_REPLY_MARKER,);
        expect(elapsed,)
          .toBeLessThan(SOPS_TIMEOUT_MS + TIMEOUT_SETTLE_GRACE_MS,);
        /**
         Process id the child left behind.
         */
        const pid = await childPid(fake.pidPath,);
        expect(await processIsAlive(pid,),)
          .toBe(false,);
        expect(await markerExists(fake.finishedPath,),)
          .toBe(false,);
      },
      name: 'stops a child that ignores SIGTERM at the real sops timeout instead of accepting its late reply',
    },),
    it({
      fn: async () => {
        await using temp = await createTempRoot({ prefix: 'env-local-json-sops-', },);
        /**
         Distinct dummy file named by the synthetic run.
         */
        const storePath = await writeDummyStore(temp.root,);
        const fake = await writeSyntheticSops({
          root: temp.root,
          fileName: 'overflow-child',
          stdoutText: 'x'.repeat(MAX_SOPS_OUTPUT_BYTES + 1,),
          lifetimeMilliseconds: OVERFLOW_CHILD_LIFETIME_MS,
        },);
        const started = performance.now();
        const error = await captureDecryptError({
          sopsPath: fake.executablePath,
          storePath,
          childEnv: readerEnvironment({ home: temp.root, }),
        },);
        /**
         Milliseconds the oversized read took to settle.
         */
        const elapsed = performance.now() - started;
        expect(error instanceof EnvLocalJsonDecryptError,)
          .toBe(true,);
        if (!(error instanceof EnvLocalJsonDecryptError))
          throw new Error('expected output-limit decrypt error',);
        expect(error.kind,)
          .toBe('output-limit',);
        expect(elapsed,)
          .toBeLessThan(OVERFLOW_SETTLE_GRACE_MS,);
        /**
         Process id the child left behind.
         */
        const pid = await childPid(fake.pidPath,);
        expect(await processIsAlive(pid,),)
          .toBe(false,);
        expect(await markerExists(fake.finishedPath,),)
          .toBe(false,);
      },
      name: 'stops an oversized reply from a child that ignores SIGTERM with the output limit',
    },),
  ],
  name: 'sops decrypt stdout capture',
},);
