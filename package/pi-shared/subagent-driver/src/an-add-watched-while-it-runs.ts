/**
 Runs one command the way a launcher runs a worktree add: reads every line it prints as the line arrives, judges each line and the
 bytes its process tree moves on the disk for a sign of work, and ends the command only after it has shown none for the window that
 holds.

 The owner's answer of 2026-11-29 replaced the add's fifteen-minute clock with a bound on silence
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "How a slow `git worktree add` is judged: a bound on silence"), and this is where that bound is applied. What the launcher reads is
 `signs-of-work-an-add-shows.ts`: the two notices the wrapper prints from a clock, read for the step or the child they name and never
 for the seconds they count, beside every other line, which the wrapper and Git print because something happened. Beside them it
 counts the bytes the add's process tree moved on the disk (`disk-bytes-an-add-moved.ts`), because the copy of the checkout's ignored
 state moves bytes and prints nothing but the clock's notice.

 Two things this runner does not do. It puts no clock on the whole command: the deciding sentence is that "the add's bound is
 progress and no longer a clock", so a command that goes on showing work is waited for however long it takes. And it kills the
 command alone: the signal reaches it as the bound it replaces did, so a killed add leaves the Git it started to end with the pipe it
 writes to, which is the state the launcher's clearing already answers.

 @module
 */

import {
  spawn,
  type ChildProcess,
} from 'node:child_process';
import { once, } from 'node:events';
import { setTimeout as wait, } from 'node:timers/promises';
import {
  aTreeNoLookHasSeen,
  lookAtTheTreeOfAnAdd,
  movedSinceTheLookBefore,
  type TreeOfAnAdd,
} from './disk-bytes-an-add-moved.ts';
import {
  quietWindowMillisecondsOf,
  type QuietWindows,
} from './quiet-windows-of-the-git-wrapper.ts';
import type { CommandOutput, } from './run-command.ts';
import {
  type GatheredOutput,
  LINE_FEED,
  NO_OUTPUT,
  linesAndRest,
  withMore,
} from './lines-and-output-of-a-watched-command.ts';
import {
  aFreshReading,
  meaningOfALine,
  type ReadingOfAnAdd,
} from './signs-of-work-an-add-shows.ts';
import {
  type QuietEnding,
  theQuietEndingLine,
} from './the-line-a-launcher-writes-when-an-add-shows-no-work.ts';

//region Constants

/**
 Milliseconds between two looks at an add's process tree.

 One second is a sixtieth of the shortest window the wrapper gives a step (a minute), so an add that stops moving is noticed within
 a small fraction of its window, and it is long enough that an add of several minutes pays a handful of reads of `/proc` rather
 than a stream of them.
 */
const LOOK_MILLISECONDS = 1_000;

/**
 Milliseconds the last bytes of a command's pipes are given after the command itself has ended.

 A command whose own children hold its pipes leaves them open when it is ended, so the end of its streams is a wait with no bound of
 its own: the answer is the command's own exit, and what a pipe still held a moment later is read for that moment and then left.
 */
const STREAM_DRAIN_MILLISECONDS = 250;

//endregion Constants

//region Running a command whose lines are read

/**
 How a command whose lines are judged runs.
 */
export type WatchedCommandRequest = {
  /**
   The program, found on `PATH`.
   */
  readonly command: string;

  /**
   Its arguments, each kept whole.
   */
  readonly words: readonly string[];

  /**
   The folder it runs in.
   */
  readonly folder: string;

  /**
   Variables to add to the environment it inherits.
   */
  readonly environment: Readonly<Record<string, string>>;

  /**
   The wrapper's two windows, which decide how long a silent step may run.
   */
  readonly windows: QuietWindows;

  /**
   Where each line of its standard error goes as it arrives, for a caller that shows them.

   Nothing else reads them: a caller that hands no sink judges the lines and keeps them in the answer alone.
   */
  readonly onLine?: (line: string) => void;

  /**
   Milliseconds between two looks at its process tree, which a control shortens.
   */
  readonly lookMilliseconds?: number;
};

/**
 What a watched command answered, and what ended it when it was ended for showing no sign of work.
 */
export type WatchedCommandEnding = {
  /**
   What it printed and how it ended.
   */
  readonly output: CommandOutput;

  /**
   What the launcher saw, when the silence bound is what ended it.
   */
  readonly quietEnding?: QuietEnding;
};

/**
 What one run of a watched command has read so far, kept in one place so the loop, the readers and the ending write it.
 */
type Watch = {
  /**
   What each stream has printed.
   */
  output: {
    /**
     What the standard output printed.
     */
    stdout: GatheredOutput;

    /**
     What the standard error printed.
     */
    stderr: GatheredOutput;
  };

  /**
   What the lines of the standard error have said.
   */
  reading: ReadingOfAnAdd;

  /**
   When a sign of work was last read, as milliseconds since the epoch.
   */
  lastWorkAt: number;

  /**
   What the looks at the process tree have seen.
   */
  tree: TreeOfAnAdd;

  /**
   The piece of a line the standard error has not ended yet.
   */
  pending: string;

  /**
   What ended the command for its silence, when the silence bound is what did.
   */
  quietEnding?: QuietEnding;

  /**
   Whether the signal was sent, so the close that follows is read as the bound's rather than the command's own.
   */
  stoppedForSilence: boolean;
};

