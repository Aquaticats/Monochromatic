/**
 Real sops/age fixtures for the env-local-json tests.

 Every fixture lives in a disposable `mktemp` directory with a freshly
 generated age identity. No repository store, credential, or committed key
 material is read or written. A missing `sops` or `age-keygen` fails with the
 install command to run.

 Every tool call is bounded by a window of silence and a ceiling: the runner
 waits for the tool to close its output, keeps waiting while the tool prints or
 asks for a processor, stops the tool's whole process group when neither happens
 for the window, and reports the bound that passed beside the tool's own
 standard error instead of install advice alone (`FixtureCommandError`).

 @module
 */

import { Buffer, } from 'node:buffer';
import {
  type ChildProcess,
  spawn,
  type SpawnOptions,
} from 'node:child_process';
import { once, } from 'node:events';
import type { Readable, } from 'node:stream';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  join,
} from 'node:path';
import { randomUUID, } from 'node:crypto';

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';

//region Constants

/**
 Prefix for every freshly generated fixture directory.
 */
const FIXTURE_PREFIX = 'env-local-json-test-';

/**
 File name of the encrypted store inside a fixture root.
 */
const STORE_FILE_NAME = '.env.local.json';

/**
 File name of the generated age identity inside a fixture root.
 */
const IDENTITY_FILE_NAME = 'identity.txt';

/**
 Marker preceding the public key in an age identity file.
 */
const PUBLIC_KEY_MARKER = 'public key: ';

/**
 Marker starting the comment line that holds the public key.
 */
const PUBLIC_KEY_COMMENT_START = '#';

/**
 How long one tool call may show no sign of work before the runner stops it,
 including no byte on its standard output.

 This is a guard against a tool that has stopped working, not a speed limit on a
 tool that is working. The deadline the four cases of the driver's suite were
 failed by was a single wall clock of 15,000 ms, and that wall clock is not a
 lower bound on what a working call costs: under host load a call of a few
 milliseconds' own work is billed seconds or tens of seconds of wall clock,
 because the whole run shares a small CPU quota between 32 test files.

 Sized from measurements taken where the fixture's users run it, five whole-suite
 runs of the driver's unit suite on 2026-11-30, each in its own capped scope, one
 cap per arm, with the host's load average and the count of other Pi runs recorded
 beside each (the run logs and one timing record per call are kept under `keep/`
 in the round's scratch folder and restated in
 `doc/troubleshooting/subagent-driver-suite-fails-under-host-load.md`):

 - `CPUQuota=300%`, the cap the failing round of issue 6742 ran the suite under,
   ran three times: 36 tool calls with a median of 200.5 ms, 183.5 ms and 188.5 ms
   and a slowest of 1618 ms, 3405 ms and 2998 ms, at load averages of 18.77, 78.90
   and 213.82 with 53, 59 and 85 other Pi runs; the slowest whole
   `createSopsFixture` call took 2905 ms, 5500 ms and 4418 ms;
 - `CPUQuota=1000%`, the cap a Pi round runs under: 36 calls with a median of
   67.0 ms and a slowest of 6509 ms, at load average 227.00 with 61 other Pi
   runs;
 - `CPUQuota=3200%`, the control arm of the same round, on the same host at the
   same time: 36 calls with a median of 43.5 ms and a slowest of 264 ms, and the
   slowest whole `createSopsFixture` call took 526 ms.

 Against that control the capped arms are 1.5 to 4.6 times slower at the median
 and 6.1 to 24.7 times slower at the slowest call, and the spread between two
 runs at one cap (1618 to 3405 ms at 300%) is as wide as the difference between
 the caps: one run's slowest call does not tell the caps apart. Sixty seconds is
 17.6 times the slowest call measured at the failing round's own cap, and four
 times the 15,000 ms a working call of this suite has already passed, which is
 the one figure that round proves and this round's host, loaded as it was, did
 not reproduce. It stands to a host that makes a working call eighteen times
 slower than its own median, the widest spread measured here. It cannot prove
 that no host makes a working, silent call slower than a minute: a call that is
 working and prints nothing for a minute is still failed.

 `sops` and `age-keygen` print nothing while they work, so for the fixture's own
 tools this window is what bounds a call. A tool that prints part of its result,
 or that a look finds waiting for a processor or for the disk (states `R` and `D`
 of `proc(5)`), keeps the window alive; {@link FIXTURE_COMMAND_CEILING_MS} is
 what still ends one that keeps printing after it stopped making progress.
 */
export const FIXTURE_COMMAND_QUIET_MS = 60_000;

