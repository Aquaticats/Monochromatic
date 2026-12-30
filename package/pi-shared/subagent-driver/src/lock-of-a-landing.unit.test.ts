/**
 The landing lock's arrival order: a later waiter cannot take the lock ahead of an earlier one, and a waiter that dies before
 its turn does not hold the line.

 Each test runs its waiters as Node processes of its own against a throwaway lock folder under the test scratch root, and the
 lock module is imported from the built package.
 */

import {
  spawn,
  type ChildProcessWithoutNullStreams,
} from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  acquireLandingLock,
  landingLockTicketsFolderOf,
} from '../dist/final/node/index.mjs';
import {
  killProcessGroup,
  waitForProcessGroupGone,
} from './a-process-group-of-a-stopped-program-fixture.ts';

/**
 The built package entry the waiter processes import.
 */
const BUILT_INDEX = new URL('../dist/final/node/index.mjs', import.meta.url,).href;

/**
 How long a waiter process may take before the test ends it.
 */
const COMMAND_MILLISECONDS = 120_000;

/**
 How long a waiter waits for the lock before giving up.
 */
const WAITER_WAIT_SECONDS = 30;

/**
 How long a waiter holds the lock once it takes it, so the order of acquisitions is seen apart.
 */
const LOCK_HOLD_MILLISECONDS = 150;

/**
 How long the test waits between two looks at a file or a ticket folder.
 */
const LOOK_MILLISECONDS = 10;

/**
 How long the test waits for a waiter's ready file or ticket to appear.
 */
const WAIT_MILLISECONDS = 60_000;

/**
 What a waiter process printed and how it ended.
 */
type WaiterResult = {
  readonly status: number;
  readonly signal: string;
  readonly stdout: string;
  readonly stderr: string;
};

/**
 One waiter process the test started.
 */
type Waiter = {
  readonly child: ChildProcessWithoutNullStreams;
  readonly finished: Promise<WaiterResult>;
};

/**
 The throwaway folder and processes one test uses.
 */
