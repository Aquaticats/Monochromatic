/**
 The repository landing lock: a kernel flock held by a child that ends with the landing process, also when it is killed.

 @module
 */

import {
  spawn,
  type ChildProcess,
} from "node:child_process";
import { once, } from "node:events";
import { setTimeout as wait, } from "node:timers/promises";

/**
 How long one landing waits for another landing's lock, as the landing script did.
 */
const LOCK_TIMEOUT_SECONDS = 3_600;

/**
 How long one attempt waits between looking for the landing lock.
 */
const LOCK_POLL_MILLISECONDS = 100;

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Exit status of `flock --nonblocking` when another process holds the lock.
 */
const LOCK_BUSY_STATUS = 1;

/**
 Source of the child that holds the landing lock: it prints one line once the lock is held and exits when its standard
 input closes, which the kernel does when the landing process ends or is killed.
 */
const LOCK_HOLDER_SOURCE = String.raw`process.stdin.resume(); process.stdin.on('end', function finish() { process.exit(0); }); process.stdout.write('locked\n');`;

/**
 What one attempt at the landing lock found.
 */
type LockAttempt = { readonly holder: ChildProcess; } | { readonly busy: true; };

/**
 Tries to take the landing lock once without waiting.

 @param lockPath - the lock file's path

 @param environment - the environment the holder gets

 @returns the holding child, or the busy sign when another process holds the lock

 @throws Error when `flock` could not run

 @example
 ```ts
 await tryTakeLandingLock({ lockPath: '/r/.git/land.lock', environment: process.env });
 ```
 */
async function tryTakeLandingLock({
  lockPath,
  environment,
}: {
  readonly lockPath: string;
  readonly environment: NodeJS.ProcessEnv
},): Promise<LockAttempt> {
  /**
   The answer of this one attempt.
   */
  const answer = Promise.withResolvers<LockAttempt>();
  /**
   The lock holder child.
   */
  const holder = spawn(
    'flock',
    [
      '--exclusive',
      '--nonblocking',
      '--conflict-exit-code',
      String(LOCK_BUSY_STATUS,),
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
    function gotLocked() { answer.resolve({ holder, },); },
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
      if (status === LOCK_BUSY_STATUS) answer.resolve({ busy: true, },);
      else answer.reject(new Error(`flock ended with status ${String(status,)}: ${stderr.join('',)}`,),);
    },
  );
  return await answer.promise;
}

/**
 Takes the repository's landing lock, waiting until another landing releases it.

 The lock covers only the fetch and merge into `main` because two landings merging at the same moment would race on the
 main checkout's index; the kernel releases it with the child when this process ends or is killed.

 @param lockPath - the lock file's path

 @param environment - the environment the lock holder gets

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
}: {
  readonly lockPath: string;
  readonly environment: NodeJS.ProcessEnv
},): Promise<AsyncDisposable> {
  /**
   The instant after which the wait for another landing ends.
   */
  const deadline = Date.now() + (LOCK_TIMEOUT_SECONDS * MILLISECONDS_PER_SECOND);
  while (Date.now() < deadline) {
    /**
     What this attempt found.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- each look follows the wait between two attempts.
    const attempt = await tryTakeLandingLock({
      lockPath,
      environment,
    },);
    if ('holder' in attempt) {
      /**
       The child that holds the kernel lock.
       */
      const { holder, } = attempt;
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
    // oxlint-disable-next-line eslint/no-await-in-loop -- the wait between two lock attempts is what lets the other landing end.
    await wait(LOCK_POLL_MILLISECONDS,);
  }
  throw new Error(`another landing held the lock for ${String(LOCK_TIMEOUT_SECONDS,)} seconds`,);
}
