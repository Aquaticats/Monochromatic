/**
 The fixture's command runner returns the whole standard output, or rejects
 with a bounded diagnostic, including when an inherited pipe stays open.

 The regression this guards: `runCommand` joined its captured chunks at the
 tool's `exit` event, which fires while the tool's standard output pipe can
 still hold unread data. A tool whose output reaches this process after that
 event leaves the join short, and `encryptJson` then writes the cut text as a
 store that every reader refuses as "not the JSON a sops store is".

 The stand-in tool below is a real process, not a synthetic emitter: it prints
 the head of a store, leaves a background subshell holding its standard output
 open, and exits. The tail therefore reaches this process strictly after the
 direct child's `exit` event, whichever way the scheduler runs the two.

 The bounds' own guards are here too: the runner destroys both pipes, signals the
 tool's whole process group so a helper it left is stopped with it, and reports
 what it could not stop. A stand-in child below drives the failure paths no real
 tool produces on demand, such as a failed pipe read.

 The three controls this wait answers issue 6742 with are here as well, each with
 the arm that is red before the change beside the one that is green after it: a
 working call longer than the figure that failed, a call whose output arrives in
 pieces through pauses inside its window, and a tool that prints without end.

 @module
 */

import { Buffer, } from 'node:buffer';
import type { ChildProcess, } from 'node:child_process';
import { existsSync, } from 'node:fs';
import {
  chmod,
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
  FIXTURE_COMMAND_CEILING_MS,
  FIXTURE_COMMAND_QUIET_MS,
  FixtureCommandError,
  MAX_FIXTURE_COMMAND_STDERR_BYTES,
  runCommand,
  showsWorkOfState,
  type SignalProcessGroup,
} from './fixture.ts';

//region Constants

/**
 Name of the stand-in key, the one key a stand-in store declares.
 */
const STAND_IN_KEY_NAME = 'STAND_IN_NAME';

/**
 Start of the stand-in value, up to the point where the stand-in cuts the
 document: the head ends inside this value, so a join that stops there holds
 text no reader can parse.
 */
const STAND_IN_VALUE_HEAD = 'stand-in-value-';

/**
 End of that value, which the stand-in prints after its direct child has ended.
 */
const STAND_IN_VALUE_TAIL = 'and-its-own-tail';

/**
 Values the stand-in store declares, which is what a cut store cannot parse to.
 */
const STAND_IN_VALUES: Readonly<Record<string, string>> = {
  [STAND_IN_KEY_NAME]: `${STAND_IN_VALUE_HEAD}${STAND_IN_VALUE_TAIL}`,
};

/**
 Whole document the stand-in tool prints, written by the same JSON encoder a
 store is written with so no part of it is written twice.
 */
const WHOLE_STORE = JSON.stringify(STAND_IN_VALUES,);

/**
 First half of that document: everything before the end of its one value. A
 join that stops here holds text no reader can parse.
 */
const STORE_HEAD = WHOLE_STORE.slice(
  0,
  WHOLE_STORE.indexOf(STAND_IN_VALUE_TAIL,),
);

/**
 Second half: the rest of that value and the document's close, which the stand-in
 prints after its direct child has ended.
 */
const STORE_TAIL = WHOLE_STORE.slice(STORE_HEAD.length,);

/**
 Seconds the stand-in's background subshell waits before printing the tail:
 long enough that the direct child has ended in every observed run, so the
 tail cannot arrive before `exit`.
 */
const TAIL_DELAY_SECONDS = 0.3;

/**
 File name of the stand-in executable inside its disposable root.
 */
const STAND_IN_TOOL_NAME = 'stand-in-tool';

/** Arguments that must be identified as distinct strings, not reconstructed as a shell command. */
const STAND_IN_ARGS = ['store with spaces.json', 'quote" and\nnewline',];

/** Status reported by the failing stand-in tool. */
const STAND_IN_FAILURE_STATUS = 3;

/** Diagnostic written only by the stand-in, including a multibyte character to distinguish bytes from characters. */
const STDOUT_MARKER = 'plaintext kept out of failures';
const STDERR_MARKER = 'stand-in diagnostic: café';
const STDERR_AFTER_CAP = 'diagnostic tail kept out of failures';
const INSTALL_COMMAND = 'pants --no-pantsd export-codegen //:chromapm.install';

/** Large enough to fill the operating system's pipe if the reader stops draining after retaining its prefix. */
const FLOOD_PADDING_BYTES = (2 ** 10) * (2 ** 10);

/**
 Test window and ceiling long after the stand-in can start, but before its
 deliberately open pipes close.
 */
