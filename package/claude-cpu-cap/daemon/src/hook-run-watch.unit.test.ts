import {
  mkdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  HOOK_RUN_QUIET_INTERVALS,
} from './constants.ts';
import { resolveSessionLimits, } from './paths.ts';
import {
  INITIAL_SESSION_WATCH,
  watchSessionsAndMemory,
} from './session-watch.ts';
import {
  makeHost,
  notificationRecorder,
  recordingEnding,
  recordingLogger,
  TOOL_CGROUP_LEAF,
  writeMeminfo,
  writeProcess,
  writeProcessProgress,
  writeUptime,
} from './test-fixture.ts';
import type {
  HookRunEnding,
  HookRunEndingMode,
  NotifyDesktop,
  Paths,
  SessionWatchState,
  SignalDelivery,
} from './types.ts';

//region The fixture host these controls read

/**
 Seconds since boot the fixture host reports; every start tick below is read against it.
 */
const UPTIME_SECONDS = 1_000_000;

/**
 Milliseconds between two passes of a control: injected, so that no control waits out the watcher's real interval and
 nothing here sleeps.
 */
const TEST_INTERVAL_MS = 20;

/**
 kB in one MiB, for writing a process's resident memory from MiB.
 */
const KIB_PER_MIB = 1_024;

/**
 Total memory the fixture host reports in kB: 64 GiB, below the memory limit so the host's memory never alerts.
 */
const MEM_TOTAL_KB = 67_108_864;

/**
 `MemAvailable` the fixture host reports in kB: three quarters of it, so an ordinary fixture host is 25 percent taken.
 */
const MEM_AVAILABLE_KB = 50_331_648;

/**
 cgroup leaf of the processes a session's tool commands run in.
 */
const SESSION_CGROUP_LEAF = 'app-io.unfinished_works.odyssey@session.service';

/**
 Bytes one interval of the control "a run that moves one byte" moves.
 */
const ONE_BYTE = 1;

/**
 Bytes a working child moves in one interval, which is far more than the test looks at.
 */
const WORKING_CHILD_BYTES = 4_096;

/**
 How long ago a process started, in clock ticks before the fixture's uptime.
 */
function startTicksAgo(seconds: number,): number {
  return (UPTIME_SECONDS - seconds) * 100;
}

/**
 Process id and start ticks of the session every control plants its children under.
 */
const SESSION = {
  pid: 4_000,
  startTicks: startTicksAgo(600,),
} as const;

/**
 The hook run under that session: a direct child that leads a POSIX session of its own, has no controlling terminal and
 stands outside the tool cgroup, which is what the watcher's test judges a hook run.
 */
const RUN = {
  pid: 4_010,
  startTicks: startTicksAgo(5,),
} as const;

/**
 The runs's own child: the `sh -c` a command hook's string is handed to.
 */
const RUN_CHILD = {
  pid: 4_011,
  startTicks: startTicksAgo(5,),
} as const;

/**
 That child's child: the program the hook command names.
 */
const RUN_GRANDCHILD = {
  pid: 4_012,
  startTicks: startTicksAgo(4,),
} as const;

/**
 One fixture host a control reads passes against.
 */
type Fixture = Readonly<{
  /**
   Root of the disposable host, which removes itself when the control's scope ends.
   */
  root: string;
  /**
   Paths the pass reads.
   */
  paths: Paths;
  /**
   Logger the pass writes its lines to.
   */
  l: ReturnType<typeof recordingLogger>;
  /**
   Notifications the pass sent.
   */
  sent: Readonly<{ title: string; body: string }>[];
  /**
   Channel to hand the pass.
   */
  notify: NotifyDesktop;
  /**
   Removes the disposable host.
   */
  [Symbol.asyncDispose]: () => Promise<void>;
}>;

/**
 Builds a disposable host whose memory is 25 percent taken.

 @returns the host, its logger and the channel that records notifications
 */
async function makeFixture(): Promise<Fixture> {
  const host = await makeHost({ threads: '0', cpuPressure: 0, },);
  const { root, paths, } = host;
  await writeUptime({
    root,
    seconds: UPTIME_SECONDS,
  },);
  await writeMeminfo({
    root,
    totalKb: MEM_TOTAL_KB,
    availableKb: MEM_AVAILABLE_KB,
  },);
  const recorder = notificationRecorder();
  return {
    root,
    paths,
    l: recordingLogger(),
    sent: recorder.sent,
    notify: recorder.notify,
    [Symbol.asyncDispose]: async function removeHostFixture(): Promise<void> {
      await host[Symbol.asyncDispose]();
    },
  };
}