/**
 Longest one tool call may run whatever it prints, so no test waits forever
 behind a tool whose standard output never stops.

 Twice {@link FIXTURE_COMMAND_QUIET_MS}: a call may outlive its window only
 while it keeps delivering its result, and two windows is where that stops too.
 A tool that prints and then hangs therefore costs two minutes, and one that
 only hangs costs the window. This figure is not sized from a measurement of a
 working call, because no working call of this suite has needed it: it bounds
 the wait, and every call that reaches it reports which bound it reached.
 */
export const FIXTURE_COMMAND_CEILING_MS: number = 2 * FIXTURE_COMMAND_QUIET_MS;

/**
 Signal sent to a tool's process group when a bound passes. Nothing of a
 fixture tool has state worth a graceful stop, and a tool that ignores
 SIGTERM would keep the wait alive.
 */
const KILL_SIGNAL = 'SIGKILL';

/**
 `process.kill` code for a process group with nothing left in it, which is the
 state a deadline wants.
 */
const GROUP_ALREADY_GONE_CODE = 'ESRCH';

/**
 Retained bytes from standard error. The same fixture measurement collected 75 bytes from `age-keygen`, none from
 successful sops commands, and 935 bytes from a sops decrypt with the wrong throwaway identity. Four KiB preserves
 several times that diagnostic text while bounding what a noisy tool can add to every failing test report.
 */
export const MAX_FIXTURE_COMMAND_STDERR_BYTES: number = 4 * (2 ** 10);

/**
 Largest delay accepted by Node's `setTimeout` without reducing it to 1 ms.
 */
const MAX_TIMER_DELAY_MS = (2 ** 31) - 1;

/**
 Milliseconds between two looks at a tool that prints nothing.

 A quarter of a second is short enough that a small window is still looked at near
 its own end, and long enough that a call of a few seconds reads the record of its
 tool a handful of times rather than a stream of them.
 */
const QUIET_LOOK_MILLISECONDS = 250;

/**
 The state letters a running tool reports while it is working although it prints
 nothing, from `proc(5)`: `R` is running or ready to run, and `D` is waiting for
 the disk. Every other letter is a process that is not going to move on its own,
 and a process that ended has no letter at all.
 */
const STATES_OF_WORK: ReadonlySet<string> = new Set<string>([
  'D',
  'R',
],);

/**
 Reads whether a state letter means the tool is working, which keeps its quiet
 window alive although it has printed nothing.

 @param state - the letter `proc(5)` reports for one process

 @returns whether the tool is working

 @example
 ```ts
 showsWorkOfState('R'); // true
 showsWorkOfState('S'); // false
 ```
 */
export function showsWorkOfState(state: string,): boolean {
  return STATES_OF_WORK.has(state,);
}

/**
 What a look reads of the tool's process: its state letter, or this sentinel when
 no record can be read, which covers a process that ended, one this account may not
 read, and a platform without `/proc`. None of those is a sign of work, so a call
 that reads none of them keeps only its quiet window.
 */
const NO_STATE_READABLE: unique symbol = Symbol(
  'the process record of this tool could not be read',
);

//endregion Constants

//region Types

/**
 Disposable real-toolchain fixture.
 */