const TEST_DEADLINE_MS = 500;
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The wall clock this fixture failed working calls by before issue 6742: the whole
 call, output drain included, had 15,000 ms, and the four cases of the driver's
 suite met it under host load.
 */
const THE_FIGURE_THAT_FAILED_MS = 15_000;

/**
 How far past {@link THE_FIGURE_THAT_FAILED_MS} the slow stand-in works, so its
 call measurably outlasts that figure and still sits far inside the shipped window.
 */
const SLOW_CALL_MARGIN_MS = 1_000;
/**
 The whole slow call, in seconds: past the figure that failed, inside the shipped
 window, and the same money the old deadline spent before reporting.
 */
const SLOW_CALL_SECONDS = (THE_FIGURE_THAT_FAILED_MS + SLOW_CALL_MARGIN_MS)
  / MILLISECONDS_PER_SECOND;
/** Finite so a missing deadline gives a failed assertion instead of stranding a tool. */
const HOLD_SECONDS = (4 * TEST_DEADLINE_MS) / MILLISECONDS_PER_SECOND;

/**
 How long a timing control allows itself before the harness gives up on it.

 A control that measures a 500 ms bound still needs the harness not to give up
 while a look is waiting on a starved process: on 2026-11-30, at load average 289,
 a look armed for 250 ms ran more than fourteen seconds late, so the bound it
 reports arrives well after the figure it names. This is the harness's net, never a
 bound a control asserts.
 */
const CONTROL_TIMEOUT_MS = 2 * FIXTURE_COMMAND_QUIET_MS;

/**
 How much longer than the figure a test allows itself where it compares two
 figures rather than waiting on one.
 */
const LOADED_HOST_TIMEOUT_FACTOR = 4;

/**
 Window of the control whose stand-in must outlive it while it keeps printing.

 It is wide on purpose: a chunk of a shell loop under host load can arrive many
 seconds later than its own pause. On 2026-11-30 a window of 1,000 ms ended the
 stand-in that prints every 100 ms instead of its ceiling at load average near 100,
 one of 4,000 ms did the same at load average 329, and one of 8,000 ms at load
 average 289, so this figure stands far above anything this host has shown.
 */
const PIECES_WINDOW_MS = 40 * TEST_DEADLINE_MS;

/**
 Longest the pieces control's call may run: far above the window it must outlive,
 and only a net under a call the test never stops.
 */
const PIECES_CEILING_MS = 3 * PIECES_WINDOW_MS;

/**
 Ceiling the control of a tool that never stops printing gives it, which is short so
 the control costs seconds rather than the window it keeps alive: the window that
 control gives the tool is the wide one, so no chunk gap can end the call instead.
 */
const CEILING_CONTROL_MS = 4 * TEST_DEADLINE_MS;

/**
 Seconds one chunk of a printing stand-in waits before the next.
 */
const CHUNK_PAUSE_SECONDS = TEST_DEADLINE_MS / (10 * MILLISECONDS_PER_SECOND);

/**
 The states `proc(5)` reports, and whether each one means the tool is working while
 it prints nothing.
 */
const STATES_AND_WHETHER_THEY_WORK: readonly (readonly [string, boolean,])[] = [
  ['D', true,],
  ['R', true,],
  ['S', false,],
  ['T', false,],
  ['Z', false,],
  ['', false,],
];

/**
 Seconds the tool and its helper wait before each writes a survival marker,
 well after {@link TEST_DEADLINE_MS} has passed.
 */
const SURVIVAL_DELAY_SECONDS = (2 * TEST_DEADLINE_MS) / MILLISECONDS_PER_SECOND;

/**
 Milliseconds the survival test waits past the markers' own delay before
 reading them, so a process the runner failed to stop has written its marker.
 */
const SURVIVAL_CHECK_DELAY_MS = (3 * MILLISECONDS_PER_SECOND) / 2;

/**
 Group id the stand-in child reports, chosen so the group signal names a number
 no process of this machine owns.
 */
const STAND_IN_GROUP_ID = 4_242;

/**
 Signal the deadline must send: a stop a tool can ignore would leave the wait it
 already abandoned alive.
 */
const EXPECTED_KILL_SIGNAL = 'SIGKILL';

/**
 Failure a stand-in pipe read reports.
 */
const STAND_IN_PIPE_FAILURE = 'stand-in pipe failure';

//endregion Constants

//region Helpers

/**
 Writes a shell stand-in for one invocation of the fixture runner.

 @param root - disposable directory that holds the executable
 @param lines - stand-in's shell statements after the shebang

 @returns path of the executable

 @example
 ```ts
 const toolPath = await writeStandInTool({ root: temp.root, lines: ['exit 0'] });
 ```
 */