/**
 Writes the session every control reads.

 @param root - root of the fixture host
 */
async function writeSession({ root, }: Readonly<{ root: string }>,): Promise<void> {
  await writeProcess({
    root,
    pid: SESSION.pid,
    comm: 'claude',
    parentPid: 1,
    startTicks: SESSION.startTicks,
    residentKb: 512_000,
    cgroupLeaf: SESSION_CGROUP_LEAF,
  },);
}

/**
 Writes the hook run under the session, and the descendants the control asks for.

 A run with no descendant is the shape of a hook whose own program does the work; a run with both descendants is the shape of
 a shell hook command, where the shell waits for the program the command names.

 @param root - root of the fixture host
 @param bytes - what the run's own `io` file reports, the bytes it has read
 @param cpuTicks - what the run's `stat` line reports as the processor time it has used
 @param descendants - whether to write the run's child and that child's child
 */
async function writeRun({
  root,
  bytes = 0,
  cpuTicks = 0,
  descendants = true,
}: Readonly<{
  root: string;
  bytes?: number;
  cpuTicks?: number;
  descendants?: boolean;
}>,): Promise<void> {
  await writeProcess({
    root,
    pid: RUN.pid,
    comm: 'node',
    parentPid: SESSION.pid,
    startTicks: RUN.startTicks,
    residentKb: 30 * KIB_PER_MIB,
    cgroupLeaf: SESSION_CGROUP_LEAF,
    leadsOwnSession: true,
    bytes,
    cpuTicks,
  },);
  if (!descendants) return;
  await writeProcess({
    root,
    pid: RUN_CHILD.pid,
    comm: 'sh',
    parentPid: RUN.pid,
    startTicks: RUN_CHILD.startTicks,
    residentKb: 2 * KIB_PER_MIB,
    cgroupLeaf: SESSION_CGROUP_LEAF,
    leadsOwnSession: true,
  },);
  await writeProcess({
    root,
    pid: RUN_GRANDCHILD.pid,
    comm: 'sleep',
    parentPid: RUN_CHILD.pid,
    startTicks: RUN_GRANDCHILD.startTicks,
    residentKb: KIB_PER_MIB,
    cgroupLeaf: SESSION_CGROUP_LEAF,
    leadsOwnSession: true,
  },);
}

/**
 Writes the claim a deciding hook run leaves for the watcher.

 @param fixture - the disposable host
 
 @param deadlineMs - the bound the run's claim names
 
 @param pid - process id the claim names
 
 @param startTicks - start time the claim names
 */
async function writeClaim({
  fixture,
  deadlineMs,
  pid = RUN.pid,
  startTicks = RUN.startTicks,
}: Readonly<{
  fixture: Fixture;
  deadlineMs: number;
  pid?: number;
  startTicks?: number;
}>,): Promise<void> {
  await mkdir(
    fixture.paths.hookClaimsDir,
    { recursive: true, },
  );
  await writeFile(
    join(
      fixture.paths.hookClaimsDir,
      `${String(pid,)}.json`,
    ),
    JSON.stringify({
      pid,
      startTicks,
      deadlineMs,
    },),
  );
}

/**
 Builds the ending a control hands a pass: one that records every signal instead of sending one, so no control signals any
 process on this machine.

 @param mode - whether the pass would end a run or reports that it would

 @returns the ending, and the signals it recorded in order
 */
function endingIn(mode: HookRunEndingMode,): HookRunEnding & { sent: string[] } {
  return recordingEnding({
    mode,
    intervalMs: TEST_INTERVAL_MS,
  },);
}

/**
 Runs one pass of the session watch against the fixture, as the watcher runs it every interval.

 @param fixture - the disposable host
 @param state - the state the previous pass left
 @param ending - the ending the pass hands its hook-run watch

 @returns the state this pass left
 */
