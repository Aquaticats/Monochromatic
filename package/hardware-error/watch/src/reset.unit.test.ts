import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import type { BootClock, } from './clock.ts';
import {
  endedCleanly,
  judgeReset,
} from './reset.ts';
import type { JournalRecord, } from './types.ts';

/**
 This boot, as `/proc/sys/kernel/random/boot_id`, `/proc/stat` and `/proc/uptime` gave it at
 2026-11-29T05:49:36-05:00 on this machine.
 */
const BOOT: BootClock = {
  bootId: '0b0b0b0b-1c1c-4d2d-8e3e-4f4f4f4f4f4f',
  bootTimeSeconds: 1_795_947_535,
  uptimeSeconds: 2_562.16,
};

/**
 A heartbeat the watcher left in the boot before this one.
 */
const EARLIER_BOOT_HEARTBEAT = {
  bootId: '394a2b51-8a55-4761-bf64-adff704bdc08',
  at: '2026-11-29T10:18:00.000Z',
  uptimeSeconds: 1_300,
};

/**
 Records as journald hands them back: the messages only, with the transport the entry arrived on.
 
 @param messages - the messages, oldest first
 
 @returns the records

 @example
 ```ts
 recordsOf(['Journal stopped',],);
 ```
 */
function recordsOf(messages: readonly string[],): readonly JournalRecord[] {
  return messages.map(function toRecord(message,) {
    return {
      message,
      transport: 'journal',
      at: '2026-11-29T10:18:34.000Z',
    };
  },);
}

/**
 The last lines of this machine's previous boot, captured from its system journal on 2026-11-29: a clean
 shutdown, ended by systemd's own writer.
 */
const CLEAN_TAIL = recordsOf([
  'systemd[1]: Reached target System Power Off.',
  'systemd-shutdown[1]: Syncing filesystems and block devices.',
  'systemd-shutdown[1]: Sending SIGTERM to remaining processes...',
  'systemd-journald[985]: Journal stopped',
],);

/**
 A tail that stops without the shutdown writer: the shape a reset leaves.
 */
const UNCLEAN_TAIL = recordsOf([
  'kernel: clocksource: Watchdog remote CPU 2 read timed out',
  'systemd[1]: Starting Daily apt download activities...',
],);

await describe({
  name: '',
  children: [
    describe({
      name: judgeReset.name,
      children: [
        it({
          name: 'says a first start cannot date a reset before it was installed',
          fn: async function firstRun() {
            expect(judgeReset({
              boot: BOOT,
              bootTail: CLEAN_TAIL,
            },).verdict,).toBe('first-run',);
          },
        },),
        it({
          name: 'says a restart in the same boot is not a reset',
          fn: async function sameBoot() {
            const conclusion = judgeReset({
              heartbeat: {
                bootId: BOOT.bootId,
                at: '2026-11-29T10:20:00.000Z',
                uptimeSeconds: 2_400,
              },
              boot: BOOT,
              bootTail: CLEAN_TAIL,
            },);
            expect(conclusion.verdict,).toBe('same-boot',);
            expect(conclusion.detail,).toContain('restarted inside boot',);
          },
        },),
        it({
          name: 'says the boot before this one ended cleanly when the tail holds systemd-shutdown',
          fn: async function clean() {
            const conclusion = judgeReset({
              heartbeat: EARLIER_BOOT_HEARTBEAT,
              boot: BOOT,
              bootTail: CLEAN_TAIL,
            },);
            expect(conclusion.verdict,).toBe('previous-boot-clean',);
            expect(conclusion.detail,).toContain('2026-11-29T10:18:00.000Z',);
          },
        },),
        it({
          name: 'says it could not judge a tail without the shutdown writer, because the journal may return its last lines only later',
          fn: async function undetermined() {
            const conclusion = judgeReset({
              heartbeat: EARLIER_BOOT_HEARTBEAT,
              boot: BOOT,
              bootTail: UNCLEAN_TAIL,
            },);
            expect(conclusion.verdict,).toBe('previous-boot-undetermined',);
            expect(conclusion.detail,).toContain('could not be judged',);
            expect(conclusion.detail,).toContain('2026-11-29T10:18:00.000Z',);
            expect(conclusion.lastWords,).toBe('systemd[1]: Starting Daily apt download activities...',);
          },
        },),
        it({
          name: 'says it cannot tell when the journal no longer holds the previous boot',
          fn: async function unknown() {
            expect(judgeReset({
              heartbeat: EARLIER_BOOT_HEARTBEAT,
              boot: BOOT,
              bootTail: [],
            },).verdict,).toBe('previous-boot-unknown',);
          },
        },),
      ],
    },),
    describe({
      name: endedCleanly.name,
      children: [
        it({
          name: 'needs one of the shutdown writer\'s lines, not merely a quiet tail',
          fn: async function marker() {
            expect(endedCleanly(UNCLEAN_TAIL,),).toBe(false,);
            expect(endedCleanly(CLEAN_TAIL,),).toBe(true,);
          },
        },),
      ],
    },),
  ],
},);
