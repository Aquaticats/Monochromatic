import { rm, } from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  BAD_AFTER_SAMPLES,
  CLEAR_AFTER_SAMPLES,
  CLOCK_TICKS_PER_SECOND,
  INTERVAL_MS,
  resolveSessionLimits,
  MEMORY_TAKEN_METRIC,
  INITIAL_SESSION_WATCH,
  HOST_MEMORY_CHANNEL,
  SESSION_LIMITS_CHANNEL,
  watchSessionsAndMemory,
  type NotifyDesktop,
  type Paths,
  type SessionLimits,
  type SessionWatchState,
} from '../dist/final/node/index.mjs';

import {
  FIXTURE_CONTROLLING_TERMINAL,
  makeHost,
  notificationRecorder,
  recordingEnding,
  recordingLogger,
  TOOL_CGROUP_LEAF,
  writeMeminfo,
  writeProcess,
  writeUptime,
} from './test-fixture.ts';

//region The fixture host these controls read

/**
 Seconds since boot the fixture host reports; every start tick below is read against it.
 */
const UPTIME_SECONDS = 1_000_000;

/**
 kB in one MiB, for writing a process's resident memory from MiB.
 */
const KIB_PER_MIB = 1_024;

/**
 Total memory the fixture host reports in kB: 64 GiB, the host this was measured on rounded.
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
 Process id and start ticks of a session that runs an ordinary amount of work.
 */
const ORDINARY_SESSION = {
  pid: 1_000,
  startTicks: 99_000_000,
} as const;

/**
 Process id and start ticks of a session that holds a pile of hook runs.
 */
const PILE_SESSION = {
  pid: 2_000,
  startTicks: 99_000_000,
} as const;

/**
 How long ago one process started, in clock ticks before the fixture's uptime.
 */
function startTicksAgo(seconds: number,): number {
  return (UPTIME_SECONDS - seconds) * 100;
}

/**
 How long the session of the recorded false positive has stood, in seconds: ten thousand, so a child that starts well after it
 is still far older than the hook-run limit.
 */
const LATE_SERVER_SESSION_AGE_SECONDS = 10_000;

/**
 Seconds after its own session a child starts in the control of the recorded false positive: the language server that starts
 late and sits idle, which the age test took for a hook run.
 */
const LATE_SERVER_SECONDS_AFTER_SESSION = 120;

/**
 How long the session of a fresh hook run has stood, in seconds: shorter than the hook-run limit, so a child of its own that
 starts right after it can still be below that limit.
 */
const FRESH_SESSION_AGE_SECONDS = 20;

/**
 Seconds after its own session Claude Code starts a command hook in the control below, which is far below the 60 seconds the
 replaced age test waited for.
 */
const HOOK_SPAWNED_SECONDS_AFTER_SESSION = 2;

/**
 Process id and start ticks of a session that has just started, with one fresh hook run under it.
 */
const FRESH_SESSION = {
  pid: 4_000,
  startTicks: startTicksAgo(FRESH_SESSION_AGE_SECONDS,),
} as const;

/**
 Writes a session with the two standing servers and the one tool command of an ordinary session and no hook run at all, the
 shape measured on this host.

 @param root - root of the fixture host
 @param session - process id and start ticks of the session to write them under
 */
async function writeSessionWithoutAHookRun({
  root,
  session,
}: Readonly<{
  root: string;
  session: Readonly<{ pid: number; startTicks: number }>;
}>,): Promise<void> {
  await writeProcess({
    root,
    pid: session.pid,
    comm: 'claude',
    parentPid: 1,
    startTicks: session.startTicks,
    residentKb: 512_000,
    cgroupLeaf: SESSION_CGROUP_LEAF,
  },);
  // The two standing servers appear within 3 s of the session and live as long as it does.
  await Promise.all([1, 2,].map(function writeServer(offset,): Promise<void> {
    return writeProcess({
      root,
      pid: session.pid + offset,
      comm: 'node-MainThread',
      parentPid: session.pid,
      startTicks: session.startTicks + (offset * 60),
      residentKb: 50 * KIB_PER_MIB,
      cgroupLeaf: SESSION_CGROUP_LEAF,
    },);
  },),);
  // A tool command runs inside the tool cgroup, where Claude Code caps what it may hold, in a session of its own.
  await writeProcess({
    root,
    pid: session.pid + 3,
    comm: 'bash',
    parentPid: session.pid,
    startTicks: startTicksAgo(100,),
    residentKb: 4 * KIB_PER_MIB,
    cgroupLeaf: TOOL_CGROUP_LEAF,
    leadsOwnSession: true,
  },);
}