async function runPass({
  fixture,
  state,
  ending,
}: Readonly<{
  fixture: Fixture;
  state: SessionWatchState;
  ending: HookRunEnding;
}>,): Promise<SessionWatchState> {
  return watchSessionsAndMemory({
    state,
    paths: fixture.paths,
    limits: resolveSessionLimits({},),
    ending,
    l: fixture.l,
    notify: fixture.notify,
    now: 0,
  },);
}

/**
 Runs several passes in a row and answers the state after the last.

 @param fixture - the disposable host
 @param state - the state to start from
 @param ending - the ending each pass hands its hook-run watch
 @param passes - how many passes to run

 @returns the state after the last pass
 */
async function runPasses({
  fixture,
  state = INITIAL_SESSION_WATCH,
  ending,
  passes,
}: Readonly<{
  fixture: Fixture;
  state?: SessionWatchState;
  ending: HookRunEnding;
  passes: number;
}>,): Promise<SessionWatchState> {
  return Array.from(
    { length: passes, },
    function passNumber(_unused, index,): number {
      return index;
    },
  )
    .reduce(async function next(previous: Promise<SessionWatchState>,): Promise<SessionWatchState> {
      return runPass({
        fixture,
        state: await previous,
        ending,
      },);
    }, Promise.resolve(state,),);
}

/**
 Runs one pass per change of the fixture, each change made just before its pass, and answers the state after the last.

 This is a fold rather than a loop with a reassigned variable, so every reading of the state is the one the pass before it
 returned.

 @param fixture - the disposable host
 
 @param state - the state the first change's pass starts from
 
 @param ending - the ending each pass hands its hook-run watch
 
 @param changes - what to change in the fixture before each pass; one pass runs per change

 @returns the state after the last pass

 @example
 ```ts
 await changedPasses({ fixture, state, ending, changes: [moveOneByte,], },);
 ```
 */
async function changedPasses({
  fixture,
  state,
  ending,
  changes,
}: Readonly<{
  fixture: Fixture;
  state: SessionWatchState;
  ending: HookRunEnding;
  changes: readonly (() => Promise<void>)[];
}>,): Promise<SessionWatchState> {
  return changes.reduce(async function next(
    previous: Promise<SessionWatchState>,
    change: () => Promise<void>,
  ): Promise<SessionWatchState> {
    /**
     The state the pass before this one left.
     */
    const current = await previous;
    await change();
    return runPass({
      fixture,
      state: current,
      ending,
    },);
  }, Promise.resolve(state,),);
}

/**
 Every line a pass logged about ending a hook run, whichever level it went to.

 @param fixture - the fixture whose logger to read

 @returns the lines, in the order they were logged
 */
function endingLines(fixture: Fixture,): readonly string[] {
  return [...fixture.l.messages.info, ...fixture.l.messages.warn, ...fixture.l.messages.error,]
    .filter(function isEndingLine(line,): boolean {
      return line.includes('HOOK-RUN-',);
    },);
}

//endregion The fixture host these controls read