async function writeStandInTool({
  root,
  lines,
}: {
  readonly root: string;
  readonly lines: readonly string[];
},): Promise<string> {
  /**
   Path of the stand-in executable.
   */
  const path = join(
    root,
    STAND_IN_TOOL_NAME,
  );
  /**
   Executable text with a final newline so the last statement is complete.
   */
  const script = ['#!/bin/sh', ...lines, '',].join('\n',);
  await writeFile(
    path,
    script,
    { mode: 0o700, },
  );
  await chmod(
    path,
    0o700,
  );
  return path;
}

/**
 Reads the failure surfaced to the fixture's caller, rethrowing errors outside the runner's contract.

 @param options - invocation expected to fail
 @returns diagnostic emitted by the fixture runner
 */
async function commandFailureMessage(options: Parameters<typeof runCommand>[0],): Promise<string> {
  try {
    await runCommand(options,);
  }
  catch (error) {
    if (!(error instanceof FixtureCommandError))
      throw error;
    expect(error.message,).toContain(JSON.stringify([options.command, ...options.args,],),);
    return error.message;
  }
  throw new Error(`Expected fixture command ${options.command} to reject, but it returned normally.`,);
}

/**
 A stand-in child and the two pipes the test can fail.
 */
type StandInTool = {
  /**
   Child the runner is made to start instead of a tool.
   */
  readonly child: ChildProcess;

  /**
   Standard output pipe the test can fail.
   */
  readonly stdout: PassThrough;

  /**
   Standard error pipe the test can fail.
   */
  readonly stderr: PassThrough;
};

/**
 Builds a child no real tool produces on demand: its pipes never close by
 themselves, so a failure the runner cleans up after can be raised here.

 The events the runner waits for come from an `EventTarget`, which is why the
 runner's child surface is only what `once` and the two pipes need.

 @param pid - group id the child reports, absent when the runner must not try to stop it

 @returns the stand-in child and its pipes
 */
function standInChild({ pid }: { readonly pid?: number; } = {},): StandInTool {
  /**
   Events the runner waits for on this child.
   */
  const events = new EventTarget();
  /**
   Standard output pipe the test can fail.
   */
  const stdout = new PassThrough();
  /**
   Standard error pipe the test can fail.
   */
  const stderr = new PassThrough();
  /**
   Child surface: the pipes, the exit state a stand-in never reaches, and the
   event methods a real child inherits from `EventEmitter` or `EventTarget`.
   */
  const child = Object.freeze({
    addEventListener: events.addEventListener.bind(events,),
    dispatchEvent: events.dispatchEvent.bind(events,),
    exitCode: null,
    pid,
    removeEventListener: events.removeEventListener.bind(events,),
    signalCode: null,
    stderr,
    stdout,
    unref: function unref(): void {
      // A stand-in has no operating-system handle to release.
    },
  },) as unknown as ChildProcess;
  return {
    child,
    stderr,
    stdout,
  };
}

/**
 Runs the fixture runner against a stand-in child whose named pipe fails.

 The runner attaches its pipe listeners before it awaits the child, so the
 failure raised here reaches them instead of the stream's unhandled-error path.

 @param pipe - pipe whose read fails
 @param signalGroup - signaler the runner is given, the operating system's kill when absent

 @returns the rejection message and the child the runner used
 */
async function standInChildFailure({
  pipe,
  signalGroup,
}: {
  readonly pipe: 'standard output' | 'standard error';
  readonly signalGroup?: SignalProcessGroup;
},): Promise<{ readonly message: string; readonly standIn: StandInTool; }> {
  /**
   The stand-in child and its pipes.
   */
  const standIn = standInChild({ pid: STAND_IN_GROUP_ID, },);
  /**
   The runner's pending call, which the pipe failure below rejects.
   */
  const pending = runCommand({
    args: [],
    command: STAND_IN_TOOL_NAME,
    spawnTool: function startStandInChild(): ChildProcess {
      return standIn.child;
    },
    ...(signalGroup === undefined ? {} : { signalGroup, }),
  },);
  /**
   The pipe the test fails, named so the runner reports which read broke.
   */
  const stream = pipe === 'standard output' ? standIn.stdout : standIn.stderr;
  stream.emit('error', new Error(STAND_IN_PIPE_FAILURE,),);
  try {
    await pending;
  }
  catch (error) {
    if (!(error instanceof FixtureCommandError))
      throw error;
    return {
      message: error.message,
      standIn,
    };
  }
  throw new Error('expected the fixture runner to reject a failed pipe read',);
}

/**
 What one arm of a control did: either the captured standard output, or the
 failure the runner reported.
 */