/**
 Writes an ordinary session: the two standing servers and one tool command, and one hook run 10 s old, below the 30 s limit.

 @param root - root of the fixture host
 @param session - process id and start ticks of the session to write it under
 */
async function writeOrdinarySession({
  root,
  session,
}: Readonly<{
  root: string;
  session: Readonly<{ pid: number; startTicks: number }>;
}>,): Promise<void> {
  await writeSessionWithoutAHookRun({
    root,
    session,
  },);
  // A hook run that started 9 990 s into the session and is 10 s old, in a session of its own: below the 30 s limit.
  await writeProcess({
    root,
    pid: session.pid + 4,
    comm: 'node',
    parentPid: session.pid,
    startTicks: startTicksAgo(10,),
    residentKb: 30 * KIB_PER_MIB,
    cgroupLeaf: SESSION_CGROUP_LEAF,
    leadsOwnSession: true,
  },);
}

/**
 Writes a pile of hook runs under one session: each 850 MiB and 300 s old, the shape of one run of the incident.

 @param root - root of the fixture host
 @param session - process id and start ticks of the session to write them under
 @param count - how many hook runs the pile holds
 @param residentMib - resident memory of each, in MiB
 @param ageSeconds - how long ago each started, in seconds
 */
async function writePile({
  root,
  session,
  count,
  residentMib,
  ageSeconds,
}: Readonly<{
  root: string;
  session: Readonly<{ pid: number; startTicks: number }>;
  count: number;
  residentMib: number;
  ageSeconds: number;
}>,): Promise<void> {
  await writeProcess({
    root,
    pid: session.pid,
    comm: 'claude',
    parentPid: 1,
    startTicks: session.startTicks,
    residentKb: 512_000,
    cgroupLeaf: SESSION_CGROUP_LEAF,
  },);
  await Promise.all(Array.from(
    { length: count, },
    function runNumber(_unused, index,): Promise<void> {
      return writeProcess({
        root,
        pid: session.pid + 100 + index,
        comm: 'node',
        parentPid: session.pid,
        startTicks: startTicksAgo(ageSeconds,),
        residentKb: residentMib * KIB_PER_MIB,
        cgroupLeaf: SESSION_CGROUP_LEAF,
        leadsOwnSession: true,
      },);
    },
  ),);
}

/**
 Removes the processes a pile of hook runs wrote, so a control can end that pile and let the episode clear.

 @param root - root of the fixture host
 @param session - process id the pile was written under
 @param count - how many hook runs the pile held
 */
async function removePile({
  root,
  session,
  count,
}: Readonly<{
  root: string;
  session: Readonly<{ pid: number }>;
  count: number;
}>,): Promise<void> {
  await Promise.all(Array.from(
    { length: count, },
    function runNumber(_unused, index,): Promise<void> {
      return rm(
        join(
          root,
          'proc',
          String(session.pid + 100 + index,),
        ),
        { recursive: true, },
      );
    },
  ),);
}

/**
 One fixture host a control reads a pass against.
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
  sent: ReturnType<typeof notificationRecorder>['sent'];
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
  const host = await makeHost({ threads: '28', cpuPressure: 0, },);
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
 Runs the session watch of several passes against one fixture host, as the watcher runs it every 2 seconds.

 @param fixture - the disposable host
 @param passes - how many passes to run
 @param start - state to start from
 @param limits - limits to run with

 @returns the state after the last pass
 */
async function runPasses({
  fixture,
  passes,
  start = INITIAL_SESSION_WATCH,
  limits = resolveSessionLimits({},),
}: Readonly<{
  fixture: Fixture;
  passes: number;
  start?: SessionWatchState;
  limits?: SessionLimits;
}>,): Promise<SessionWatchState> {
  return Array.from(
    { length: passes, },
    function passNumber(_unused, index,): number {
      return index;
    },
  )
    .reduce(async function next(previous: Promise<SessionWatchState>,): Promise<SessionWatchState> {
      return watchSessionsAndMemory({
        state: await previous,
        paths: fixture.paths,
        limits,
        // The ending records rather than sending, and in the report mode no control here ends a run.
        ending: recordingEnding({
          mode: 'report',
          intervalMs: INTERVAL_MS,
        },),
        l: fixture.l,
        notify: fixture.notify,
        now: 0,
      },);
    }, Promise.resolve(start,),);
}