/**
 Reads every line one chunk of a command's standard error finished, and keeps the piece that is not a line yet.

 @param watch - what the run has read so far

 @param chunk - what arrived on the standard error

 @param onLine - where each finished line goes, when a caller shows them

 @example
 ```ts
 readTheLinesOf({ watch, chunk, });
 ```
 */
function readTheLinesOf({
  watch,
  chunk,
  onLine,
}: {
  readonly watch: Watch;
  readonly chunk: string;
  readonly onLine?: (line: string) => void;
},): void {
  /**
   The lines this chunk finished, and the piece of the line still coming.
   */
  const {
    lines,
    rest
  } = linesAndRest({
    pending: watch.pending,
    chunk,
  },);
  watch.pending = rest;
  for (const line of lines) {
    if (line.trim() === '') {
      continue;
    }
    onLine?.(line,);
    /**
     What this line says, and what the lines say after it.
     */
    const meaning = meaningOfALine({
      reading: watch.reading,
      line,
    },);
    watch.reading = meaning.reading;
    if (meaning.signOfWork) {
      watch.lastWorkAt = Date.now();
    }
  }
}

/**
 Waits for a process to end, then answers that it did.

 @param closed - the promise the process's own close resolves, which waits for every stream it wrote to close as well

 @param exited - the promise the process's own exit resolves

 @returns what ended the wait for its end

 @example
 ```ts
 const ending = await endedWhenClosed({ closed, exited });
 ```
 */
async function endedWhenClosed({
  closed,
  exited,
}: {
  readonly closed: Promise<unknown[]>;
  readonly exited: Promise<unknown[]>;
},): Promise<'ended'> {
  await Promise.race([
    exited,
    closed,
  ],);
  // The streams of a command whose own children hold them may never close, so the last bytes of a pipe are given this grace and no
  // more: an add that was ended for its silence is answered at once rather than when its Git children finally go.
  await Promise.race([
    closed,
    wait(STREAM_DRAIN_MILLISECONDS,),
  ],);
  return 'ended';
}

/**
 Waits for the operating system to answer that a program could not be started at all.

 @param started - the promise the process's own error resolves

 @returns what ended the wait for its end

 @example
 ```ts
 const ending = await neverStarted({ started });
 ```
 */
async function neverStarted({ started, }: { readonly started: Promise<unknown[]> },): Promise<'not-started'> {
  await started;
  return 'not-started';
}

/**
 Watches one command until it ends, ending it when it has shown no sign of work for the window that holds.

 @param request - the command, where its lines go, and the windows it is judged under

 @param child - the process the command runs as

 @param watch - what the run has read so far, which this fills

 @param endingOfTheCommand - what ends the wait for the command, which this stops at

 @example
 ```ts
 await watchTheAdd({ request, child, watch, endingOfTheCommand });
 ```
 */
async function watchTheAdd({
  request,
  child,
  watch,
  endingOfTheCommand,
}: {
  readonly request: WatchedCommandRequest;
  readonly child: ChildProcess;
  readonly watch: Watch;
  readonly endingOfTheCommand: Promise<'ended' | 'not-started'>;
},): Promise<void> {
  /**
   When the command was started, on the clock every figure here is measured by.
   */
  const startedAt = watch.lastWorkAt;
  /**
   The windows the caller gave, which decide how long a silent step may run and how often the tree is looked at.
   */
  const {
    windows,
    lookMilliseconds = LOOK_MILLISECONDS,
  } = request;
  for (;;) {
    // The wait is what the looks are paced by, and the command's own end stops it: a command that has answered is never looked at
    // again, so nothing reads a process folder after the process is gone.
    // oxlint-disable-next-line eslint/no-await-in-loop -- one look after another is what a bound on silence is; see doc/lint/sequential-awaits.md
    await Promise.race([
      wait(lookMilliseconds,),
      endingOfTheCommand,
    ],);
    if ((child.exitCode !== null) || (child.signalCode !== null)
      || (child.pid === undefined)) {
      return;
    }
    if (watch.stoppedForSilence) {
      continue;
    }
    /**
     What the command's process tree looks like now.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- each look is the one after it, and the wait between them is the bound
    const processes = await lookAtTheTreeOfAnAdd({ rootPid: child.pid, },);
    /**
     Whether that look moved bytes since the one before, and what it leaves to compare the next one with.
     */
    const look = movedSinceTheLookBefore({
      tree: watch.tree,
      processes,
    },);
    watch.tree = look.tree;
    if (look.moved) {
      watch.lastWorkAt = Date.now();
    }
    /**
     The window that holds for the step the add last said it is in.
     */
    const windowMilliseconds = quietWindowMillisecondsOf({
      stepClass: watch.reading
        .stepClass,
      windows,
    },);
    /**
     The silence the command has shown by now.
     */
    const quiet = Date.now() - watch.lastWorkAt;
    if (quiet < windowMilliseconds) {
      continue;
    }
    watch.quietEnding = {
      quietMilliseconds: quiet,
      ranMilliseconds: Date.now() - startedAt,
      windowMilliseconds,
      stepClass: watch.reading
        .stepClass,
      ...(watch.reading
        .stepWords
        === undefined ? {} : { stepWords: watch.reading
          .stepWords, }),
    };
    watch.stoppedForSilence = true;
    child.kill('SIGKILL',);
  }
}