type ArmResult = {
  /**
   Captured standard output, when the call returned.
   */
  readonly stdout?: string;

  /**
   Failure message, when the call rejected.
   */
  readonly message?: string;

  /**
   How long the call took, in milliseconds.
   */
  readonly elapsed: number;
};

/**
 Runs one fixture command and reports what it did, without throwing.

 @param options - invocation to run

 @returns the output or the failure message, and how long the call took
 */
async function armResult(options: Parameters<typeof runCommand>[0],): Promise<ArmResult> {
  /**
   When the call started, so its length is measured rather than assumed.
   */
  const startedAt = performance.now();
  try {
    const result = await runCommand(options,);
    return {
      elapsed: performance.now() - startedAt,
      stdout: result.stdout,
    };
  }
  catch (error) {
    if (!(error instanceof FixtureCommandError))
      throw error;
    return {
      elapsed: performance.now() - startedAt,
      message: error.message,
    };
  }
}

//endregion Helpers

await describe({
  children: [
    it({
      fn: async () => {
        // The split below is what makes the first test able to fail: a head that
        // were already a whole document would parse, and a join stopping there
        // would look complete.
        expect(JSON.parse(WHOLE_STORE,),).toEqual(STAND_IN_VALUES,);
        expect(`${STORE_HEAD}${STORE_TAIL}`,).toBe(WHOLE_STORE,);
        expect(function parseHead(): void {
          JSON.parse(STORE_HEAD,);
        },).toThrow();
      },
      name: 'splits its stand-in store inside the value, not between tokens',
    },),
    it({
      fn: async () => {
        await using temp = await createTempRoot({ prefix: 'env-local-json-run-command-', },);
        /**
         Path of the tool whose tail arrives after its exit event.
         */
        const toolPath = await writeStandInTool({
          root: temp.root,
          lines: [
            `printf '%s' '${STORE_HEAD}'`,
            `( sleep ${String(TAIL_DELAY_SECONDS,)}; printf '%s' '${STORE_TAIL}' ) &`,
            'exit 0',
          ],
        },);
        /**
         What the fixture's runner captured from that tool.
         */
        const result = await runCommand({
          args: [],
          command: toolPath,
        },);
        expect(result.stdout,)
          .toBe(WHOLE_STORE,);
        // The consequence, not just the text: text cut inside a value is a store no reader can parse, which is how the cut
        // text `encryptJson` wrote reached the driver suite as a SyntaxError.
        expect(JSON.parse(result.stdout,),)
          .toEqual(STAND_IN_VALUES,);
      },
      name: 'returns the standard output a tool writes after its exit event, once its child closes',
    },),
    it({
      fn: async () => {
        await using temp = await createTempRoot();
        const message = await commandFailureMessage({
          args: STAND_IN_ARGS,
          command: 'sops',
          extraEnv: { PATH: temp.root, },
        },);
        expect(message,).toContain('could not start:',);
        expect(message,).toContain('ENOENT',);
        expect(message,).toContain(INSTALL_COMMAND,);
      },
      name: 'gives install advice when a fixture tool is missing from PATH',
    },),
    it({
      fn: async () => {
        await using temp = await createTempRoot();
        const message = await commandFailureMessage({ args: STAND_IN_ARGS, command: join(temp.root, STAND_IN_TOOL_NAME,), },);
        expect(message,).toContain('ENOENT',);
        expect(message,).toContain('interpreter',);
        expect(message,).not.toContain(INSTALL_COMMAND,);
      },
      name: 'does not prescribe fixture tool installation for a missing stand-in',
    },),
    it({
      fn: async () => {
        await using temp = await createTempRoot();
        const command = join(temp.root, 'sops',);
        await writeFile(command, '#!/bin/sh\n', { mode: 0o600, },);
        const message = await commandFailureMessage({
          args: STAND_IN_ARGS,
          command: 'sops',
          extraEnv: { PATH: temp.root, },
        },);
        expect(message,).toContain('EACCES',);
        expect(message,).toContain('Check that the tool is executable',);
        expect(message,).not.toContain(INSTALL_COMMAND,);
      },
      name: 'reports a fixture tool that exists but is not executable without install advice',
    },),
    it({
      fn: async () => {
        const message = await commandFailureMessage({ args: ['\0',], command: 'sops', },);
        expect(message,).toContain('could not start:',);
        expect(message,).not.toContain(INSTALL_COMMAND,);
      },
      name: 'reports a launch rejected before starting a tool',
    },),
    it({
      fn: async () => {
        await using temp = await createTempRoot();
        const command = await writeStandInTool({
          root: temp.root,
          lines: [
            `printf '%s' '${STDOUT_MARKER}'`,
            `( sleep ${String(TAIL_DELAY_SECONDS,)}; printf '%s' '${STDERR_MARKER}' >&2 ) >/dev/null &`,
            `exit ${String(STAND_IN_FAILURE_STATUS,)}`,
          ],
        },);
        const message = await commandFailureMessage({ args: STAND_IN_ARGS, command, },);
        expect(message,).toContain(`exited with status ${String(STAND_IN_FAILURE_STATUS,)}`,);
        expect(message,).toContain(`Standard error:\n${STDERR_MARKER}`,);
        expect(message,).not.toContain('truncated',);
        expect(message,).not.toContain(STDOUT_MARKER,);
        expect(message,).not.toContain(INSTALL_COMMAND,);
      },
      name: 'reports non-zero status and stderr after exit without stdout or install advice',
    },),
    it({
      fn: async () => {
        await using temp = await createTempRoot();
        const command = await writeStandInTool({
          root: temp.root,
          lines: [
            `printf '%s%*s%s' '${STDERR_MARKER}' ${String(FLOOD_PADDING_BYTES,)} '' '${STDERR_AFTER_CAP}' >&2`,
            `exit ${String(STAND_IN_FAILURE_STATUS,)}`,
          ],
        },);
        const message = await commandFailureMessage({ args: [], command, },);
        const padding = ' '.repeat(MAX_FIXTURE_COMMAND_STDERR_BYTES - Buffer.byteLength(STDERR_MARKER,),);
        expect(message,).toContain(`exited with status ${String(STAND_IN_FAILURE_STATUS,)}`,);
        expect(message,).toContain(
          `Standard error:\n${STDERR_MARKER}${padding}\n`
            + `[Standard error truncated after ${String(MAX_FIXTURE_COMMAND_STDERR_BYTES,)} bytes]`,
        );
        expect(message,).not.toContain(STDERR_AFTER_CAP,);
      },
      name: 'drains noisy stderr but retains only the bounded byte prefix',
    },),
    it({
      fn: async () => {
        await using temp = await createTempRoot();
        const command = await writeStandInTool({ root: temp.root, lines: ['kill -TERM "$$"',], },);
        const message = await commandFailureMessage({ args: [], command, },);
        expect(message,).toContain('was terminated by SIGTERM',);
        expect(message,).not.toContain('exited with status',);
        expect(message,).not.toContain('Standard error:',);
        expect(message,).not.toContain(INSTALL_COMMAND,);
      },
      name: 'reports the signal that terminated the tool',
    },),
    ...(['standard output', 'standard error',] as const).map(function inheritedPipe(pipe,) {
      return it({
        fn: async () => {
          await using temp = await createTempRoot();
          const command = await writeStandInTool({
            root: temp.root,
            lines: [
              `printf '%s' '${STDERR_MARKER}' >&2`,
              `sleep ${String(HOLD_SECONDS,)} ${pipe === 'standard output' ? '2>/dev/null' : '>/dev/null'} &`,
              'exit 0',
            ],
          },);
          const message = await commandFailureMessage({
            args: STAND_IN_ARGS,
            ceilingMilliseconds: FIXTURE_COMMAND_CEILING_MS,
            command,
            quietMilliseconds: TEST_DEADLINE_MS,
          },);
          expect(message,).toContain(`did not complete within ${String(TEST_DEADLINE_MS,)} ms`,);
          expect(message,).toContain('The tool exited, but its output did not close.',);
          expect(message,).toContain(STDERR_MARKER,);
          expect(message,).not.toContain(INSTALL_COMMAND,);
        },
        name: `reports the deadline after a helper keeps ${pipe} open`,
      },);
    },),
    it({
      fn: async () => {
        await using temp = await createTempRoot();
        const command = await writeStandInTool({
          root: temp.root,
          lines: [
            `printf '%s' '${STDERR_MARKER}' >&2`,
            `exec sleep ${String(HOLD_SECONDS,)}`,
          ],
        },);
        const message = await commandFailureMessage({
          args: STAND_IN_ARGS,
          ceilingMilliseconds: FIXTURE_COMMAND_CEILING_MS,
          command,
          quietMilliseconds: TEST_DEADLINE_MS,
        },);
        expect(message,).toContain(`did not complete within ${String(TEST_DEADLINE_MS,)} ms`,);
        expect(message,).toContain('Check why the tool stopped working.',);
        expect(message,).toContain(STDERR_MARKER,);
        expect(message,).not.toContain(INSTALL_COMMAND,);
      },
      name: 'reports the deadline while the tool is still running',
    },),
    it({
      fn: async () => {
        await using temp = await createTempRoot({ prefix: 'env-local-json-run-command-stop-', },);
        /**
         Marker the direct child writes when it outlives the deadline.
         */
        const toolMarker = join(temp.root, 'tool-survived',);
        /**
         Marker the helper writes when it outlives the deadline.
         */
        const helperMarker = join(temp.root, 'helper-survived',);
        const command = await writeStandInTool({
          root: temp.root,
          lines: [
            `( sleep ${String(SURVIVAL_DELAY_SECONDS,)}; printf '%s' 'helper' > '${helperMarker}' ) &`,
            `sleep ${String(SURVIVAL_DELAY_SECONDS,)}`,
            `printf '%s' 'tool' > '${toolMarker}'`,
            'exit 0',
          ],
        },);
        const message = await commandFailureMessage({
          args: [],
          ceilingMilliseconds: FIXTURE_COMMAND_CEILING_MS,
          command,
          quietMilliseconds: TEST_DEADLINE_MS,
        },);
        expect(message,).toContain(`did not complete within ${String(TEST_DEADLINE_MS,)} ms`,);
        // The window passes long before either writer's own delay ends, so a
        // process the runner left alive writes its marker in the window below.
        await delay(SURVIVAL_CHECK_DELAY_MS,);
        expect(existsSync(toolMarker,),).toBe(false,);
        expect(existsSync(helperMarker,),).toBe(false,);
      },
      name: 'stops the tool and the helper it left when the quiet window passes',
      timeout: CONTROL_TIMEOUT_MS,
    },),
    it({
      fn: async () => {
        const { message, standIn, } = await standInChildFailure({ pipe: 'standard output', },);
        expect(message,).toContain('could not read standard output',);
        // The wait is abandoned, so neither pipe may stay open to a tool whose
        // output no caller will ever see.
        expect(standIn.stdout.destroyed,).toBe(true,);
        expect(standIn.stderr.destroyed,).toBe(true,);
      },
      name: 'destroys both output pipes when it abandons a tool',
    },),
    it({
      fn: async () => {
        /**
         Signals the runner sent and the group each named.
         */
        const signals: { readonly groupId: number; readonly signal: NodeJS.Signals; }[] = [];
        await standInChildFailure({
          pipe: 'standard error',
          signalGroup: function recordSignal({ processGroupId, signal, },) {
            signals.push({
              groupId: processGroupId,
              signal,
            },);
          },
        },);
        expect(signals,).toEqual([{
          groupId: -STAND_IN_GROUP_ID,
          signal: EXPECTED_KILL_SIGNAL,
        },],);
      },
      name: 'signals the tool\'s whole process group when it abandons a tool',
    },),
    it({
      fn: async () => {
        const { message, } = await standInChildFailure({
          pipe: 'standard output',
          signalGroup: function refuseSignal() {
            throw new Error('EPERM from the stand-in signaler',);
          },
        },);
        expect(message,).toContain(`Could not stop the tool's process group ${String(-STAND_IN_GROUP_ID,)}`,);
        expect(message,).toContain('EPERM from the stand-in signaler',);
      },
      name: 'reports a process group it could not stop',
    },),
    ...(['standard output', 'standard error',] as const).map(function failedPipe(pipe,) {
      return it({
        fn: async () => {
          const { message, } = await standInChildFailure({ pipe, },);
          expect(message,).toContain(`could not read ${pipe}`,);
          expect(message,).toContain(STAND_IN_PIPE_FAILURE,);
          expect(message,).not.toContain(INSTALL_COMMAND,);
        },
        name: `reports a failed read of ${pipe}`,
      },);
    },),
    it({
      fn: async () => {
        // The window is a guard against a tool that stopped working, and the
        // figure it replaces failed a call that was working. A shipped window at
        // or below that figure would fail the same call again.
        expect(FIXTURE_COMMAND_QUIET_MS,).toBeGreaterThan(THE_FIGURE_THAT_FAILED_MS,);
        // The ceiling is what ends a tool that keeps printing, so no test waits
        // behind one, and it is the larger of the two bounds a call has.
        expect(FIXTURE_COMMAND_CEILING_MS,).toBeGreaterThan(FIXTURE_COMMAND_QUIET_MS,);
      },
      name: 'holds its window above the figure that failed a working call, with a larger ceiling above it',
    },),
    it({
      fn: async () => {
        await using temp = await createTempRoot();
        /**
         A stand-in that works for longer than the figure that failed and prints
         only when it is done, the way `sops --encrypt` does.
         */
        const command = await writeStandInTool({
          root: temp.root,
          lines: [
            `sleep ${String(SLOW_CALL_SECONDS,)}`,
            `printf '%s' '${STDOUT_MARKER}'`,
          ],
        },);
        // Both arms run at once, so the control costs one slow call and not two.
        const [red, green,] = await Promise.all([
          armResult({
            args: [],
            command,
            quietMilliseconds: THE_FIGURE_THAT_FAILED_MS,
          },),
          armResult({ args: [], command, },),
        ],);
        // Red: the figure that failed cut this working call, and this arm names it
        // so the test proves the cut rather than a fast host.
        expect(red.message,).toContain(`did not complete within ${String(THE_FIGURE_THAT_FAILED_MS,)} ms`,);
        expect(red.stdout,).toBeUndefined();
        // Green: the call really did outlast that figure, and the shipped window
        // waited for the output the tool wrote when it finished.
        expect(green.stdout,).toBe(STDOUT_MARKER,);
        expect(green.message,).toBeUndefined();
        expect(green.elapsed,).toBeGreaterThan(THE_FIGURE_THAT_FAILED_MS,);
      },
      name: 'waits out a working call longer than the figure that failed, where that figure cut it',
      timeout: CONTROL_TIMEOUT_MS,
    },),
    it({
      fn: async () => {
        await using pieces = await createTempRoot();
        await using cut = await createTempRoot();
        /**
         File whose appearance ends a stand-in's pieces, which this test creates once
         it has measured the window pass.
         */
        const piecesStop = join(pieces.root, 'stop-the-pieces',);
        const cutStop = join(cut.root, 'stop-the-cut',);
        /**
         A stand-in whose output arrives in pieces, each after a pause shorter than
         the window it is given, and which keeps printing until the test stops it.
         Its total is then measured by this test, so a loaded host stretches the
         call rather than making it short.
         */
        async function printingPieces({ root, stop, }: { readonly root: string; readonly stop: string; },): Promise<string> {
          return writeStandInTool({
            root,
            lines: [
              `printf '%s' '${STAND_IN_VALUE_HEAD}'`,
              `while [ ! -e '${stop}' ]; do printf '%s' '${STAND_IN_VALUE_TAIL}'; sleep ${String(CHUNK_PAUSE_SECONDS,)}; done`,
              `printf '%s' '${STDOUT_MARKER}'`,
            ],
          },);
        }

        const piecesCommand = await printingPieces({ root: pieces.root, stop: piecesStop, },);
        const cutCommand = await printingPieces({ root: cut.root, stop: cutStop, },);
        /**
         When the two calls started, so this test can say the green one outlived its
         window rather than assume it.
         */
        const startedAt = performance.now();
        const greenCall = armResult({
          args: [],
          command: piecesCommand,
          ceilingMilliseconds: PIECES_CEILING_MS,
          quietMilliseconds: PIECES_WINDOW_MS,
        },);
        // The same stand-in under one wall clock of the same figure: a single
        // deadline is what the fixture had, and it cuts this call.
        const redCall = armResult({
          args: [],
          command: cutCommand,
          ceilingMilliseconds: PIECES_WINDOW_MS,
          quietMilliseconds: PIECES_WINDOW_MS,
        },);
        /* oxlint-disable eslint/no-await-in-loop -- one look at the clock until the window has passed. */
        while ((performance.now() - startedAt) <= PIECES_WINDOW_MS)
          await delay(CHUNK_PAUSE_SECONDS * MILLISECONDS_PER_SECOND,);
        /* oxlint-enable eslint/no-await-in-loop */
        // Written only now, so the green call has provably outlived its window while
        // every pause inside it stayed under it.
        await writeFile(piecesStop, '',);
        const green = await greenCall;
        // The red arm is left printing until its own ceiling ends it, which is what
        // that arm is for; its stop file is written whatever happened, so no stand-in
        // outlives this test.
        const red = await redCall;
        await writeFile(cutStop, '',);
        // Green: every pause was shorter than the window, so the pieces and the end
        // of the call are whole, and the call outlived the window it was given.
        expect(green.stdout?.startsWith(STAND_IN_VALUE_HEAD,),).toBe(true,);
        expect(green.stdout?.endsWith(`${STAND_IN_VALUE_TAIL}${STDOUT_MARKER}`,),).toBe(true,);
        expect(green.stdout?.split(STAND_IN_VALUE_TAIL,).length ?? 0,).toBeGreaterThan(2,);
        expect(green.elapsed,).toBeGreaterThan(PIECES_WINDOW_MS,);
        // Red: one wall clock of that same figure does not wait for the call, which
        // is the failure this wait replaces.
        expect(red.message,).toContain(`did not complete within ${String(PIECES_WINDOW_MS,)} ms`,);
        expect(red.stdout,).toBeUndefined();
      },
      name: 'waits out a call whose output comes in pieces, where one wall clock of the window cuts it',
      timeout: CONTROL_TIMEOUT_MS,
    },),
    it({
      fn: async () => {
        await using temp = await createTempRoot();
        /**
         A stand-in that prints a chunk every twenty-fifth of the window it is given,
         which is a tenth of a second here, without end: every chunk pushes the window
         back, so only the ceiling can end it.
         */
        const command = await writeStandInTool({
          root: temp.root,
          lines: [
            `while :; do sleep ${String(CHUNK_PAUSE_SECONDS,)}; printf '%s' '${STDOUT_MARKER}'; done`,
          ],
        },);
        const result = await armResult({
          args: [],
          command,
          ceilingMilliseconds: CEILING_CONTROL_MS,
          quietMilliseconds: PIECES_WINDOW_MS,
        },);
        // No test waits forever behind a tool that never stops printing.
        expect(result.message,).toContain(`did not complete within ${String(CEILING_CONTROL_MS,)} ms`,);
        expect(result.message,).toContain('ceiling',);
        expect(result.elapsed,).toBeLessThan(CEILING_CONTROL_MS * LOADED_HOST_TIMEOUT_FACTOR,);
      },
      name: 'ends a tool that keeps printing at the ceiling, so no test waits behind it forever',
      timeout: CONTROL_TIMEOUT_MS,
    },),
    ...STATES_AND_WHETHER_THEY_WORK.map(function stateCase([state, works,],) {
      return it({
        fn: async () => {
          // The letter is the whole input, so a state the set does not name reads as
          // a process that is not working.
          expect(showsWorkOfState(state,),).toBe(works,);
        },
        name: `reads the state ${state === '' ? 'of no record' : state} as ${works ? 'a working tool' : 'no sign of work'}`,
      },);
    },),
    it({
      fn: async () => {
        await using temp = await createTempRoot();
        /**
         File the stand-in watches, so the test ends its work after the window has
         passed instead of relying on a shell loop finishing slowly enough.
         */
        const stop = join(temp.root, 'stop-the-work',);
        /**
         A stand-in that works without printing a byte, as `sops` does: it spins
         until the test writes {@link stop}, then prints its output.
         */
        const command = await writeStandInTool({
          root: temp.root,
          lines: [
            `while [ ! -e '${stop}' ]; do :; done`,
            `printf '%s' '${STDOUT_MARKER}'`,
          ],
        },);
        const green = armResult({
          args: [],
          command,
          ceilingMilliseconds: FIXTURE_COMMAND_CEILING_MS,
          quietMilliseconds: TEST_DEADLINE_MS,
        },);
        // One wall clock of the window's own size, which is what the fixture had
        // before this change: it cuts a tool that prints nothing, however hard it
        // works.
        const red = armResult({
          args: [],
          command,
          ceilingMilliseconds: TEST_DEADLINE_MS,
          quietMilliseconds: TEST_DEADLINE_MS,
        },);
        // Longer than the window, so the green call outlives it whatever the host's
        // speed, and then the work ends so the call can keep its output.
        await delay(2 * TEST_DEADLINE_MS,);
        await writeFile(stop, '',);
        const greenResult = await green;
        const redResult = await red;
        // Green: a look found the tool asking for a processor, which kept its window
        // alive past that window, so the call outlived it and kept its output.
        expect(greenResult.stdout,).toBe(STDOUT_MARKER,);
        expect(greenResult.elapsed,).toBeGreaterThan(TEST_DEADLINE_MS,);
        // Red: the same stand-in under a bound that reads only the wall clock loses
        // the call before it prints.
        expect(redResult.message,).toContain(`did not complete within ${String(TEST_DEADLINE_MS,)} ms`,);
        expect(redResult.stdout,).toBeUndefined();
      },
      name: 'waits out a tool that works without printing, where one wall clock of the window cuts it',
      timeout: CONTROL_TIMEOUT_MS,
    },),
    it({
      fn: async () => {
        const tooSmall = await commandFailureMessage({
          args: [],
          command: STAND_IN_TOOL_NAME,
          quietMilliseconds: 0,
        },);
        expect(tooSmall,).toContain('has an invalid quietMilliseconds (0 ms)',);
        const noCeiling = await commandFailureMessage({
          args: [],
          ceilingMilliseconds: 0,
          command: STAND_IN_TOOL_NAME,
        },);
        expect(noCeiling,).toContain('has an invalid ceilingMilliseconds (0 ms)',);
      },
      name: 'rejects an invalid quiet window or ceiling before starting a tool',
    },),
  ],
  name: 'the fixture command runner',
},);