export type SopsFixture = {
  /**
   Disposable fixture root.
   */
  readonly root: string;

  /**
   Path of the generated age identity.
   */
  readonly identityPath: string;

  /**
   Public age recipient matching the identity.
   */
  readonly recipient: string;

  /**
   Path of the default encrypted store.
   */
  readonly storePath: string;

  /**
   Values encrypted into the default store.
   */
  readonly values: Readonly<Record<string, string>>;

  /**
   Removes the fixture tree after the test.
   */
  [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Disposable temporary directory owned by one test.
 */
export type TempRoot = {
  /**
   Absolute temporary directory path.
   */
  readonly root: string;

  /**
   Removes the directory tree after the test.
   */
  [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Captured result of one fixture subprocess.
 */
type CommandResult = {
  /**
   Accumulated standard output.
   */
  readonly stdout: string;
};

/**
 Starts one tool child with both output pipes. Node's `spawn` by default.
 */
export type SpawnFixtureTool = (
  command: string,
  args: readonly string[],
  options: SpawnOptions,
) => ChildProcess;

/**
 Signals one process group. Node's `process.kill` through
 {@link signalProcessGroup} by default.

 @param processGroupId - group id to signal, which is the negative of its leader's pid

 @param signal - signal to send
 */
export type SignalProcessGroup = ({
  processGroupId,
  signal,
}: {
  readonly processGroupId: number;
  readonly signal: NodeJS.Signals;
},) => void;

/**
 Options for {@link runCommand}.
 */
export type RunCommandOptions = {
  /**
   Executable to run.
   */
  readonly command: string;

  /**
   Arguments passed without a shell.
   */
  readonly args: readonly string[];

  /**
   Extra environment values layered over the test process environment.
   */
  readonly extraEnv?: Readonly<Record<string, string>>;

  /**
   Longest the tool may show no sign of work, in milliseconds, counting a byte of
   its output as a sign and a look that finds it waiting for a processor or the
   disk.
   */
  readonly quietMilliseconds?: number;

  /**
   Longest the whole call may run whatever the tool prints, in milliseconds.

   This is the last bound: it ends a tool that keeps printing after it stopped
   making progress, so no test waits forever behind one. A call that reaches it
   reports it rather than the quiet window.
   */
  readonly ceilingMilliseconds?: number;

  /**
   Test seam: starts the tool child. Defaults to `spawn`. A test passes a stand-in
   child so it can fail a pipe read or a group signal, which no fixture tool
   produces on demand.
   */
  readonly spawnTool?: SpawnFixtureTool;

  /**
   Test seam: signals one process group. Defaults to `signalProcessGroup`, which
   calls `process.kill`. A test passes its own signaler to assert the stop or to
   show the report when signalling fails.
   */
  readonly signalGroup?: SignalProcessGroup;
};

/**
 The state of one tool's process as one look found it.
 */
type StateOfProcess = string | typeof NO_STATE_READABLE;

/**
 The clock of one call: when it started, when its tool last showed a sign of work,
 and whether the call has ended.
 */
type CallClock = {
  /**
   Whether the call has ended, after which a look decides nothing.
   */
  finished: boolean;

  /**
   When the whole call started, in milliseconds on the process clock, which the
   ceiling counts from.
   */
  startedAt: number;

  /**
   When the tool last showed a sign of work, in milliseconds on the process clock.
   */
  lastWorkAt: number;

  /**
   What the last look at the tool's own process record said when it could not read
   one, or the empty string while every look read a letter.
   */
  lastStateReadFailure: string;
};

/**
 A fixture tool call that did not complete successfully.
 */
export class FixtureCommandError extends Error {
  /**
   Distinguishes fixture failures in test reports.
   */
  override readonly name = 'FixtureCommandError';
}

//endregion Types

//region Command execution

/**
 Signals one process group through the operating system's own kill.

 @param processGroupId - group id to signal, which is the negative of its leader's pid

 @param signal - signal to send
 */
function signalProcessGroup({
  processGroupId,
  signal,
}: {
  readonly processGroupId: number;
  readonly signal: NodeJS.Signals;
},): void {
  process.kill(
    processGroupId,
    signal,
  );
}

/**
 Starts the clock of one call, both its bounds counted from the same instant.

 @returns the clock, with the tool having shown no sign of work yet
 */
function aCallClock(): CallClock {
  /**
   The instant the call started, which is also when its tool last showed work.
   */
  const startedAt = performance.now();
  return {
    finished: false,
    lastStateReadFailure: '',
    lastWorkAt: startedAt,
    startedAt,
  };
}

/**
 Runs one real tool and captures its whole standard output.

 The capture ends at the tool's `close` event, never at its `exit` event: a
 tool can end while its standard output pipe still holds unread data, and a
 join there yields empty or cut text that then lands in a fixture store.

 The capture stays here instead of going through `collectChildStdout` in
 `./sops-stdout-capture.ts` because this package's lint refuses a fixture
 module that imports its package's source, and the built artifact that lint
 allows would make every suite importing this fixture need this package built
 first. `fixture.unit.test.ts` guards the event this join waits for.

 The tool runs in a process group of its own, so the deadline can stop a
 helper the tool left behind holding either pipe. A helper that leaves that
 group itself survives the deadline; nothing here can find it again.

 Exported so a test can drive a stand-in tool the fixture's own helpers cannot
 name, such as one whose standard output arrives after its exit event.

 @param command - executable to run

 @param args - arguments passed without a shell

 @param extraEnv - extra environment values layered over the process environment

 @param quietMilliseconds - longest the tool may show no sign of work, defaulting to {@link FIXTURE_COMMAND_QUIET_MS}

 @param ceilingMilliseconds - longest the whole call may run, defaulting to {@link FIXTURE_COMMAND_CEILING_MS}

 @param spawnTool - test seam that starts the child, `spawn` by default

 @param signalGroup - test seam that signals a process group, `process.kill` by default

 @returns captured standard output

 @throws {@link FixtureCommandError} if a bound is invalid, the tool cannot start, either output cannot be read,
 the tool exits non-zero or by signal, or a bound passes. Failures may include bounded standard error, never
 standard output or the inherited environment.

 @example
 ```ts
 const result = await runCommand({ command: 'age-keygen', args: ['--version'] });
 ```
 */
export async function runCommand({
  command,
  args,
  extraEnv,
  quietMilliseconds = FIXTURE_COMMAND_QUIET_MS,
  ceilingMilliseconds = FIXTURE_COMMAND_CEILING_MS,
  spawnTool = spawn,
  signalGroup = signalProcessGroup,
}: RunCommandOptions,): Promise<CommandResult> {
  /**
   Tool and argument boundaries as passed to spawn, not a shell command.
   */
  const invocation = JSON.stringify([
    command,
    ...args,
  ],);
  /**
   Both bounds are read the same way, so a caller naming either one gets the same
   refusal.
   */
  const bounds = [
    {
      bound: quietMilliseconds,
      name: 'quietMilliseconds',
    },
    {
      bound: ceilingMilliseconds,
      name: 'ceilingMilliseconds',
    },
  ] as const;
  for (const named of bounds) {
    if ((!Number.isInteger(named.bound,)) || (named.bound < 1)
      || (named.bound > MAX_TIMER_DELAY_MS)) {
      throw new FixtureCommandError(
        `Fixture command ${invocation} has an invalid ${named.name} (${String(named.bound,)} ms). `
          + `Use a whole number of milliseconds from 1 to ${String(MAX_TIMER_DELAY_MS,)}.`,
      );
    }
  }

  /**
   Standard output chunks, kept separate from diagnostics because they can contain plaintext.
   */
  const captured: string[] = [];
  /**
   Prefix of standard error, measured before decoding so the limit is in bytes.
   */
  const diagnostic = {
    bytes: Buffer.alloc(MAX_FIXTURE_COMMAND_STDERR_BYTES,),
    length: 0,
    truncated: false,
  };

  /**
   Names the invocation and attaches only the retained tool diagnostic.

   @param explanation - result and what to do about it

   @param cause - underlying process or stream error, when available

   @returns failure ready to throw or reject
   */
  function failure({
    explanation,
    cause,
  }: {
    readonly explanation: string;
    readonly cause?: unknown;
  },): FixtureCommandError {
    /**
     Visible warning when the captured diagnostic is only a prefix.
     */
    const note = diagnostic.truncated
      ? `\n[Standard error truncated after ${String(MAX_FIXTURE_COMMAND_STDERR_BYTES,)} bytes]`
      : '';
    /**
     Diagnostic omitted entirely when the tool wrote nothing to standard error.
     */
    const detail = diagnostic.length === 0
      ? ''
      : `\nStandard error:\n${diagnostic.bytes
        .toString(
          'utf8',
          0,
          diagnostic.length,
        )}${note}`;
    return new FixtureCommandError(
      `Fixture command ${invocation} ${explanation}${detail}`,
      { cause, },
    );
  }

  /**
   Distinguishes a missing executable or interpreter from other launch failures.

   @param error - cause reported by Node

   @returns failure with remediation specific to the launch attempt
   */
  function launchFailure(error: unknown,): FixtureCommandError {
    /**
     A missing executable or interpreter has different remediation from a denied or invalid launch.
     */
    const missing = Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT');
    /**
     Installation guidance applies only to the fixture's own tools.
     */
    const install = (command === 'sops') || (command === 'age-keygen')
      ? " If the fixture tools are not installed, run 'pants --no-pantsd export-codegen //:chromapm.install'."
      : '';
    /**
     Actions that may fix the observed launch failure.
     */
    const advice = missing
      ? `Check the executable path or PATH and any interpreter the tool requires.${install} Then retry.`
      : 'Check that the tool is executable and the arguments are valid, then retry.';
    return failure({
      explanation: `could not start: ${caughtValueText(error,)}. ${advice}`,
      cause: error,
    },);
  }

  /**
   Starts the child in a process group of its own, preserving the same error
   contract for synchronous launch failures.

   The separate group is what lets the deadline stop a helper the tool left
   behind: a signal to the group reaches the tool and every process it started
   that did not leave the group itself. The cost is that a terminal signal sent
   to the test run's own group no longer reaches the tool, so an interrupted run
   leaves it to this deadline to stop.

   @returns child from which the runner reads both streams

   @throws {@link FixtureCommandError} when Node rejects the launch before starting the tool
   */
  function startTool(): ChildProcess {
    try {
      return spawnTool(
        command,
        [...args,],
        {
          detached: true,
          env: {
            ...process.env,
            ...extraEnv,
          },
          stdio: [
            'ignore',
            'pipe',
            'pipe',
          ],
        },
      );
    }
    catch (error) {
      throw launchFailure(error,);
    }
  }

  /**
   Child to wait on and stop if necessary.
   */
  const child = startTool();
  /**
   Pipes owned by the runner rather than inherited by the test process.
   */
  const {
    stdout,
    stderr,
  } = child;
  /**
   Interrupts the close wait on a bound that passed or a failed pipe read.
   */
  const stopWaiting = new AbortController();
  /**
   This call's clock, kept in one object so nothing here is a binding a later
   statement can see change.
   */
  const clock = aCallClock();
  /**
   Ends the looks on every return or throw, so one armed while the call ended
   decides nothing.
   */
  using _stopLooking = {
    [Symbol.dispose]: function stopLooking(): void {
      clock.finished = true;
    },
  };

  /**
   Records one byte either output stream delivered as a sign of work, which pushes
   the quiet window back.
   */
  function sawWork(): void {
    clock.lastWorkAt = performance.now();
  }

  /**
   Checks whether the direct child has reported any kind of exit.

   @returns whether stopping the direct child could still affect it
   */
  function isRunning(): boolean {
    return (child.exitCode === null) && (child.signalCode === null);
  }

  /**
   Records failed pipe reads as command failures instead of allowing an uncaught stream error.

   @param pipeName - stream named in diagnostic

   @returns error listener for the named stream
   */
  function pipeErrorListener(pipeName: string,): (error: Error) => void {
    return function reportPipeError(error: Error,): void {
      stopWaiting.abort(failure({
        cause: error,
        explanation: `could not read ${pipeName}: ${caughtValueText(error,)}. Check the tool and retry.`,
      },),);
    };
  }

  /**
   Stops the tool and every helper it left in its process group.

   A tool can exit while a helper it started still owns an output pipe, so
   stopping only the direct child leaves that helper running with the wait
   already abandoned. The group id is the direct child's own id because
   {@link startTool} starts it detached.

   @param processGroupId - process id of the direct child, which is its group id

   @param reported - failure already established, which a stop problem is reported after

   @throws {@link FixtureCommandError} when the group could not be signalled, unless it had already ended
   */
  function stopToolGroup({
    processGroupId,
    reported,
  }: {
    readonly processGroupId: number;
    readonly reported: FixtureCommandError;
  },): void {
    try {
      signalGroup({
        processGroupId: -processGroupId,
        signal: KILL_SIGNAL,
      },);
    }
    catch (error) {
      /**
       A group with nothing left in it cannot hold an output pipe open.
       */
      if (Error.isError(error,) && ('code' in error)
        && (error.code === GROUP_ALREADY_GONE_CODE)) {
        return;
      }
      throw new FixtureCommandError(
        `${reported.message}\nCould not stop the tool's process group ${String(-processGroupId,)}: `
          + `${caughtValueText(error,)}. Check whether the tool or a helper it left is still running.`,
        { cause: reported, },
      );
    }
  }

  stdout?.on(
    'error',
    pipeErrorListener('standard output',),
  );
  stderr?.on(
    'error',
    pipeErrorListener('standard error',),
  );
  stdout?.setEncoding('utf8',);
  stdout?.on(
    'data',
    function captureOutput(chunk: string,): void {
      sawWork();
      captured.push(chunk,);
    },
  );
  stderr?.on(
    'data',
    function captureDiagnostic(chunk: Buffer,): void {
      sawWork();
    /**
     Bytes that fit; keep draining after the cap so the writer cannot become blocked.
     */
      const copied = chunk.copy(
        diagnostic.bytes,
        diagnostic.length,
      );
      diagnostic.length += copied;
      if (copied < chunk.length)
        diagnostic.truncated = true;
    },
  );

  /**
   Reads the state letter the tool's own process reports, which tells a tool waiting
   for a processor from one that is not going to run again.

   @returns the letter, or {@link NO_STATE_READABLE} when no record can be read
   */
  async function stateOfTool(): Promise<StateOfProcess> {
    if (child.pid === undefined)
      return NO_STATE_READABLE;
    try {
      /**
       The record of that process, whose name field can hold spaces and is passed
       over to reach the state letter.
       */
      const record = await readFile(
        `/proc/${String(child.pid,)}/stat`,
        'latin1',
      );
      return record
        .slice(record.lastIndexOf(')',) + 1,)
        .trimStart()
        .charAt(0,);
    }
    catch (error) {
      /**
       Nothing readable here is one sign of work fewer rather than a failure of the
       call: the process ended before its record was read, this account may not read
       it, or the platform keeps no `/proc`. What the read said is kept for a
       failure that has to explain what the runner could and could not see.
       */
      clock.lastStateReadFailure = caughtValueText(error,);
      return NO_STATE_READABLE;
    }
  }

  /**
   Ends the wait, naming the bound that passed.

   @param boundMilliseconds - bound that passed, in milliseconds

   @param explanation - what the tool was doing when it passed
   */
  function reportBoundPassed({
    boundMilliseconds,
    explanation,
  }: {
    readonly boundMilliseconds: number;
    readonly explanation: string;
  },): void {
    stopWaiting.abort(failure({
      explanation: `did not complete within ${String(boundMilliseconds,)} ms. ${explanation}`,
    },),);
  }

  /**
   Arms the next look, no later than the quiet window's own end.
   */
  function lookAgain(): void {
    /**
     Time the tool has gone without a sign of work.
     */
    const quietFor = performance.now() - clock.lastWorkAt;
    setTimeout(
      function lookOnceMore(): void {
        void lookAtTheCall();
      },
      Math.min(
        QUIET_LOOK_MILLISECONDS,
        Math.max(
          1,
          quietMilliseconds - quietFor,
        ),
      ),
    );
  }

  /**
   One look at a running call: the ceiling first, then the quiet window.

   It reports a bound by ending the wait rather than by throwing, so the look it
   arms is the only thing waiting on it.
   */
  async function lookAtTheCall(): Promise<void> {
    if (clock.finished)
      return;
    /**
     Elapsed time since the call started and since its last sign of work.
     */
    const now = performance.now();
    /**
     Time the tool has gone without a sign of work.
     */
    const quietFor = now - clock.lastWorkAt;
    /**
     Time the whole call has run.
     */
    const runningFor = now - clock.startedAt;
    /**
     What the tool itself is doing, or the sentinel when it has ended and a helper
     holds a pipe.
     */
    const state = await stateOfTool();
    if (clock.finished)
      return;
    /**
     How far past each bound the call is, so a look the host delayed reports the
     bound that passed first rather than whichever is checked first.
     */
    const quietOvershoot = quietFor - quietMilliseconds;
    /**
     How far past its ceiling the whole call is.
     */
    const runningOvershoot = runningFor - ceilingMilliseconds;
    if ((runningOvershoot >= 0) && (runningOvershoot >= quietOvershoot)) {
      reportBoundPassed({
        boundMilliseconds: ceilingMilliseconds,
        explanation: `The tool kept the call open for ${String(Math.round(runningFor,),)} ms, which is this call's ceiling. `
          + 'Check whether the tool is writing more than a store, then raise ceilingMilliseconds for this test.',
      },);
      return;
    }
    /**
     Whether the tool is working although it printed nothing.
     */
    const working = ((typeof state) === 'string') && showsWorkOfState(state,);
    if (working) {
      sawWork();
      lookAgain();
      return;
    }
    if (quietOvershoot >= 0) {
      /**
       The direct child can have exited while a helper still owns either pipe.
       */
      const detail = isRunning()
        ? 'Check why the tool stopped working.'
        : 'The tool exited, but its output did not close. Check whether a helper still holds its output open.';
      /**
       What the looks could not read of the tool itself, which is when a tool
       waiting for a processor goes unnoticed here.
       */
      const unreadable = clock.lastStateReadFailure === ''
        ? ''
        : ` The runner could not read the tool's own process record: ${clock.lastStateReadFailure}.`;
      reportBoundPassed({
        boundMilliseconds: quietMilliseconds,
        explanation: `${detail}${unreadable} `
          + 'This is the quiet window: a working tool keeps it alive by printing or by asking for a processor or the disk. '
          + 'If the delay is expected, raise quietMilliseconds for this test and retry.',
      },);
      return;
    }
    lookAgain();
  }

  lookAgain();
  try {
    await once(
      child,
      'close',
      { signal: stopWaiting.signal, },
    );
  }
  catch (error) {
    /**
     The abort reason is our deadline or pipe error; otherwise `once` rejected with the child's launch error.
     */
    const reason: unknown = stopWaiting.signal
      .reason;
    /**
     Report the original failure even when stopping the tool runs into a problem of its own.
     */
    const reported = reason instanceof FixtureCommandError ? reason : launchFailure(error,);
    stdout?.destroy();
    stderr?.destroy();
    if (child.pid !== undefined) {
      child.unref();
      stopToolGroup({
        processGroupId: child.pid,
        reported,
      },);
    }
    throw reported;
  }
  if (child.signalCode !== null) {
    throw failure({
      explanation: `was terminated by ${child.signalCode}. Check what sent the signal before retrying.`,
    },);
  }
  if (child.exitCode !== 0) {
    throw failure({
      explanation: `exited with status ${String(child.exitCode,)}. Check the tool's diagnostic and fixture inputs, then retry.`,
    },);
  }
  return { stdout: captured.join('',), };
}

//endregion Command execution

//region Fixture helpers

/**
 Extracts the age public key from an identity file's comment line.

 @param identityText - full text of the generated identity file

 @returns age recipient string

 @throws Error when the identity file has no public-key comment

 @example
 ```ts
 const recipient = publicKeyFromIdentity({ identityText });
 ```
 */
function publicKeyFromIdentity({
  identityText,
}: {
  readonly identityText: string;
},): string {
  /**
   Comment line holding the public key, or the whole file when absent.
   */
  const lines = identityText.split('\n',);
  for (const line of lines) {
    if (!line.startsWith(PUBLIC_KEY_COMMENT_START,))
      continue;
    /**
     Offset of the public-key marker on this comment line.
     */
    const markerStart = line.indexOf(PUBLIC_KEY_MARKER,);
    if (markerStart === (-1))
      continue;
    return line.slice(markerStart + PUBLIC_KEY_MARKER.length,)
      .trim();
  }
  throw new Error('generated age identity has no public-key comment',);
}

/**
 Creates one disposable temporary directory.

 @param prefix - directory-name prefix

 @returns disposable temporary root

 @example
 ```ts
 await using temp = await createTempRoot({ prefix: 'env-local-json-' });
 ```
 */
export async function createTempRoot({
  prefix,
}: {
  readonly prefix?: string;
} = {},): Promise<TempRoot> {
  /**
   Fresh temporary directory.
   */
  const root = await mkdtemp(join(
    scratchRoot(),
    prefix ?? FIXTURE_PREFIX,
  ),);
  await chmod(
    root,
    0o700,
  );
  return {
    root,
    [Symbol.asyncDispose]: async function removeRoot(): Promise<void> {
      await rm(
        root,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

/**
 A repository whose link to the 860 drive dangles: a link at `<root>/repolink` to a folder on a drive that is not mounted,
 and a home whose repository link identity file (phase `after`) names that link.

 @param root - disposable root that holds the link, the mount point stand-in and the home

 @returns the link path, the store path through it, and the home

 @example
 ```ts
 const gone = await createRepositoryOnGoneDrive({ root: temp.root });
 ```
 */
export async function createRepositoryOnGoneDrive({
  root,
}: {
  readonly root: string;
},): Promise<{
  readonly home: string;
  readonly link: string;
  readonly store: string;
  readonly mountPoint: string
}> {
  /**
   Stand-in for the mount point of a drive that is not mounted.
   */
  const mountPoint = join(
    root,
    'not-a-mount',
  );
  /**
   Where the link points: a folder that is not there.
   */
  const target = join(
    mountPoint,
    'repository',
    'Monochromatic',
  );
  /**
   The repository's old path.
   */
  const link = join(
    root,
    'repolink',
  );
  /**
   Home that holds the identity file.
   */
  const home = join(
    root,
    'identity-home',
  );
  await mkdir(
    mountPoint,
    { recursive: true, },
  );
  await symlink(
    target,
    link,
  );
  await mkdir(
    join(
      home,
      '.config',
      'monochromatic-dev',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      home,
      '.config',
      'monochromatic-dev',
      'repository-link.json',
    ),
    JSON.stringify({
      linkPath: link,
      linkText: target,
      canonicalRoot: target,
      mountPoint,
      driveUuid: 'DRIVE',
      nvmeUuid: 'NVME',
      rootCommit: 'abc123',
      phase: 'after',
    },),
  );
  return {
    home,
    link,
    mountPoint,
    store: join(
      link,
      '.env.local.json',
    ),
  };
}

/**
 Encrypts one JSON document with the fixture's age recipient.

 @param fixture - fixture owning the recipient and root

 @param json - plaintext JSON document

 @param fileName - store file name inside the fixture root

 @returns path of the encrypted store

 @example
 ```ts
 const storePath = await encryptJson({ fixture, json: '{"A":"x"}', fileName: 'store.json' });
 ```
 */
export async function encryptJson({
  fixture,
  json,
  fileName,
}: {
  readonly fixture: SopsFixture;
  readonly json: string;
  readonly fileName: string;
},): Promise<string> {
  /**
   Temporary plaintext file removed after encryption.
   */
  const plaintextPath = join(
    fixture.root,
    `plaintext-${randomUUID()}.json`,
  );
  /**
   Encrypted output path.
   */
  const storePath = join(
    fixture.root,
    fileName,
  );
  await writeFile(
    plaintextPath,
    json,
    'utf8',
  );
  /**
   Disposable guard that removes the plaintext file on every exit path.
   */
  await using _plaintext = {
    [Symbol.asyncDispose]: async function removePlaintext(): Promise<void> {
      await rm(
        plaintextPath,
        { force: true, },
      );
    },
  };
  /**
   Encryption result carrying the ciphertext on stdout.
   */
  const result = await runCommand({
    args: [
      '--encrypt',
      '--age',
      fixture.recipient,
      '--input-type',
      'json',
      '--output-type',
      'json',
      plaintextPath,
    ],
    command: 'sops',
  },);
  await writeFile(
    storePath,
    result.stdout,
    {
      encoding: 'utf8',
      mode: 0o600,
    },
  );
  return storePath;
}

/**
 Decrypts an encrypted store with the fixture identity.

 @param fixture - fixture owning the identity

 @param storePath - encrypted store path

 @returns validated top-level string values

 @throws Error when the store is not a JSON object of strings

 @example
 ```ts
 const values = await decryptStore({ fixture, storePath: fixture.storePath });
 ```
 */
export async function decryptStore({
  fixture,
  storePath,
}: {
  readonly fixture: SopsFixture;
  readonly storePath: string;
},): Promise<Readonly<Record<string, string>>> {
  /**
   Decryption result carrying plaintext JSON on stdout.
   */
  const result = await runCommand({
    args: [
      '--decrypt',
      '--output-type',
      'json',
      storePath,
    ],
    command: 'sops',
    extraEnv: { SOPS_AGE_KEY_FILE: fixture.identityPath, },
  },);
  /**
   Parsed decrypted document.
   */
  const parsed: unknown = JSON.parse(
    result.stdout,
  );
  if (((typeof parsed) !== 'object') || (parsed === null)
    || Array.isArray(parsed,)) {
    throw new Error('decrypted fixture store is not a JSON object',);
  }
  /**
   Validated string values collected from the document.
   */
  const values: Record<string, string> = {};
  for (const [key, value,] of Object.entries(parsed,)) {
    if ((typeof value) !== 'string')
      throw new Error(`decrypted fixture key ${key} is not a string`,);
    values[key] = value;
  }
  return values;
}

/**
 Creates a disposable fixture with a generated identity and encrypted store.

 @param values - values encrypted into the default store

 @returns disposable fixture

 @throws {@link FixtureCommandError} when sops or age-keygen cannot run successfully

 @example
 ```ts
 await using fixture = await createSopsFixture({ values: { A: 'x' } });
 ```
 */
export async function createSopsFixture({
  values,
}: {
  readonly values: Readonly<Record<string, string>>;
},): Promise<SopsFixture> {
  /**
   Disposable fixture root.
   */
  const root = await mkdtemp(join(
    scratchRoot(),
    FIXTURE_PREFIX,
  ),);
  await chmod(
    root,
    0o700,
  );
  /**
   Generated age identity path.
   */
  const identityPath = join(
    root,
    IDENTITY_FILE_NAME,
  );
  await runCommand({
    args: [
      '--output',
      identityPath,
    ],
    command: 'age-keygen',
  },);
  await chmod(
    identityPath,
    0o600,
  );
  /**
   Generated identity text.
   */
  const identityText = await readFile(
    identityPath,
    'utf8',
  );
  /**
   Fixture under construction; the store path is filled in after encryption.
   */
  const fixture: SopsFixture = {
    identityPath,
    recipient: publicKeyFromIdentity({ identityText, },),
    root,
    storePath: join(
      root,
      STORE_FILE_NAME,
    ),
    values,
    [Symbol.asyncDispose]: async function removeFixture(): Promise<void> {
      await rm(
        root,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
  await encryptJson({
    fileName: STORE_FILE_NAME,
    fixture,
    json: JSON.stringify(values,),
  },);
  return fixture;
}

/**
 Generates an additional age identity inside a fixture root.

 @param fixture - fixture owning the root

 @param fileName - identity file name inside the fixture root

 @returns path of the generated identity

 @example
 ```ts
 const wrongIdentity = await createIdentityFile({ fixture, fileName: 'wrong.txt' });
 ```
 */
export async function createIdentityFile({
  fixture,
  fileName,
}: {
  readonly fixture: SopsFixture;
  readonly fileName: string;
},): Promise<string> {
  /**
   Generated identity path.
   */
  const identityPath = join(
    fixture.root,
    fileName,
  );
  await runCommand({
    args: [
      '--output',
      identityPath,
    ],
    command: 'age-keygen',
  },);
  await chmod(
    identityPath,
    0o600,
  );
  return identityPath;
}

/**
 Builds a reader environment that cannot see the developer's identity
 variables or real store configuration.

 @param home - fixture home directory

 @param extra - extra environment values to layer in

 @returns environment ready for `readEnvLocalJson`

 @example
 ```ts
 const env = readerEnvironment({ home: fixture.root });
 ```
 */
export function readerEnvironment({
  home,
  extra,
}: {
  readonly home: string;
  readonly extra?: Readonly<Record<string, string>>;
},): Readonly<Record<string, string>> {
  return {
    PATH: process.env
      .PATH
      ?? '',
    HOME: home,
    TMPDIR: scratchRoot(),
    ...extra,
  };
}

//endregion Fixture helpers