/**
 Runs one command, judges its lines and the bytes its process tree moves for a sign of work, and ends it after the window that
 holds passes with none.

 @param request - the command, where its lines go, and the windows it is judged under

 @returns what it printed and how it ended, and what ended it when it was ended for showing no sign of work

 @example
 ```ts
 const answered = await runWatchedCommand({ command: 'git', words, folder, environment, windows, });
 ```
 */
export async function runWatchedCommand(request: WatchedCommandRequest,): Promise<WatchedCommandEnding> {
  /**
   The process, whose standard error is read line by line.
   */
  const child: ChildProcess = spawn(
    request.command,
    [...request.words,],
    {
      cwd: request.folder,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
      env: {
        ...process.env,
        ...request.environment,
      },
    },
  );
  /**
   What the run has read so far.
   */
  const watch: Watch = {
    output: {
      stdout: NO_OUTPUT,
      stderr: NO_OUTPUT,
    },
    reading: aFreshReading(),
    lastWorkAt: Date.now(),
    tree: aTreeNoLookHasSeen(),
    pending: '',
    stoppedForSilence: false,
  };
  child.stdout
    ?.setEncoding('utf8',);
  child.stderr
    ?.setEncoding('utf8',);
  child.stdout
    ?.on(
    'data',
    function outputArrived(chunk: string,) {
      watch.output = {
        ...watch.output,
        stdout: withMore({
          printed: watch.output
            .stdout,
          chunk,
        },),
      };
    },
    );
  child.stderr
    ?.on(
    'data',
    function errorArrived(chunk: string,) {
      watch.output = {
        ...watch.output,
        stderr: withMore({
          printed: watch.output
            .stderr,
          chunk,
        },),
      };
      readTheLinesOf({
        watch,
        chunk,
        ...(request.onLine === undefined ? {} : { onLine: request.onLine, }),
      },);
    },
    );
  /**
   How it ended, which is its status or the signal that ended it.
   */
  const closed: Promise<unknown[]> = once(
    child,
    'close',
  );
  /**
   When the command itself ended, which comes before its pipes close when something it started holds them.
   */
  const exited: Promise<unknown[]> = once(
    child,
    'exit',
  );
  /**
   Whether the command never started at all, which is the operating system's answer rather than a bound's.
   */
  const started: Promise<unknown[]> = once(
    child,
    'error',
  );
  /**
   What ends the wait for the command: its own end, or the answer that it never started.
   */
  const endingOfTheCommand: Promise<'ended' | 'not-started'> = Promise.race([
    endedWhenClosed({
      closed,
      exited,
    },),
    neverStarted({ started, },),
  ],);
  await watchTheAdd({
    request,
    child,
    watch,
    endingOfTheCommand,
  },);
  /**
   What ended the wait, which is known by now.
   */
  const ending = await endingOfTheCommand;
  /**
   The last piece of a line, which the command never ended with a break: a notice whose break never came still says what the add
   was doing when it stopped.
   */
  const leftOver = watch.pending;
  watch.pending = '';
  if (leftOver !== '') {
    readTheLinesOf({
      watch,
      chunk: `${leftOver}${LINE_FEED}`,
      ...(request.onLine === undefined ? {} : { onLine: request.onLine, }),
    },);
  }
  if (ending === 'not-started') {
    // A program that never started has no status of its own, and the operating system's answer is the whole of what a caller
    // reads: the close it would have answered never comes, so nothing waits for it.
    /**
     What the operating system answered.
     */
    const [failure,] = await started;
    return {
      output: {
        status: (-1),
        stdout: watch.output
          .stdout
          .text,
        stderr: watch.output
          .stderr
          .text,
        problem: String(failure,),
      },
    };
  }
  /**
   What the command ended with.
   */
  const [status, signal,] = await exited;
  return {
    output: {
      status: ((typeof status) === 'number') ? status : (-1),
      stdout: watch.output
        .stdout
        .text,
      stderr: watch.output
        .stderr
        .text,
      ...((watch.quietEnding === undefined) ? {} : { problem: theQuietEndingLine({ ending: watch.quietEnding, },) }),
      ...(watch.stoppedForSilence ? { killedByItsOwnBound: true, } : {}),
      ...((typeof signal) === 'string' ? { signal, } : {}),
    },
    ...((watch.quietEnding === undefined) ? {} : { quietEnding: watch.quietEnding, }),
  };
}

//endregion Running a command whose lines are read