await describe({
  name: 'hook-run-watch',
  children: [
    //region The third control: a run that makes no progress is ended, with its descendants

    it({
      name: 'a planted hook run that only sleeps is ended after two intervals, its descendants with it, and one line names the session, the process and why',
      fn: async function sleepingRunIsEnded() {
        await using fixture = await makeFixture();
        await writeSession({ root: fixture.root, },);
        await writeRun({ root: fixture.root, },);
        /**
         The ending every pass hands the session watch, in the mode that ends.
         */
        const ending = endingIn('end',);
        await runPasses({
          fixture,
          ending,
          passes: HOOK_RUN_QUIET_INTERVALS + 1,
        },);
        // The run and both of its descendants: the run is judged, its descendants are ended with it.
        expect(ending.sent,).toEqual([`SIGTERM ${String(RUN.pid,)}`, `SIGTERM ${String(RUN_CHILD.pid,)}`, `SIGTERM ${String(RUN_GRANDCHILD.pid,)}`,],);
        expect(fixture.l.messages.warn,).toHaveLength(1,);
        /**
         The one line the pass wrote about it.
         */
        const [line] = fixture.l.messages.warn;
        expect(line,).toContain('HOOK-RUN-ENDED',);
        expect(line,).toContain(`session ${String(SESSION.pid,)}`,);
        expect(line,).toContain(`run ${String(RUN.pid,)} (node)`,);
        expect(line,).toContain(`no progress for ${String(HOOK_RUN_QUIET_INTERVALS,)} intervals of ${String(TEST_INTERVAL_MS,)} ms`,);
        expect(line,).toContain(`sent SIGTERM to 3 processes: ${String(RUN.pid,)} (node), ${String(RUN_CHILD.pid,)} (sh), ${String(RUN_GRANDCHILD.pid,)} (sleep)`,);
        expect(line,).not.toContain('unjudged',);
      },
    },),
    it({
      name: 'a deciding run is not ended while its own bound stands, and past that bound it is ended with a line saying a call went through unjudged',
      fn: async function decidingRunIsHeldUntilItsBound() {
        await using fixture = await makeFixture();
        await writeSession({ root: fixture.root, },);
        await writeRun({ root: fixture.root, },);
        /**
         The bound the run's claim names, above the run's age at the fixture's uptime.
         */
        const deadlineMs = 45_000;
        await writeClaim({
          fixture,
          deadlineMs,
        },);
        /**
         The ending every pass hands the session watch, in the mode that ends.
         */
        const ending = endingIn('end',);
        /**
         The state after the passes that judged the run still inside its bound.
         */
        const held = await runPasses({
          fixture,
          ending,
          passes: HOOK_RUN_QUIET_INTERVALS + 1,
        },);
        expect(ending.sent,).toEqual([],);
        expect(endingLines(fixture,),).toEqual([],);
        // Move the fixture's uptime past the run's bound and one more watcher interval.
        await writeUptime({
          root: fixture.root,
          seconds: UPTIME_SECONDS + 60,
        },);
        /**
         The state after the pass that read the run past its bound.
         */
        const pastBound = await runPass({
          fixture,
          state: held,
          ending,
        },);
        expect(ending.sent,).toEqual([`SIGTERM ${String(RUN.pid,)}`, `SIGTERM ${String(RUN_CHILD.pid,)}`, `SIGTERM ${String(RUN_GRANDCHILD.pid,)}`,],);
        expect(fixture.l.messages.warn,).toHaveLength(1,);
        expect(fixture.l.messages.warn[0],).toContain(`the run stood past its own ${String(deadlineMs,)} ms bound, so a call went through unjudged by it`,);
        await runPass({
          fixture,
          state: pastBound,
          ending,
        },);
        expect(fixture.l.messages.warn[1],).toContain('HOOK-RUN-KILLED',);
        expect(fixture.l.messages.warn[1],).toContain('a call went through unjudged by it',);
      },
    },),
    it({
      name: 'in the report mode a deciding run past its bound is named as one a call would go through unjudged by',
      fn: async function reportModeDecidingPastBound() {
        await using fixture = await makeFixture();
        await writeSession({ root: fixture.root, },);
        await writeRun({ root: fixture.root, },);
        /**
         The bound the run's claim names, below the run's age at the fixture's uptime.
         */
        const deadlineMs = 45_000;
        await writeClaim({
          fixture,
          deadlineMs,
        },);
        await writeUptime({
          root: fixture.root,
          seconds: UPTIME_SECONDS + 60,
        },);
        /**
         The ending every pass hands the session watch, in the mode that only reports.
         */
        const ending = endingIn('report',);
        await runPasses({
          fixture,
          ending,
          passes: HOOK_RUN_QUIET_INTERVALS + 1,
        },);
        expect(ending.sent,).toEqual([],);
        expect(fixture.l.messages.info,).toHaveLength(1,);
        expect(fixture.l.messages.info[0],).toContain('HOOK-RUN-WOULD-END',);
        expect(fixture.l.messages.info[0],).toContain('a call would go through unjudged by it',);
      },
    },),
    it({
      name: 'one interval of no movement is not enough: the run is left alone until the second',
      fn: async function oneQuietIntervalIsNotEnough() {
        await using fixture = await makeFixture();
        await writeSession({ root: fixture.root, },);
        await writeRun({ root: fixture.root, },);
        /**
         The ending every pass hands the session watch, in the mode that ends.
         */
        const ending = endingIn('end',);
        await runPasses({
          fixture,
          ending,
          passes: HOOK_RUN_QUIET_INTERVALS,
        },);
        expect(ending.sent,).toEqual([],);
        expect(endingLines(fixture,),).toEqual([],);
      },
    },),
    it({
      name: 'in the report mode the same run is named as one the watcher would end, and nothing is signalled',
      fn: async function reportModeNamesAndSignalsNothing() {
        await using fixture = await makeFixture();
        await writeSession({ root: fixture.root, },);
        await writeRun({ root: fixture.root, },);
        /**
         The ending every pass hands the session watch, in the mode that only reports.
         */
        const ending = endingIn('report',);
        await runPasses({
          fixture,
          ending,
          passes: HOOK_RUN_QUIET_INTERVALS + 1,
        },);
        expect(ending.sent,).toEqual([],);
        expect(fixture.l.messages.info,).toHaveLength(1,);
        expect(fixture.l.messages.info[0],).toContain('HOOK-RUN-WOULD-END',);
        expect(fixture.l.messages.info[0],).toContain(`session ${String(SESSION.pid,)} run ${String(RUN.pid,)} (node)`,);
        expect(fixture.l.messages.info[0],).toContain('would send SIGTERM to 3 processes',);
      },
    },),
    it({
      name: 'the pass after the end signal sends the signal that cannot be refused to every member that is still the same process',
      fn: async function nextPassCannotBeRefused() {
        await using fixture = await makeFixture();
        await writeSession({ root: fixture.root, },);
        await writeRun({ root: fixture.root, },);
        /**
         The ending every pass hands the session watch, in the mode that ends.
         */
        const ending = endingIn('end',);
        await runPasses({
          fixture,
          ending,
          passes: HOOK_RUN_QUIET_INTERVALS + 2,
        },);
        expect(ending.sent,).toEqual([
          `SIGTERM ${String(RUN.pid,)}`,
          `SIGTERM ${String(RUN_CHILD.pid,)}`,
          `SIGTERM ${String(RUN_GRANDCHILD.pid,)}`,
          `SIGKILL ${String(RUN.pid,)}`,
          `SIGKILL ${String(RUN_CHILD.pid,)}`,
          `SIGKILL ${String(RUN_GRANDCHILD.pid,)}`,
        ],);
        expect(fixture.l.messages.warn,).toHaveLength(2,);
        expect(fixture.l.messages.warn[1],).toContain('HOOK-RUN-KILLED',);
        expect(fixture.l.messages.warn[1],).toContain('still the same process one interval after SIGTERM',);
        expect(fixture.l.messages.warn[1],).toContain('sent SIGKILL to 3 processes',);
      },
    },),
    it({
      name: 'the report mode names the kill it would send and signals nothing, once',
      fn: async function reportModeNamesTheKill() {
        await using fixture = await makeFixture();
        await writeSession({ root: fixture.root, },);
        await writeRun({ root: fixture.root, },);
        /**
         The ending every pass hands the session watch, in the mode that only reports.
         */
        const ending = endingIn('report',);
        await runPasses({
          fixture,
          ending,
          passes: HOOK_RUN_QUIET_INTERVALS + 4,
        },);
        expect(ending.sent,).toEqual([],);
        expect(fixture.l.messages.info,).toHaveLength(2,);
        expect(fixture.l.messages.info[1],).toContain('HOOK-RUN-WOULD-KILL',);
        expect(fixture.l.messages.info[1],).toContain('would send SIGKILL to 3 processes',);
      },
    },),

    //endregion The third control: a run that makes no progress is ended, with its descendants

    //region Controls that must never be ended

    it({
      name: 'a run that moves one byte in each interval is never ended',
      fn: async function oneByteIsProgress() {
        await using fixture = await makeFixture();
        await writeSession({ root: fixture.root, },);
        await writeRun({ root: fixture.root, },);
        /**
         The ending every pass hands the session watch, in the mode that ends.
         */
        const ending = endingIn('end',);
        /**
         The state after the pass that read the baseline.
         */
        const baseline = await runPasses({
          fixture,
          ending,
          passes: 1,
        },);
        await changedPasses({
          fixture,
          state: baseline,
          ending,
          changes: Array.from(
            { length: HOOK_RUN_QUIET_INTERVALS + 2, },
            function byteNumber(_unused, pass,): () => Promise<void> {
              return async function moveOneByte(): Promise<void> {
                await writeProcessProgress({
                  root: fixture.root,
                  pid: RUN.pid,
                  bytes: (pass + 1) * ONE_BYTE,
                  cpuTicks: 0,
                },);
              };
            },
          ),
        },);
        expect(ending.sent,).toEqual([],);
        expect(endingLines(fixture,),).toEqual([],);
      },
    },),
    it({
      name: 'a run whose own counters stand still while a child of it works is never ended',
      fn: async function aWorkingChildIsProgress() {
        await using fixture = await makeFixture();
        await writeSession({ root: fixture.root, },);
        await writeRun({ root: fixture.root, },);
        /**
         The ending every pass hands the session watch, in the mode that ends.
         */
        const ending = endingIn('end',);
        /**
         The state after the pass that read the baseline.
         */
        const baseline = await runPasses({
          fixture,
          ending,
          passes: 1,
        },);
        await changedPasses({
          fixture,
          state: baseline,
          ending,
          changes: Array.from(
            { length: HOOK_RUN_QUIET_INTERVALS + 2, },
            function workNumber(_unused, pass,): () => Promise<void> {
              // Only the grandchild moves, which is what a hook waiting for the program it named looks like.
              return async function work(): Promise<void> {
                await writeProcessProgress({
                  root: fixture.root,
                  pid: RUN_GRANDCHILD.pid,
                  bytes: (pass + 1) * WORKING_CHILD_BYTES,
                  cpuTicks: pass + 1,
                },);
              };
            },
          ),
        },);
        expect(ending.sent,).toEqual([],);
        expect(endingLines(fixture,),).toEqual([],);
      },
    },),
    it({
      name: 'a run that stands still for one interval and then works is not ended',
      fn: async function oneStillIntervalThenWork() {
        await using fixture = await makeFixture();
        await writeSession({ root: fixture.root, },);
        await writeRun({ root: fixture.root, },);
        /**
         The ending every pass hands the session watch, in the mode that ends.
         */
        const ending = endingIn('end',);
        /**
         The state after the pass that read the baseline.
         */
        const baseline = await runPasses({
          fixture,
          ending,
          passes: 1,
        },);
        // One interval in which nothing moved, which is one of the two the test needs, then one that moves a byte.
        await changedPasses({
          fixture,
          state: baseline,
          ending,
          changes: [
            async function changeNothing(): Promise<void> {
              await Promise.resolve();
            },
            async function work(): Promise<void> {
              await writeProcessProgress({
                root: fixture.root,
                pid: RUN.pid,
                bytes: WORKING_CHILD_BYTES,
                cpuTicks: 0,
              },);
            },
          ],
        },);
        expect(ending.sent,).toEqual([],);
        expect(endingLines(fixture,),).toEqual([],);
      },
    },),
    it({
      name: 'a child of a session that is no hook run, however still it stands, is never ended',
      fn: async function notAHookRunIsNeverEnded() {
        await using fixture = await makeFixture();
        await writeSession({ root: fixture.root, },);
        // A standing server: it inherits the session's own POSIX session.
        await writeProcess({
          root: fixture.root,
          pid: 4_020,
          comm: 'node-MainThread',
          parentPid: SESSION.pid,
          startTicks: startTicksAgo(590,),
          residentKb: 50 * KIB_PER_MIB,
          cgroupLeaf: SESSION_CGROUP_LEAF,
        },);
        // A program that leads a session of its own but holds a controlling terminal.
        await writeProcess({
          root: fixture.root,
          pid: 4_021,
          comm: 'node',
          parentPid: SESSION.pid,
          startTicks: startTicksAgo(500,),
          residentKb: 40 * KIB_PER_MIB,
          cgroupLeaf: SESSION_CGROUP_LEAF,
          leadsOwnSession: true,
          controllingTerminal: 34_816,
        },);
        // A tool command: it leads a session of its own and runs inside the tool cgroup Claude Code caps.
        await writeProcess({
          root: fixture.root,
          pid: 4_022,
          comm: 'bash',
          parentPid: SESSION.pid,
          startTicks: startTicksAgo(60,),
          residentKb: 4 * KIB_PER_MIB,
          cgroupLeaf: TOOL_CGROUP_LEAF,
          leadsOwnSession: true,
        });
        /**
         The ending every pass hands the session watch, in the mode that ends.
         */
        const ending = endingIn('end',);
        await runPasses({
          fixture,
          ending,
          passes: HOOK_RUN_QUIET_INTERVALS + 3,
        },);
        expect(ending.sent,).toEqual([],);
        expect(endingLines(fixture,),).toEqual([],);
      },
    },),
    it({
      name: 'a run whose counters cannot be read is not ended, and is reported as one the watcher cannot tell',
      fn: async function unreadableCountersAreNotEnded() {
        await using fixture = await makeFixture();
        await writeSession({ root: fixture.root, },);
        await writeRun({ root: fixture.root, },);
        // A directory where the run's `io` file belongs: the read fails for a reason other than the run having ended.
        await rm(join(
          fixture.root,
          'proc',
          String(RUN.pid,),
          'io',
        ),);
        await mkdir(join(
          fixture.root,
          'proc',
          String(RUN.pid,),
          'io',
        ),);
        /**
         The ending every pass hands the session watch, in the mode that ends.
         */
        const ending = endingIn('end',);
        await runPasses({
          fixture,
          ending,
          passes: HOOK_RUN_QUIET_INTERVALS + 3,
        },);
        expect(ending.sent,).toEqual([],);
        expect(endingLines(fixture,),).toHaveLength(1,);
        expect(endingLines(fixture,)[0],).toContain('HOOK-RUN-CANNOT-TELL',);
        expect(endingLines(fixture,)[0],).toContain(`run ${String(RUN.pid,)} (node)`,);
        expect(endingLines(fixture,)[0],).toContain('is not ended',);
      },
    },),
    it({
      name: 'a member whose process number was given to another process between the judgement and the signal is not signalled',
      fn: async function reusedProcessNumberIsNotSignalled() {
        await using fixture = await makeFixture();
        await writeSession({ root: fixture.root, },);
        await writeRun({ root: fixture.root, },);
        /**
         The ending every pass hands the session watch, in the mode that ends.
         */
        const ending = endingIn('end',);
        /**
         The state after the pass that sent the end signal.
         */
        const ended = await runPasses({
          fixture,
          ending,
          passes: HOOK_RUN_QUIET_INTERVALS + 1,
        },);
        expect(ending.sent,).toHaveLength(3,);
        // The grandchild's number is given to another process: same pid, another start time, the kernel's own marker of it.
        await writeProcess({
          root: fixture.root,
          pid: RUN_GRANDCHILD.pid,
          comm: 'bash',
          parentPid: 1,
          startTicks: startTicksAgo(0,),
          residentKb: KIB_PER_MIB,
          cgroupLeaf: SESSION_CGROUP_LEAF,
          leadsOwnSession: true,
        },);
        await runPass({
          fixture,
          state: ended,
          ending,
        },);
        expect(ending.sent,).toEqual([`SIGTERM ${String(RUN.pid,)}`, `SIGTERM ${String(RUN_CHILD.pid,)}`, `SIGTERM ${String(RUN_GRANDCHILD.pid,)}`, `SIGKILL ${String(RUN.pid,)}`, `SIGKILL ${String(RUN_CHILD.pid,)}`,],);
        expect(fixture.l.messages.warn[1],).toContain(`sent SIGKILL to 2 processes: ${String(RUN.pid,)} (node), ${String(RUN_CHILD.pid,)} (sh)`,);
      },
    },),
    it({
      name: 'a run that ended between two passes is not signalled and leaves no record behind',
      fn: async function endedRunIsLeftAlone() {
        await using fixture = await makeFixture();
        await writeSession({ root: fixture.root, },);
        await writeRun({ root: fixture.root, },);
        /**
         The ending every pass hands the session watch, in the mode that ends.
         */
        const ending = endingIn('end',);
        /**
         The state after the pass that sent the end signal.
         */
        const ended = await runPasses({
          fixture,
          ending,
          passes: HOOK_RUN_QUIET_INTERVALS + 1,
        },);
        // The whole run is gone, its descendants with it, which is what a run whose end signal was taken looks like.
        await rm(join(
          fixture.root,
          'proc',
          String(RUN.pid,),
        ), {
          recursive: true,
        },);
        await rm(join(
          fixture.root,
          'proc',
          String(RUN_CHILD.pid,),
        ), {
          recursive: true,
        },);
        await rm(join(
          fixture.root,
          'proc',
          String(RUN_GRANDCHILD.pid,),
        ), {
          recursive: true,
        },);
        /**
         The state the pass after that left.
         */
        await runPass({
          fixture,
          state: ended,
          ending,
        },);
        // The run is gone, so this pass has nothing to keep of it and nothing more to say about it.
        expect(ending.sent,).toHaveLength(3,);
        expect(fixture.l.messages.warn,).toHaveLength(1,);
        expect(endingLines(fixture,),).toHaveLength(1,);
      },
    },),

    //endregion Controls that must never be ended

    //region Controls for the two shapes that would leave a process running or overclaim a signal

    it({
      name: 'a member that outlives the run its own process is still sent the signal that cannot be refused',
      fn: async function aSurvivingMemberIsStillKilled() {
        await using fixture = await makeFixture();
        await writeSession({ root: fixture.root, },);
        await writeRun({ root: fixture.root, },);
        /**
         The ending every pass hands the session watch, in the mode that ends.
         */
        const ending = endingIn('end',);
        /**
         The state after the pass that judged the run and sent the end signal.
         */
        const stopped = await runPasses({
          fixture,
          ending,
          passes: HOOK_RUN_QUIET_INTERVALS + 1,
        },);
        expect(ending.sent,).toHaveLength(3,);
        // The run's own process and its `sh` are gone; the program the run named goes on sleeping, now a child of init.
        await rm(join(
          fixture.root,
          'proc',
          String(RUN.pid,),
        ), {
          recursive: true,
        },);
        await rm(join(
          fixture.root,
          'proc',
          String(RUN_CHILD.pid,),
        ), {
          recursive: true,
        },);
        await writeProcess({
          root: fixture.root,
          pid: RUN_GRANDCHILD.pid,
          comm: 'sleep',
          parentPid: 1,
          startTicks: RUN_GRANDCHILD.startTicks,
          residentKb: KIB_PER_MIB,
          cgroupLeaf: SESSION_CGROUP_LEAF,
          leadsOwnSession: true,
        },);
        await runPass({
          fixture,
          state: stopped,
          ending,
        },);
        // No session judges a run any more, and the member that stood through SIGTERM is still sent the one that cannot be.
        expect(ending.sent,).toEqual([
          `SIGTERM ${String(RUN.pid,)}`,
          `SIGTERM ${String(RUN_CHILD.pid,)}`,
          `SIGTERM ${String(RUN_GRANDCHILD.pid,)}`,
          `SIGKILL ${String(RUN_GRANDCHILD.pid,)}`,
        ],);
        expect(fixture.l.messages.warn[1],).toContain(`sent SIGKILL to 1 process: ${String(RUN_GRANDCHILD.pid,)} (sleep)`,);
      },
    },),
    it({
      name: 'a signal the kernel refused is named as refused, never counted as sent',
      fn: async function aRefusedSignalIsNamed() {
        await using fixture = await makeFixture();
        await writeSession({ root: fixture.root, },);
        await writeRun({ root: fixture.root, },);
        /**
         The ending of a control whose kernel refuses every signal, as one refused for a reason other than a process that is
         gone: `EPERM` is what a process the account may not signal answers.
         */
        const refusing: HookRunEnding & { sent: string[] } = {
          mode: 'end',
          intervalMs: TEST_INTERVAL_MS,
          sent: [],
          send: function refuse(request,): SignalDelivery {
            refusing.sent.push(`${request.signal} ${String(request.pid,)}`,);
            return {
              state: 'refused',
              reason: 'EPERM: operation not permitted',
            };
          },
        };
        await runPasses({
          fixture,
          ending: refusing,
          passes: HOOK_RUN_QUIET_INTERVALS + 1,
        },);
        expect(refusing.sent,).toHaveLength(3,);
        expect(fixture.l.messages.warn,).toHaveLength(1,);
        expect(fixture.l.messages.warn[0],).toContain('sent SIGTERM to 0 processes:',);
        expect(fixture.l.messages.warn[0],).toContain('refused for 4010 (node) (EPERM: operation not permitted)',);
      },
    },),

    //endregion Controls for the two shapes that would leave a process running or overclaim a signal
  ],
},);
