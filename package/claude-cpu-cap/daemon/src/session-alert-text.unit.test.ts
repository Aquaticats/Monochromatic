import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  clauseOf,
  MEMORY_TAKEN_METRIC,
  memoryAlertLine,
  notificationTitleOf,
  sessionAlertLine,
} from './session-alert-text.ts';
import type { Judgement, } from './session-reading.ts';
import type {
  MemoryReading,
  SessionReading,
} from './types.ts';

/**
 The host's memory in these controls: 64 GiB, 4 GiB of room, and no ZFS ARC.
 */
const MEMORY: MemoryReading = {
  takenPercent: 93.75,
  roomMib: 4_096,
  totalMib: 65_536,
  availableMib: 4_096,
  arcAboveMinMib: 0,
};

/**
 What one pass saw of a session holding a pile, with a hook run 300 s old.
 */
const PILE: SessionReading = {
  pid: 2_000,
  startTicks: 99_000_000,
  processes: 41,
  residentMib: 34_850,
  outsideToolProcesses: 41,
  outsideToolResidentMib: 34_850,
  hookRun: {
    state: 'oldest',
    pid: 2_100,
    program: 'node',
    ageSeconds: 300,
  },
  judgedRuns: [],
};

/**
 Builds one kind's judgement over a reading.

 @param reading - what the pass saw of the session

 @param kind - what the limit is about

 @param value - the measured value

 @param limit - the limit it is compared against

 @returns the judgement

 @example
 ```ts
 judgementOf({ reading: PILE, kind: 'processes', value: 41, limit: 600, },);
 ```
 */
function judgementOf({
  reading,
  kind,
  value,
  limit,
}: Readonly<{
  reading: SessionReading;
  kind: Judgement['kind'];
  value: number;
  limit: number;
}>,): Judgement {
  return {
    reading,
    kind,
    value,
    limit,
  };
}

await describe({
  name: 'session-alert-text',
  children: [
    it({
      name: 'a clause reads whole for a count, for MiB and with one decimal for an age',
      fn: async function clauses(): Promise<void> {
        expect(
          clauseOf(judgementOf({
            reading: PILE,
            kind: 'processes',
            value: 41,
            limit: 600,
          },),),
        ).toBe('session-processes=41 (limit 600)',);
        expect(
          clauseOf(judgementOf({
            reading: PILE,
            kind: 'resident-memory',
            value: 34_850,
            limit: 8_192,
          },),),
        ).toBe('session-resident-mib=34850 (limit 8192)',);
        expect(
          clauseOf(judgementOf({
            reading: PILE,
            kind: 'hook-run-age',
            value: 300,
            limit: 30,
          },),),
        ).toBe('session-hook-run-age-s=300.0 (limit 30)',);
      },
    },),
    it({
      name: 'a session line names the process id, every kind that passed, the count, the sum and the oldest hook run',
      fn: async function sessionLine(): Promise<void> {
        /**
         The line those two kinds build together.
         */
        const expected = 'ALERT session 2000 session-resident-mib=34850 (limit 8192), '
          + 'session-hook-run-age-s=300.0 (limit 30); 41 descendants, 34850 MiB resident, '
          + '41 of them outside the tool cgroup, oldest hook run 300 s (node)';
        expect(sessionAlertLine([
          judgementOf({
            reading: PILE,
            kind: 'resident-memory',
            value: 34_850,
            limit: 8_192,
          },),
          judgementOf({
            reading: PILE,
            kind: 'hook-run-age',
            value: 300,
            limit: 30,
          },),
        ],),).toBe(expected,);
        /**
         The same session with no hook run open, whose absence is the property left out.
         */
        expect(sessionAlertLine([judgementOf({
          reading: { ...PILE, hookRun: { state: 'none-open', }, },
          kind: 'processes',
          value: 41,
          limit: 600,
        },),],),).toContain('no hook run open',);
        /**
         The same session on a host that cannot tell a hook run from a tool command.
         */
        expect(sessionAlertLine([judgementOf({
          reading: {
            ...PILE,
            hookRun: {
              state: 'host-cannot-tell',
              toolCgroupLeaf: 'claude-code-bash',
            },
          },
          kind: 'processes',
          value: 41,
          limit: 600,
        },),],),).toContain(
          'no hook run told: this host has no claude-code-bash cgroup, so a hook run cannot be told from a tool command',
        );
        /**
         The same session where one child with the shape of a hook run had no readable `cgroup` line.
         */
        expect(sessionAlertLine([judgementOf({
          reading: {
            ...PILE,
            hookRun: {
              state: 'children-not-classified',
              children: 1,
            },
          },
          kind: 'processes',
          value: 41,
          limit: 600,
        },),],),).toContain('no hook run told: the cgroup line of 1 child could not be read',);
        /**
         The same session where two children could not be classified, which the clause counts as a plural.
         */
        expect(sessionAlertLine([judgementOf({
          reading: {
            ...PILE,
            hookRun: {
              state: 'children-not-classified',
              children: 2,
            },
          },
          kind: 'processes',
          value: 41,
          limit: 600,
        },),],),).toContain('no hook run told: the cgroup line of 2 children could not be read',);
      },
    },),
    it({
      name: 'a memory line names the taken percent, the limit, the room and the ARC above its minimum',
      fn: async function memoryLine(): Promise<void> {
        /**
         The line the fixture's memory builds.
         */
        const expected = `ALERT ${MEMORY_TAKEN_METRIC}=93.8 (limit 85), 4.0 GiB of room in 64.0 GiB, `
          + 'MemAvailable 4.0 GiB plus 0.0 GiB of ZFS ARC above its minimum';
        expect(memoryAlertLine({
          takenPercent: MEMORY.takenPercent,
          limit: 85,
          memory: MEMORY,
        },),).toBe(expected,);
      },
    },),
    it({
      name: 'the notification title says which limit passed, and both when both did',
      fn: async function titles(): Promise<void> {
        expect(notificationTitleOf({ sessionsAlerting: true, memoryAlerting: false, },),).toBe('Claude Code session over its limits',);
        expect(notificationTitleOf({ sessionsAlerting: false, memoryAlerting: true, },),).toBe('Host memory running short',);
        expect(notificationTitleOf({ sessionsAlerting: true, memoryAlerting: true, },),).toBe('Claude Code session over its limits and host memory short',);
      },
    },),
  ],
},);
