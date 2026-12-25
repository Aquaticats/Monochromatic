/**
 Runs one test file of the unit test runner so that it cannot hold the run: a file that passes its limit is ended with
 everything it started, what a file that ended by itself left running is ended, and no process a file started holds the
 runner's own standard output.

 A file with a limit runs in a process group of its own and writes into pipes the runner reads. Its output is passed on
 as it arrives, a whole line at a time, so files running together do not cut into each other's lines, and it is kept so
 that a file ended at its limit is printed once more by itself. A file without a limit runs in the runner's own group
 and writes to the runner's own output.

 Two cases escape. A process that left the file's group and whose parent has ended is no longer known as the file's: it
 is left running, and the line that says the file's output is still held names that. A runner that is itself killed
 without a chance to answer (`SIGKILL`) leaves the files of other groups running.

 Imports only `node:` modules and sibling files that do, because the runner starts from its source where nothing is
 installed.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';

<<<<<<< HEAD
import { wholeLines, } from './run-one-test-file-output-lines.ts';
=======
import {
  endEverythingOf,
  HAS_GROUPS,
  signalIfThere,
} from './end-a-process-and-everything-below-it.ts';
import { passAStreamOnInWholeLines, } from './pass-a-stream-on-in-whole-lines.ts';
>>>>>>> main

/**
 How long one test file may run before it is ended.

 Measured with 4 files running at a time on 2026-12-25. The slowest files of all the runner starts are those of
 `package/mvm/cli`: 324 s (`an-update-renews-the-cachyos-images`) and 320 s (`run-commit`) on GitHub's 4 processor
 runners (job 160061127082), and 376 s (`run-commit`, and `an-update-renews-the-cachyos-images` in a run of the whole
 package) on a rented 4 processor Google Cloud machine. No timing was taken on the development workstation. Of the
 other packages read that day, the slowest file of `monorepo-task/core-exec` took 184 s on GitHub, and no other
 package's whole test task but that one's took longer than 231 s.

 So the limit is less than half as much again as the slowest file took on the slower machine. The package tests check
 stops a whole task at 1200 s and then prints nothing of it, so a hung file has to be ended well before that: one that
 starts later than 750 s into the task is still stopped with the task.
 */
export const TEST_FILE_LIMIT_MILLISECONDS = 450_000;

/**
 How long a file's output may stay open after the file and its group are gone. Nothing is left to write then, so it ends
 at once unless a process outside the group holds it, and this wait is what keeps that process from holding the run.
 */
const HELD_OUTPUT_MILLISECONDS = 10_000;

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
<<<<<<< HEAD
 Whether processes are grouped here, which Windows does not do.
 */
const HAS_GROUPS = process.platform !== 'win32';

/**
 Sends a signal to one process, or to a whole group when the number is negative.

 A refusal is told and passed over, never thrown: a group whose processes have all ended can still be answered with one
 (macOS answers `EPERM`), and ending a test file must not end the run.

 @param target - process number, or the negated number of a group

 @param signal - what is sent

 @returns false when nothing took the signal

 @example
 ```ts
 signalIfThere({ target: -child.pid, signal: 'SIGKILL', });
 ```
 */
function signalIfThere({
  target,
  signal,
}: {
  readonly target: number;
  readonly signal: NodeJS.Signals;
},): boolean {
  try {
    process.kill(
      target,
      signal,
    );
    return true;
  }
  catch (error) {
    // Already gone is the ordinary answer, so it says nothing.
    if ((error as NodeJS.ErrnoException).code !== 'ESRCH') {
      console.error(`cannot send ${signal} to process ${String(target,)}: ${String(error,)}`,);
    }
    return false;
  }
}

/**
 Numbers of every process below one, whatever group it moved to, while its parents live.

 @param root - process number the descent starts at

 @returns the numbers, none when `ps` cannot be asked, which the caller's group kill still covers

 @example
 ```ts
 const below = descendantsOf(child.pid);
 ```
 */
