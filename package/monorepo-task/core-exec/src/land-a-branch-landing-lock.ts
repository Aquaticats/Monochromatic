/**
 The repository landing lock: a kernel flock held by a child that ends with the landing process, also when it is killed.

 @module
 */

import {
  spawn,
  type ChildProcess,
} from "node:child_process";
import { once, } from "node:events";

/**
 How long one landing waits for another landing's lock, as the landing script did.
 */
const LOCK_TIMEOUT_SECONDS = 3_600;

/**
 Source of the child that holds the landing lock: it prints one line once the lock is held and exits when its standard
 input closes, which the kernel does when the landing process ends or is killed.
 */
const LOCK_HOLDER_SOURCE = String.raw`process.stdin.resume(); process.stdin.on('end', function finish() { process.exit(0); }); process.stdout.write('locked\n');`;

/**
 Takes the repository's landing lock, waiting until another landing releases it.

 `flock` waits in its own process, and the kernel grants a contended `flock` to the waiter that asked first, so an
 earlier landing goes before a younger one. The lock covers only the fetch and merge into `main` because two landings
 merging at the same moment would race on the main checkout's index; the kernel releases it with the child when this
 process ends or is killed.

 @param lockPath - the lock file's path

 @param environment - the environment the holder gets

 @param timeoutSeconds - how long to wait for another landing's lock, when a test sets one

 @returns the held lock, released by disposal

 @throws Error when another landing holds the lock for the whole timeout

 @example
 ```ts
 await using lock = await takeLandingLock({ lockPath: '/r/.git/land.lock', environment: process.env });
 ```
 */
export async function takeLandingLock({
  lockPath,
  environment,
  timeoutSeconds = LOCK_TIMEOUT_SECONDS,
}: {
  readonly lockPath: string;
  readonly environment: NodeJS.ProcessEnv;
  readonly timeoutSeconds?: number
},): Promise<AsyncDisposable> {
  /**
   The answer of the one wait for the lock.
   */
  const answer = Promise.withResolvers<ChildProcess>();
  /**
   The lock holder child, waiting in `flock` until the kernel grants it the lock.
   */
  const holder = spawn(
    'flock',
    [
      '--exclusive',
      '--wait',
      String(timeoutSeconds,),
      lockPath,
      process.execPath,
      '-e',
      LOCK_HOLDER_SOURCE,
    ],
    {
      env: environment,
      stdio: [
        'pipe',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   What the holder wrote on standard error.
   */
  const stderr: string[] = [];
  holder.stdout
    ?.setEncoding('utf8',)
    .on(
    'data',
    function gotLocked() { answer.resolve(holder,); },
    );
  holder.stderr
    ?.setEncoding('utf8',)
    .on(
    'data',
    function collectError(chunk: string,): void { stderr.push(chunk,); },
    );
  holder.once(
    'error',
    function failedToStart(error: Error,) { answer.reject(new Error(`flock could not start: ${String(error,)}`,),); },
  );
  holder.once(
    'close',
    function ended(status: number,) {
      answer.reject(new Error(`another landing held the lock for ${String(timeoutSeconds,)} seconds (flock status ${String(status,)}): ${stderr.join('',)}`,),);
    },
  );
  await answer.promise;
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      if (holder.exitCode !== null) return;
      holder.stdin
        ?.end();
      await once(
        holder,
        'close',
      );
    },
  };
}
