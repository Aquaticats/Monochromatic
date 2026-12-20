/**
 The agent watch's wait: a read of its own state file that takes too long once is tried again within the watch's deadline and
 named in one line, and the watch goes on to report the agent that ended, never ending on the read with a stack trace.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  ReadThatTookTooLongError,
  type AgentWatchLook,
  waitForAgentFindings,
} from '../dist/final/node/index.mjs';

await describe({
  name: waitForAgentFindings.name,
  children: [
    it({
      name: 'tries a slow state read again within its deadline, names it in one line and reports the ended agent',
      fn: async () => {
        /**
         The count of reads so far and whether the slow read has happened.
         */
        const state = {
          reads: 0,
          failedOnce: false,
        };
        /**
         The stand-in read: the first read takes too long, and every later read answers.
         */
        const standInRead = async (): Promise<string> => {
          state.reads += 1;
          if (!state.failedOnce) {
            state.failedOnce = true;
            throw new ReadThatTookTooLongError(
              'reading /state/keys.txt took longer than 30000 ms, so this process stopped waiting for it.',
            );
          }
          return 'ended-agent\n';
        };
        /**
         What the wait printed as notices.
         */
        const reportLines: string[] = [];
        /**
         What the wait returned for the ended agent.
         */
        const ending = await waitForAgentFindings({
          look: async function look(): Promise<AgentWatchLook> {
            /**
             The keys the stand-in read answered.
             */
            const text = await standInRead();
            return (text.includes('ended-agent',))
              ? {
                lines: ['ENDED ended-agent 2026-12-20T16:00:00-05:00',],
                notices: [],
              }
              : {
                lines: [],
                notices: [],
              };
          },
          now: Date.now,
          wait: async function passTime(): Promise<void> {
            await Promise.resolve();
          },
          report: function report(line: string,): void {
            reportLines.push(line,);
          },
          deadline: Date.now() + 60_000,
          intervalMilliseconds: 1,
        },);
        expect(ending.endedByAgent,).toBe(true,);
        expect(ending.lines,).toEqual(['ENDED ended-agent 2026-12-20T16:00:00-05:00',],);
        expect(state.reads,).toBe(2,);
        expect(reportLines,).toHaveLength(1,);
        expect(reportLines[0],).toContain('keys.txt',);
        expect(reportLines[0],).toContain('took longer than',);
        expect(reportLines[0],).not.toContain('\n',);
      },
    },),
    it({
      name: 'ends with one plain last line and no agent when the state read still fails at its deadline',
      fn: async () => {
        /**
         What the wait printed as notices.
         */
        const reportLines: string[] = [];
        /**
         What the wait returned when every look failed.
         */
        const ending = await waitForAgentFindings({
          look: async function look(): Promise<AgentWatchLook> {
            throw new ReadThatTookTooLongError(
              'reading /state/handled.txt took longer than 30000 ms, so this process stopped waiting for it.',
            );
          },
          now: Date.now,
          wait: async function passTime(): Promise<void> {
            await Promise.resolve();
          },
          report: function report(line: string,): void {
            reportLines.push(line,);
          },
          deadline: Date.now() - 1,
          intervalMilliseconds: 1,
        },);
        expect(reportLines,).toHaveLength(1,);
        expect(reportLines[0],).toContain('handled.txt',);
        expect(ending.endedByAgent,).toBe(false,);
        expect(ending.lines,).toHaveLength(1,);
        expect(ending.lines[0],).toContain('handled.txt',);
        expect(ending.lines[0],).toContain('could not be read',);
        expect(ending.lines[0],).not.toContain('\n',);
      },
    },),
  ],
},);