function descendantsOf(root: number,): readonly number[] {
  /**
   Every process and its parent. These two columns print no arguments and no environment.
   */
  /* oxlint-disable-next-line no-restricted-syntax/no-sync -- Structurally synchronous process-exit cleanup: the group is stopped, listed and killed before the runner's signal handler exits; see package/oxlint-plugin/no-restricted-syntax/doc/lint-suppression-boundaries.md. */
  const listing = spawnSync(
    'ps',
    [
      '-A',
      '-o',
      'pid=,ppid=',
    ],
    { encoding: 'utf8', },
  );
  if (listing.status !== 0) {
    console.error(`cannot list processes, so only the group of ${String(root,)} is ended: ${String(listing.error ?? listing.stderr,)}`,);
    return [];
  }
  /**
   Children by parent.
   */
  const children = new Map<number, number[]>();
  for (const line of listing.stdout
    .split('\n',)) {
    /**
     The process and its parent on this line, whose columns are padded with spaces.
     */
    const [pid, parent,] = line.split(' ',)
      .filter(function isNumber(word,) {
        return word !== '';
      },)
      .map(Number,);
    if ((pid === undefined) || (parent === undefined)) continue;
    /**
     The parent's other children.
     */
    const siblings = children.get(parent,);
    if (siblings === undefined) {
      children.set(
        parent,
        [pid,],
      );
    }
    else {
      siblings.push(pid,);
    }
  }
  /**
   Numbers found, read while it grows.
   */
  const found = [root,];
  for (const parent of found) found.push(...(children.get(parent,) ?? []),);
  return found.slice(1,);
}

/**
 Ends a test file's process and everything it started.

 The group is stopped before the processes are listed, so that none of it starts another between the listing and the
 end.

 @param pid - the file's process number, which is also its group's
 */
function endEverythingOf(pid: number,): void {
  if (!HAS_GROUPS) {
    /* oxlint-disable-next-line no-restricted-syntax/no-sync -- Structurally synchronous process-exit cleanup: the runner's signal handler ends the file's process before exiting; see package/oxlint-plugin/no-restricted-syntax/doc/lint-suppression-boundaries.md. */
    spawnSync(
      'taskkill',
      [
        '/t',
        '/f',
        '/pid',
        String(pid,),
      ],
      { stdio: 'inherit', },
    );
    return;
  }
  signalIfThere({
    target: -pid,
    signal: 'SIGSTOP',
  },);
  /**
   Processes that left the group, found while their parents still stand.
   */
  const below = descendantsOf(pid,);
  signalIfThere({
    target: -pid,
    signal: 'SIGKILL',
  },);
  for (const descendant of below) {
    signalIfThere({
      target: descendant,
      signal: 'SIGKILL',
    },);
  }
}

/**
=======
>>>>>>> main
 Ends a running test file.

 @param signal - the signal the runner itself was ended by, which everything the file started is given as a terminal
 would give it; left out to end everything outright
 */
export type EndTestFile = (signal?: NodeJS.Signals,) => void;

/**
 How one test file's run ended.
 */
export type TestFileEnding = {
  /**
   Whether it ended by itself with status 0.
   */
  readonly passed: boolean;
  /**
   Whether it was ended because it passed its limit.
   */
  readonly endedAtLimit: boolean;
};

/**
 Runs one test file that must never be ended for taking long, such as one that holds a rented machine, in the runner's
 own group and with the runner's own output.

 @param args - arguments of this Node that run the file

 @param cwd - folder it runs in

 @param env - environment it is given

 @param onStart - told how to end the file

 @returns how it ended
 */
async function runWithoutLimit({
  args,
  cwd,
  env,
  onStart,
}: {
  readonly args: readonly string[];
  readonly cwd: string;
  readonly env: NodeJS.ProcessEnv;
  readonly onStart: (end: EndTestFile,) => void;
},): Promise<TestFileEnding> {
  /**
   The file's process.
   */
  const child = spawn(
    'node',
    [...args,],
    {
      cwd,
      env,
      stdio: 'inherit',
    },
  );
  onStart(function end(): void {
    child.kill('SIGKILL',);
  },);
  /**
   Exit status, which is null when a signal ended the file.
   */
  const [code,] = await once(
    child,
    'exit',
  ) as readonly unknown[];
  return {
    passed: code === 0,
    endedAtLimit: false,
  };
}

/**
 Runs one test file to its end, or to its limit.

 @param args - arguments of this Node that run the file

 @param cwd - folder it runs in

 @param env - environment it is given

 @param name - what the lines about it call it

 @param limitMilliseconds - how long it may run, left out for a file that must not be ended

 @param onStart - told how to end the file, so that a runner which is itself ended can end it too

 @returns how it ended

 @throws {@link Error} when no process could be started

 @example
 ```ts
 const ending = await runTestFileUnderLimit({ args: ['a.unit.test.ts'], cwd, env, name: 'a', onStart: () => {} });
 ```
 */