type Sandbox = {
  readonly path: string;
  readonly lockFolder: string;
  readonly ticketsFolder: string;
  readonly script: string;
  readonly events: string[];
  readonly waiters: Set<Waiter>;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 The waiter program the test writes into its sandbox: it waits on its gate when given one, takes the lock, prints `acquired`,
 holds it for its given time, releases it, and prints `released`.

 The script is a fixture rather than package source, so it is written as plain TypeScript with no type annotations.
 */
const WAITER_SCRIPT = `
import { readFile, writeFile } from 'node:fs/promises';
import { setTimeout as wait } from 'node:timers/promises';
import { acquireLandingLock } from ${JSON.stringify(BUILT_INDEX,)};
const [lockFolder, gateFile, readyFile, holdMilliseconds] = process.argv.slice(2,);
if (gateFile !== '-') {
  await writeFile(readyFile, 'ready\\n',);
  for (;;) {
    try {
      await readFile(gateFile,);
      break;
    }
    catch (_error) {
      await wait(${String(LOOK_MILLISECONDS,)});
    }
  }
}
const held = await acquireLandingLock({
  lockFolder,
  waitSeconds: ${String(WAITER_WAIT_SECONDS,)},
},);
process.stdout.write('acquired\\n',);
await wait(Number(holdMilliseconds,),);
await held[Symbol.asyncDispose]();
process.stdout.write('released\\n',);
`;

/**
 Says whether a path is there.

 @param path - the path to look for

 @returns whether the path exists

 @example
 ```ts
 const there = await pathExists('/repo/a-file.txt',);
 ```
 */
async function pathExists(path: string,): Promise<boolean> {
  try {
    await stat(path,);
    return true;
  }
  catch (_error: unknown) {
    return false;
  }
}

/**
 Waits, bounded, until a path is there.

 @param request - the path and how long to wait

 @example
 ```ts
 await waitForPath({ path: '/t/ready', milliseconds: 1000, });
 ```
 */
async function waitForPath({
  path,
  milliseconds,
}: {
  readonly path: string;
  readonly milliseconds: number;
},): Promise<void> {
  /**
   When this wait's bound runs out.
   */
  const deadline = Date.now() + milliseconds;
  /* oxlint-disable eslint/no-await-in-loop -- the file is written by another process, so the test looks again after a pause. */
  while (!await pathExists(path,)) {
    if (Date.now() >= deadline) {
      throw new Error(`the test waited ${String(milliseconds,)} ms for ${path} and it never appeared`,);
    }
    await wait(LOOK_MILLISECONDS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

/**
 Lists the ticket directories under a tickets folder, answering no entries when the folder is not there.

 @param ticketsFolder - the folder of waiter tickets

 @returns the ticket names

 @example
 ```ts
 const names = await ticketNamesIn('/repo/.git/land.lock.tickets',);
 ```
 */
async function ticketNamesIn(ticketsFolder: string,): Promise<string[]> {
  try {
    return await readdir(ticketsFolder,);
  }
  catch (_error: unknown) {
    return [];
  }
}

/**
 Finds the ticket a process owns by reading each ticket's owner file.

 @param request - the tickets folder and the process number

 @returns an object holding the ticket path when one names that process

 @example
 ```ts
 const ticket = await ticketOfProcess({ ticketsFolder: '/repo/.git/land.lock.tickets', pid: 1234, });
 ```
 */
async function ticketOfProcess({
  ticketsFolder,
  pid,
}: {
  readonly ticketsFolder: string;
  readonly pid: number;
},): Promise<{ readonly path?: string }> {
  /**
   Each ticket's path when its owner file names the process.
   */
  const owners = await Promise.all((await ticketNamesIn(ticketsFolder,)).map(async function ownedBy(name,) {
    /**
     The ticket directory's path.
     */
    const ticketPath = join(
      ticketsFolder,
      name,
    );
    try {
      /**
       What the ticket's owner file holds.
       */
      const owner: unknown = JSON.parse(
        await readFile(
          join(
            ticketPath,
            'owner.json',
          ),
          { encoding: 'utf8', },
        ),
      );
      if (((typeof owner) === 'object') && (owner !== null)
        && ('pid' in owner) && (Reflect.get(
          owner,
          'pid',
        ) === pid)) {
        return { path: ticketPath, };
      }
    }
    catch (_error: unknown) {
      // A ticket removed or not yet written is not this process's ticket at this look.
    }
    return {};
  },),);
  /**
   The entry whose owner file named the process.
   */
  const match = owners.find(function hasPath(entry,) {
    return entry.path !== undefined;
  },);
  return match ?? {};
}

/**
 Waits, bounded, until a ticket names the given process.

 @param request - the tickets folder, the process number and how long to wait

 @returns the ticket folder that names the process

 @example
 ```ts
 const ticket = await waitForTicketOfProcess({ ticketsFolder: '/repo/.git/land.lock.tickets', pid: 1234, milliseconds: 1000, });
 ```
 */
async function waitForTicketOfProcess({
  ticketsFolder,
  pid,
  milliseconds,
}: {
  readonly ticketsFolder: string;
  readonly pid: number;
  readonly milliseconds: number;
},): Promise<string> {
  /**
   When this wait's bound runs out.
   */
  const deadline = Date.now() + milliseconds;
  /* oxlint-disable eslint/no-await-in-loop -- tickets are written by other processes, so the test looks again after a pause. */
  for (;;) {
    /**
     The ticket folder whose owner file named the process at this look.
     */
    const { path, } = await ticketOfProcess({
      ticketsFolder,
      pid,
    },);
    if (path !== undefined) {
      return path;
    }
    if (Date.now() >= deadline) {
      throw new Error(`the test waited ${String(milliseconds,)} ms for a ticket naming process ${String(pid,)} in ${ticketsFolder} and found none`,);
    }
    await wait(LOOK_MILLISECONDS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

/**
 Makes one sandbox folder with its waiter script and an empty lock path.

 @returns the sandbox and its disposer

 @example
 ```ts
 await using sandbox = await makeSandbox();
 ```
 */
async function makeSandbox(): Promise<Sandbox> {
  /**
   The folder every other path of the test lies under.
   */
  const path = await mkdtemp(join(
    scratchRoot(),
    'pi-landing-lock-order-',
  ),);
  /**
   The lock directory the waiters share.
   */
  const lockFolder = join(
    path,
    '.git',
    'land-a-finished-branch-onto-main-one-at-a-time.lock',
  );
  await mkdir(
    join(
      path,
      '.git',
    ),
    { recursive: true, },
  );
  /**
   The folder of waiter tickets beside the lock.
   */
  const ticketsFolder = landingLockTicketsFolderOf({ lockFolder, },);
  /**
   The waiter program this sandbox's processes run.
   */
  const script = join(
    path,
    'waiter.ts',
  );
  await writeFile(
    script,
    WAITER_SCRIPT,
    { encoding: 'utf8', },
  );
  /**
   The labels of waiters whose `acquired` line the test has seen, in order.
   */
  const events: string[] = [];
  /**
   Every waiter process this sandbox started.
   */
  const waiters = new Set<Waiter>();
  return {
    path,
    lockFolder,
    ticketsFolder,
    script,
    events,
    waiters,
    async [Symbol.asyncDispose](): Promise<void> {
      await Promise.allSettled([...waiters,].map(async function stop(waiter,) {
        const waiterPid = waiter.child.pid;
        if ((waiter.child.exitCode === null) && (waiter.child.signalCode === null) && (waiterPid !== undefined)) {
          killProcessGroup({ pid: waiterPid, },);
        }
        try {
          await waiter.finished;
        }
        catch (_error: unknown) {
          // A waiter a failed case ended by its bound reports its own error, which the cleanup of that failed case need not repeat.
        }
        if (waiterPid !== undefined) {
          await waitForProcessGroupGone({ pid: waiterPid, },);
        }
      },),);
      await rm(
        path,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 Starts one waiter process in a sandbox and records when its `acquired` line is seen.

 @param request - the sandbox, its label, gate and ready files, and how long it holds the lock

 @returns the waiter process

 @example
 ```ts
 const waiter = startWaiter({ sandbox, label: 'first', gateFile: '-', readyFile: '-', holdMilliseconds: 150, });
 ```
 */
function startWaiter({
  sandbox,
  label,
  gateFile,
  readyFile,
  holdMilliseconds,
}: {
  readonly sandbox: Sandbox;
  readonly label: string;
  readonly gateFile: string;
  readonly readyFile: string;
  readonly holdMilliseconds: number;
},): Waiter {
  /**
   The child process.
   */
  const child = spawn(
    process.execPath,
    [
      sandbox.script,
      sandbox.lockFolder,
      gateFile,
      readyFile,
      String(holdMilliseconds,),
    ],
    {
      cwd: sandbox.path,
      stdio: [
        'pipe',
        'pipe',
        'pipe',
      ],
      detached: true,
    },
  );
  child.stdin.end();
  /**
   What standard output has printed so far.
   */
  let stdout = '';
  /**
   What standard error has printed so far.
   */
  let stderr = '';
  /**
   Whether this waiter's acquisition was already recorded.
   */
  let recorded = false;
  child.stdout.on('data', function take(chunk: Buffer,) {
    stdout += String(chunk,);
    if ((!recorded) && stdout.includes('acquired\n',)) {
      recorded = true;
      sandbox.events.push(label,);
    }
  },);
  child.stderr.on('data', function take(chunk: Buffer,) {
    stderr += String(chunk,);
  },);
  /**
   The waiter's ending, plus the bound that ends a waiter that never answers.
   */
  const finished = new Promise<WaiterResult>(function run(resolve, reject,) {
    /**
     The bound that ends a waiter that never answers.
     */
    const timer = setTimeout(function stop() {
      if ((child.exitCode === null) && (child.signalCode === null) && (child.pid !== undefined)) {
        killProcessGroup({ pid: child.pid, },);
      }
      reject(new Error(`waiter ${label} did not end within ${String(COMMAND_MILLISECONDS,)} ms`,),);
    }, COMMAND_MILLISECONDS,);
    child.on('error', function failed(error: Error) {
      clearTimeout(timer,);
      reject(error,);
    },);
    child.on('close', function ended(code, signal,) {
      clearTimeout(timer,);
      resolve({
        status: code ?? 1,
        signal: signal ?? '',
        stdout,
        stderr,
      },);
    },);
  },);
  /**
   The started waiter.
   */
  const waiter: Waiter = { child, finished, };
  sandbox.waiters.add(waiter,);
  return waiter;
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: 'landing lock arrival order',
      children: [
        it({
          name: 'does not let a later waiter take the lock ahead of an earlier waiter that was already waiting',
          fn: async () => {
            await using sandbox = await makeSandbox();
            /**
             The lock this test holds while the earlier waiter arrives and waits.
             */
            const held = await acquireLandingLock({
              lockFolder: sandbox.lockFolder,
              waitSeconds: WAITER_WAIT_SECONDS,
            },);
            /**
             The earlier waiter, which starts polling at once.
             */
            const first = startWaiter({
              sandbox,
              label: 'first',
              gateFile: '-',
              readyFile: '-',
              holdMilliseconds: LOCK_HOLD_MILLISECONDS,
            },);
            /**
             The process number of the earlier waiter.
             */
            const firstPid = first.child.pid;
            if (firstPid === undefined) {
              throw new Error('the earlier waiter process has no process number',);
            }
            await waitForTicketOfProcess({
              ticketsFolder: sandbox.ticketsFolder,
              pid: firstPid,
              milliseconds: WAIT_MILLISECONDS,
            },);
            /**
             The file the later waiter writes once its module is loaded and it waits on its gate.
             */
            const secondReady = join(
              sandbox.path,
              'second-ready',
            );
            /**
             The file that lets the later waiter call for the lock.
             */
            const secondGate = join(
              sandbox.path,
              'second-gate',
            );
            /**
             The later waiter, ready to ask for the lock the moment the test releases it.
             */
            const second = startWaiter({
              sandbox,
              label: 'second',
              gateFile: secondGate,
              readyFile: secondReady,
              holdMilliseconds: LOCK_HOLD_MILLISECONDS,
            },);
            await waitForPath({
              path: secondReady,
              milliseconds: WAIT_MILLISECONDS,
            },);
            await held[Symbol.asyncDispose]();
            await writeFile(
              secondGate,
              'go\n',
              { encoding: 'utf8', },
            );
            const [firstResult, secondResult,] = await Promise.all([
              first.finished,
              second.finished,
            ],);
            expect(firstResult.status,).toBe(0,);
            expect(secondResult.status,).toBe(0,);
            expect(firstResult.stderr,).toBe('',);
            expect(secondResult.stderr,).toBe('',);
            expect(sandbox.events,).toEqual([
              'first',
              'second',
            ],);
            expect(await pathExists(sandbox.lockFolder,),).toBe(false,);
          },
        },),
        it({
          name: 'lets a later waiter take the lock when the earlier waiter died and left its ticket behind',
          fn: async () => {
            await using sandbox = await makeSandbox();
            /**
             The lock this test holds while both waiters arrive.
             */
            const held = await acquireLandingLock({
              lockFolder: sandbox.lockFolder,
              waitSeconds: WAITER_WAIT_SECONDS,
            },);
            /**
             The waiter that dies while it waits.
             */
            const doomed = startWaiter({
              sandbox,
              label: 'doomed',
              gateFile: '-',
              readyFile: '-',
              holdMilliseconds: 0,
            },);
            /**
             The process number of the waiter that dies while it waits.
             */
            const doomedPid = doomed.child.pid;
            if (doomedPid === undefined) {
              throw new Error('the doomed waiter process has no process number',);
            }
            /**
             The ticket the doomed waiter left when it was killed.
             */
            const doomedTicket = await waitForTicketOfProcess({
              ticketsFolder: sandbox.ticketsFolder,
              pid: doomedPid,
              milliseconds: WAIT_MILLISECONDS,
            },);
            /**
             The waiter that should take the lock once the earlier waiter's ticket is cleared.
             */
            const later = startWaiter({
              sandbox,
              label: 'later',
              gateFile: '-',
              readyFile: '-',
              holdMilliseconds: LOCK_HOLD_MILLISECONDS,
            },);
            /**
             The process number of the waiter that takes the lock after the doomed one.
             */
            const laterPid = later.child.pid;
            if (laterPid === undefined) {
              throw new Error('the later waiter process has no process number',);
            }
            await waitForTicketOfProcess({
              ticketsFolder: sandbox.ticketsFolder,
              pid: laterPid,
              milliseconds: WAIT_MILLISECONDS,
            },);
            killProcessGroup({ pid: doomedPid, },);
            const doomedResult = await doomed.finished;
            expect(doomedResult.signal,).toBe('SIGKILL',);
            await waitForProcessGroupGone({ pid: doomedPid, },);
            await held[Symbol.asyncDispose]();
            const laterResult = await later.finished;
            expect(laterResult.status,).toBe(0,);
            expect(laterResult.stdout,).toContain('acquired',);
            expect(laterResult.stderr,).toBe('',);
            expect(await pathExists(doomedTicket,),).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