//endregion The fixture host these controls read

await describe({
  name: 'session-watch',
  children: [
    it({
      name: 'a session holding a pile of old, large hook runs raises one alert that names it, and one notification',
      fn: async function pileAlerts() {
        await using fixture = await makeFixture();
        await writePile({
          root: fixture.root,
          session: PILE_SESSION,
          count: 41,
          residentMib: 850,
          ageSeconds: 300,
        },);
        await runPasses({
          fixture,
          passes: BAD_AFTER_SAMPLES,
        },);
        expect(fixture.l.messages.warn,).toHaveLength(1,);
        expect(fixture.l.messages.warn[0],).toContain(`ALERT session ${String(PILE_SESSION.pid,)}`,);
        expect(fixture.l.messages.warn[0],).toContain('session-hook-run-age-s=300.0 (limit 30)',);
        expect(fixture.l.messages.warn[0],).toContain('session-resident-mib=34850 (limit 8192)',);
        expect(fixture.l.messages.warn[0],).toContain('41 descendants',);
        expect(fixture.l.messages.warn[0],).toContain('oldest hook run 300 s (node)',);
        // 41 processes sit below the count limit of 600: the pile is caught by its age and its memory, not by its count.
        expect(fixture.l.messages.warn[0],).not.toContain('session-processes');
        expect(fixture.sent,).toHaveLength(1,);
        expect(fixture.sent[0]?.title,).toBe('Claude Code session over its limits',);
        expect(fixture.sent[0]?.body,).toContain(`ALERT session ${String(PILE_SESSION.pid,)}`,);
        expect(fixture.sent[0]?.channel,).toBe(SESSION_LIMITS_CHANNEL,);
      },
    },),
    it({
      name: 'an ordinary session raises no alert and sends no notification',
      fn: async function ordinarySessionIsQuiet() {
        await using fixture = await makeFixture();
        await writeOrdinarySession({
          root: fixture.root,
          session: ORDINARY_SESSION,
        },);
        await runPasses({
          fixture,
          passes: BAD_AFTER_SAMPLES,
        },);
        expect(fixture.l.messages.warn,).toEqual([],);
        expect(fixture.l.messages.error,).toEqual([],);
        expect(fixture.sent,).toEqual([],);
      },
    },),
    it({
      name: 'a host whose memory is short raises one alert and one notification',
      fn: async function shortMemoryAlerts() {
        await using fixture = await makeFixture();
        // 6.25 percent available, so 93.75 percent taken, above the limit of 85.
        await writeMeminfo({
          root: fixture.root,
          totalKb: MEM_TOTAL_KB,
          availableKb: MEM_TOTAL_KB / 16,
        },);
        await runPasses({
          fixture,
          passes: BAD_AFTER_SAMPLES,
        },);
        expect(fixture.l.messages.warn,).toHaveLength(1,);
        expect(fixture.l.messages.warn[0],).toContain(`ALERT ${MEMORY_TAKEN_METRIC}=93.8 (limit 85)`,);
        expect(fixture.l.messages.warn[0],).toContain('4.0 GiB of room in 64.0 GiB',);
        expect(fixture.sent,).toHaveLength(1,);
        expect(fixture.sent[0]?.title,).toBe('Host memory running short',);
        expect(fixture.sent[0]?.channel,).toBe(HOST_MEMORY_CHANNEL,);
      },
    },),
    it({
      name: 'a session over its limits beside short host memory goes on the host memory channel, so it pops up as the memory alert does',
      fn: async function sessionAndShortMemoryAlert() {
        await using fixture = await makeFixture();
        await writePile({
          root: fixture.root,
          session: PILE_SESSION,
          count: 41,
          residentMib: 850,
          ageSeconds: 300,
        },);
        await writeMeminfo({
          root: fixture.root,
          totalKb: MEM_TOTAL_KB,
          availableKb: MEM_TOTAL_KB / 16,
        },);
        await runPasses({
          fixture,
          passes: BAD_AFTER_SAMPLES,
        },);
        expect(fixture.sent,).toHaveLength(1,);
        expect(fixture.sent[0]?.title,).toBe('Claude Code session over its limits and host memory short',);
        expect(fixture.sent[0]?.channel,).toBe(HOST_MEMORY_CHANNEL,);
      },
    },),
    it({
      name: 'positive control: a session-processes limit of 0 fires',
      fn: async function processesLimitZero() {
        await using fixture = await makeFixture();
        await writeOrdinarySession({
          root: fixture.root,
          session: ORDINARY_SESSION,
        },);
        await runPasses({
          fixture,
          passes: BAD_AFTER_SAMPLES,
          limits: resolveSessionLimits({ CPU_WATCH_LIMIT_SESSION_PROCESSES: '0', },),
        },);
        expect(fixture.l.messages.warn[0],).toContain('session-processes=4 (limit 0)',);
        expect(fixture.sent,).toHaveLength(1,);
      },
    },),
    it({
      name: 'positive control: a session-resident-mib limit of 0 fires',
      fn: async function residentLimitZero() {
        await using fixture = await makeFixture();
        await writeOrdinarySession({
          root: fixture.root,
          session: ORDINARY_SESSION,
        },);
        await runPasses({
          fixture,
          passes: BAD_AFTER_SAMPLES,
          limits: resolveSessionLimits({ CPU_WATCH_LIMIT_SESSION_RESIDENT_MIB: '0', },),
        },);
        expect(fixture.l.messages.warn[0],).toContain('session-resident-mib=134 (limit 0)',);
        expect(fixture.sent,).toHaveLength(1,);
      },
    },),
    it({
      name: 'positive control: a session-hook-run-age-s limit of 0 fires',
      fn: async function ageLimitZero() {
        await using fixture = await makeFixture();
        await writeOrdinarySession({
          root: fixture.root,
          session: ORDINARY_SESSION,
        },);
        await runPasses({
          fixture,
          passes: BAD_AFTER_SAMPLES,
          limits: resolveSessionLimits({ CPU_WATCH_LIMIT_SESSION_HOOK_RUN_AGE_S: '0', },),
        },);
        expect(fixture.l.messages.warn[0],).toContain('session-hook-run-age-s=10.0 (limit 0)',);
        expect(fixture.sent,).toHaveLength(1,);
      },
    },),
    it({
      name: 'a session with no hook run open says so, not that none could be told',
      fn: async function noHookRunOpen() {
        await using fixture = await makeFixture();
        // Two standing servers within 3 s of the session and one tool command in the tool cgroup: no child meets the test.
        await writeSessionWithoutAHookRun({
          root: fixture.root,
          session: ORDINARY_SESSION,
        },);
        await runPasses({
          fixture,
          passes: BAD_AFTER_SAMPLES,
          limits: resolveSessionLimits({ CPU_WATCH_LIMIT_SESSION_HOOK_RUN_AGE_S: '0', },),
        },);
        expect(fixture.l.messages.warn,).toHaveLength(1,);
        expect(fixture.l.messages.warn[0],).toContain('session-hook-run-age-s=0.0 (limit 0)',);
        expect(fixture.l.messages.warn[0],).toContain('no hook run open',);
        expect(fixture.l.messages.warn[0],).not.toContain('no hook run told',);
      },
    },),
    it({
      name: 'a stand-in child that starts 60 seconds or more after its session and sits idle is not a hook run',
      fn: async function lateServerIsNotAHookRun() {
        await using fixture = await makeFixture();
        /**
         A session ten thousand seconds old, and a server that started a hundred and twenty seconds into it and sits idle.
         */
        const session = {
          pid: 5_000,
          startTicks: startTicksAgo(LATE_SERVER_SESSION_AGE_SECONDS,),
        };
        await writeSessionWithoutAHookRun({
          root: fixture.root,
          session,
        },);
        await writeProcess({
          root: fixture.root,
          pid: session.pid + 9,
          comm: 'node',
          parentPid: session.pid,
          startTicks: session.startTicks + (LATE_SERVER_SECONDS_AFTER_SESSION * CLOCK_TICKS_PER_SECOND),
          residentKb: 40 * KIB_PER_MIB,
          cgroupLeaf: SESSION_CGROUP_LEAF,
        },);
        await runPasses({
          fixture,
          passes: BAD_AFTER_SAMPLES,
          limits: resolveSessionLimits({ CPU_WATCH_LIMIT_SESSION_HOOK_RUN_AGE_S: '0', },),
        },);
        expect(fixture.l.messages.warn,).toHaveLength(1,);
        // The idle server is outside the tool cgroup and old, and only the shape of how it was started keeps it out.
        expect(fixture.l.messages.warn[0],).toContain('session-hook-run-age-s=0.0 (limit 0)',);
        expect(fixture.l.messages.warn[0],).toContain('no hook run open',);
        expect(fixture.l.messages.warn[0],).not.toContain('oldest hook run',);
      },
    },),
    it({
      name: 'a stand-in child started the way Claude Code starts a command hook is a hook run',
      fn: async function freshHookRunIsOne() {
        await using fixture = await makeFixture();
        await writeSessionWithoutAHookRun({
          root: fixture.root,
          session: FRESH_SESSION,
        },);
        // The spawn shape: a session of its own, no controlling terminal, outside the tool cgroup, two seconds into the session.
        await writeProcess({
          root: fixture.root,
          pid: FRESH_SESSION.pid + 9,
          comm: 'node',
          parentPid: FRESH_SESSION.pid,
          startTicks: FRESH_SESSION.startTicks + (HOOK_SPAWNED_SECONDS_AFTER_SESSION * CLOCK_TICKS_PER_SECOND),
          residentKb: 30 * KIB_PER_MIB,
          cgroupLeaf: SESSION_CGROUP_LEAF,
          leadsOwnSession: true,
        },);
        await runPasses({
          fixture,
          passes: BAD_AFTER_SAMPLES,
          limits: resolveSessionLimits({ CPU_WATCH_LIMIT_SESSION_HOOK_RUN_AGE_S: '0', },),
        },);
        /**
         How old the hook run is when the pass reads it: the session's age less the seconds it started after the session.
         */
        const ageSeconds = FRESH_SESSION_AGE_SECONDS - HOOK_SPAWNED_SECONDS_AFTER_SESSION;
        expect(fixture.l.messages.warn,).toHaveLength(1,);
        expect(fixture.l.messages.warn[0],).toContain(`session-hook-run-age-s=${ageSeconds.toFixed(1,)} (limit 0)`,);
        expect(fixture.l.messages.warn[0],).toContain(`oldest hook run ${String(ageSeconds,)} s (node)`,);
        expect(fixture.l.messages.warn[0],).not.toContain('no hook run');
      },
    },),
    it({
      name: 'a child that leads a session of its own but holds a controlling terminal is not a hook run',
      fn: async function sessionLeaderWithATerminalIsNotAHookRun() {
        await using fixture = await makeFixture();
        await writeSessionWithoutAHookRun({
          root: fixture.root,
          session: FRESH_SESSION,
        },);
        // The same child as the control above, except that it holds a terminal, which a command hook never does.
        await writeProcess({
          root: fixture.root,
          pid: FRESH_SESSION.pid + 9,
          comm: 'node',
          parentPid: FRESH_SESSION.pid,
          startTicks: FRESH_SESSION.startTicks + (HOOK_SPAWNED_SECONDS_AFTER_SESSION * CLOCK_TICKS_PER_SECOND),
          residentKb: 30 * KIB_PER_MIB,
          cgroupLeaf: SESSION_CGROUP_LEAF,
          leadsOwnSession: true,
          controllingTerminal: FIXTURE_CONTROLLING_TERMINAL,
        },);
        await runPasses({
          fixture,
          passes: BAD_AFTER_SAMPLES,
          limits: resolveSessionLimits({ CPU_WATCH_LIMIT_SESSION_HOOK_RUN_AGE_S: '0', },),
        },);
        expect(fixture.l.messages.warn,).toHaveLength(1,);
        expect(fixture.l.messages.warn[0],).toContain('no hook run open',);
        expect(fixture.l.messages.warn[0],).not.toContain('oldest hook run',);
      },
    },),
    it({
      name: 'a host without the tool cgroup says in its alert line that no hook run can be told',
      fn: async function hostCannotTellInTheAlertLine() {
        await using fixture = await makeFixture();
        await writeSessionWithoutAHookRun({
          root: fixture.root,
          session: ORDINARY_SESSION,
        },);
        await rm(
          join(
            fixture.root,
            'cgroup',
          ),
          { recursive: true, },
        );
        await runPasses({
          fixture,
          passes: BAD_AFTER_SAMPLES,
          limits: resolveSessionLimits({ CPU_WATCH_LIMIT_SESSION_HOOK_RUN_AGE_S: '0', },),
        },);
        expect(fixture.l.messages.warn,).toHaveLength(1,);
        expect(fixture.l.messages.warn[0],).toContain(
          `no hook run told: this host has no ${TOOL_CGROUP_LEAF} cgroup`,
        );
        expect(fixture.l.messages.warn[0],).not.toContain('no hook run open',);
      },
    },),
    it({
      name: 'a child whose identity cannot be read is named as one the watcher cannot tell, never as a hook run',
      fn: async function unreadableChildCgroupLine() {
        await using fixture = await makeFixture();
        await writeSessionWithoutAHookRun({
          root: fixture.root,
          session: ORDINARY_SESSION,
        },);
        /**
         A child that started in a session of its own, the way a command hook is started, whose `cgroup` file is gone.
         */
        const unreadablePid = ORDINARY_SESSION.pid + 9;
        await writeProcess({
          root: fixture.root,
          pid: unreadablePid,
          comm: 'node',
          parentPid: ORDINARY_SESSION.pid,
          startTicks: startTicksAgo(50,),
          residentKb: 30 * KIB_PER_MIB,
          cgroupLeaf: SESSION_CGROUP_LEAF,
          leadsOwnSession: true,
        },);
        await rm(join(
          fixture.root,
          'proc',
          String(unreadablePid,),
          'cgroup',
        ),);
        await runPasses({
          fixture,
          passes: BAD_AFTER_SAMPLES,
          limits: resolveSessionLimits({ CPU_WATCH_LIMIT_SESSION_HOOK_RUN_AGE_S: '0', },),
        },);
        expect(fixture.l.messages.warn,).toHaveLength(1,);
        expect(fixture.l.messages.warn[0],).toContain(
          'no hook run told: the cgroup line of 1 child could not be read',
        );
        expect(fixture.l.messages.warn[0],).not.toContain('no hook run open',);
      },
    },),
    it({
      name: 'positive control: a memory-taken-percent limit of 0 fires on an ordinary host',
      fn: async function memoryLimitZero() {
        await using fixture = await makeFixture();
        await runPasses({
          fixture,
          passes: BAD_AFTER_SAMPLES,
          limits: resolveSessionLimits({ CPU_WATCH_LIMIT_MEMORY_TAKEN_PERCENT: '0', },),
        },);
        expect(fixture.l.messages.warn[0],).toContain(`ALERT ${MEMORY_TAKEN_METRIC}=25.0 (limit 0)`,);
        expect(fixture.sent,).toHaveLength(1,);
      },
    },),
    it({
      name: 'a second pass of the same episode sends no second notification, and an episode after a clear does',
      fn: async function oneNotificationPerEpisode() {
        await using fixture = await makeFixture();
        await writePile({
          root: fixture.root,
          session: PILE_SESSION,
          count: 41,
          residentMib: 850,
          ageSeconds: 300,
        },);
        const alerting = await runPasses({
          fixture,
          passes: BAD_AFTER_SAMPLES,
        },);
        expect(fixture.sent,).toHaveLength(1,);
        // Two more passes of the same episode: the alert stands and nothing new is sent.
        await runPasses({
          fixture,
          passes: 2,
          start: alerting,
        },);
        expect(fixture.sent,).toHaveLength(1,);
        // The pile ends, so the episode clears after CLEAR_AFTER_SAMPLES good passes, and the clear sends nothing.
        await removePile({
          root: fixture.root,
          session: PILE_SESSION,
          count: 41,
        },);
        await writePile({
          root: fixture.root,
          session: PILE_SESSION,
          count: 2,
          residentMib: 50,
          ageSeconds: 1,
        },);
        const cleared = await runPasses({
          fixture,
          passes: CLEAR_AFTER_SAMPLES,
          start: alerting,
        },);
        expect(fixture.l.messages.info.some(function isClear(line,): boolean {
          return line.includes(`CLEAR session ${String(PILE_SESSION.pid,)} session-hook-run-age-s`,);
        },),).toBe(true,);
        expect(fixture.sent,).toHaveLength(1,);
        // The pile comes back: a new episode, so the desktop is told once more.
        await removePile({
          root: fixture.root,
          session: PILE_SESSION,
          count: 2,
        },);
        await writePile({
          root: fixture.root,
          session: PILE_SESSION,
          count: 41,
          residentMib: 850,
          ageSeconds: 300,
        },);
        await runPasses({
          fixture,
          passes: BAD_AFTER_SAMPLES,
          start: cleared,
        },);
        expect(fixture.sent,).toHaveLength(2,);
        expect(fixture.l.messages.warn,).toHaveLength(2,);
      },
    },),
    it({
      name: 'several sessions over their limits in one pass send one notification carrying both lines',
      fn: async function oneNotificationForSeveralSessions() {
        await using fixture = await makeFixture();
        await writePile({
          root: fixture.root,
          session: PILE_SESSION,
          count: 41,
          residentMib: 850,
          ageSeconds: 300,
        },);
        await writePile({
          root: fixture.root,
          session: { pid: 3_000, startTicks: 99_000_000, },
          count: 41,
          residentMib: 850,
          ageSeconds: 300,
        },);
        await runPasses({
          fixture,
          passes: BAD_AFTER_SAMPLES,
        },);
        expect(fixture.l.messages.warn,).toHaveLength(2,);
        expect(fixture.sent,).toHaveLength(1,);
        expect(fixture.sent[0]?.body.split('\n',),).toHaveLength(2,);
        expect(fixture.sent[0]?.body,).toContain(`session ${String(PILE_SESSION.pid,)}`,);
        expect(fixture.sent[0]?.body,).toContain('session 3000',);
      },
    },),
    it({
      name: 'a host without the tool cgroup judges no hook run, and says so once',
      fn: async function cannotTellTurnsTheAgeTestOff() {
        await using fixture = await makeFixture();
        // Without the cgroup Claude Code runs a session's commands in, a tool command cannot be told from a hook run.
        await rm(
          join(
            fixture.root,
            'cgroup',
          ),
          { recursive: true, },
        );
        // Small enough that only the age could make this pile alert.
        await writePile({
          root: fixture.root,
          session: PILE_SESSION,
          count: 41,
          residentMib: 1,
          ageSeconds: 400,
        },);
        await runPasses({
          fixture,
          passes: BAD_AFTER_SAMPLES,
        },);
        expect(fixture.l.messages.warn,).toEqual([],);
        expect(fixture.l.messages.info.filter(function isCannotTell(line,): boolean {
          return line.includes('SESSION-WATCH-CANNOT-TELL');
        },),).toHaveLength(1,);
        expect(fixture.sent,).toEqual([],);
      },
    },),
    it({
      name: 'a session that ends while alerting says so, and a new session with the same process id is a new episode',
      fn: async function endedSessionSaysSo() {
        await using fixture = await makeFixture();
        await writePile({
          root: fixture.root,
          session: PILE_SESSION,
          count: 41,
          residentMib: 850,
          ageSeconds: 300,
        },);
        const alerting = await runPasses({
          fixture,
          passes: BAD_AFTER_SAMPLES,
        },);
        expect(fixture.sent,).toHaveLength(1,);
        await rm(
          join(
            fixture.root,
            'proc',
            String(PILE_SESSION.pid,),
          ),
          { recursive: true, },
        );
        await removePile({
          root: fixture.root,
          session: PILE_SESSION,
          count: 41,
        },);
        await runPasses({
          fixture,
          passes: 1,
          start: alerting,
        },);
        expect(fixture.l.messages.info.some(function namesTheSession(line,): boolean {
          return line.includes(`CLEAR session ${String(PILE_SESSION.pid,)} ended while alerting`,);
        },),).toBe(true,);
        expect(fixture.sent,).toHaveLength(1,);
      },
    },),
  ],
},);