export async function runTestFileUnderLimit({
  args,
  cwd,
  env,
  name,
  limitMilliseconds,
  onStart,
}: {
  readonly args: readonly string[];
  readonly cwd: string;
  readonly env: NodeJS.ProcessEnv;
  readonly name: string;
  readonly limitMilliseconds?: number;
  readonly onStart: (end: EndTestFile,) => void;
},): Promise<TestFileEnding> {
  if (limitMilliseconds === undefined) {
    return await runWithoutLimit({
      args,
      cwd,
      env,
      onStart,
    },);
  }
  /**
   The file's process, leading a group of its own. It reads nothing: a process outside the terminal's group that read
   from the terminal would be stopped by the system.
   */
  const child = spawn(
    'node',
    [...args,],
    {
      cwd,
      env,
      detached: HAS_GROUPS,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  if (child.pid === undefined) {
    /**
     Why no process started.
     */
    const [error,] = await once(
      child,
      'error',
    ) as readonly unknown[];
    throw new Error(
      `unit test file ${name} could not be started`,
      { cause: error, },
    );
  }
  /**
   The file's process number, which is also its group's.
   */
  const { pid, } = child;
  onStart(function end(signal?: NodeJS.Signals,): void {
    if (signal === undefined) {
      // The runner is leaving: the event gives no time to list processes, so the file's whole group is killed outright.
      if (HAS_GROUPS) {
        signalIfThere({
          target: -pid,
          signal: 'SIGKILL',
        },);
        return;
      }
      child.kill('SIGKILL',);
      return;
    }
    // What the file started gets the runner's signal, as it did while it shared the runner's group.
    if (HAS_GROUPS) {
      signalIfThere({
        target: -pid,
        signal,
      },);
    }
    child.kill('SIGKILL',);
  },);
  /**
   Settles when the process is gone and both pipes have ended, asked for now so neither end can be missed.
   */
  const closed = once(
    child,
    'close',
  );
  /**
   Everything the file printed, in the order it arrived.
   */
  const printed: Buffer[] = [];
  /**
   The two streams passed on.
   */
  const passed = [
    {
      from: child.stdout,
      lines: passAStreamOnInWholeLines(function toOutput(piece: Buffer,): void {
        process.stdout
          .write(piece,);
      },),
    },
    {
      from: child.stderr,
      lines: passAStreamOnInWholeLines(function toError(piece: Buffer,): void {
        process.stderr
          .write(piece,);
      },),
    },
  ];
  for (const {
    from,
    lines,
  } of passed) {
    from.on(
      'data',
      function keepAndPass(piece: Buffer,): void {
        printed.push(piece,);
        lines.take(piece,);
      },
    );
  }
  /**
   Whether the limit passed.
   */
  const limit = { passed: false, };
  /**
   What ends the file at its limit.
   */
  const timer = setTimeout(
    function endAtLimit(): void {
      limit.passed = true;
      console.error(`unit test file ${name} ran past its limit of ${String(limitMilliseconds / MILLISECONDS_PER_SECOND,)} s: ending it with everything it started`,);
      void endEverythingOf(pid,);
    },
    limitMilliseconds,
  );
  /**
   Exit status, which is null when a signal ended the file.
   */
  const [code,] = await once(
    child,
    'exit',
  ) as readonly unknown[];
  clearTimeout(timer,);
  /**
   Whether forcing the file's group to end found processes of its own still in it.
   */
  const endedLeftovers = HAS_GROUPS && signalIfThere({
    target: -pid,
    signal: 'SIGKILL',
  },);
  // What the file left in its group outlives it, and may hold its pipes for as long as it lives.
  if (endedLeftovers && (!limit.passed)) {
    console.error(`unit test file ${name} ended with processes of its own still running: ended them`,);
  }
  /**
   What gives up on output something outside the group holds.
   */
  const held = setTimeout(
    function stopReading(): void {
      console.error(`unit test file ${name} has ended, but a process it started outside its group still holds its output after ${String(HELD_OUTPUT_MILLISECONDS / MILLISECONDS_PER_SECOND,)} s; that process is left running`,);
      child.stdout
        .destroy();
      child.stderr
        .destroy();
    },
    HELD_OUTPUT_MILLISECONDS,
  );
  await closed;
  clearTimeout(held,);
  for (const { lines, } of passed) lines.finish();
  if (limit.passed) {
    console.log(`---- what ${name} had printed when it was ended ----`,);
    process.stdout
      .write(Buffer.concat(printed,),);
    console.log(`\n---- end of what ${name} had printed ----`,);
  }
  return {
    passed: (code === 0) && (!limit.passed),
    endedAtLimit: limit.passed,
  };
}
