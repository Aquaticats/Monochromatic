/**
 Controls for the shared words of a wait for room: a line at once, one after
 the report interval on a clock the case moves (no waiting), one at once when
 the reason or place changes, and what is said when the processors are unknown.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  QUOTA_WAIT_REPORT_INTERVAL_MS,
  reportQuotaWait,
  type QuotaWaitHolders,
  type QuotaWaitReportState,
} from '../../../dist/final/node/index.mjs';

//region Fixtures

/**
 Stand-in reader of processors mvm's machines hold: counts the case hands it,
 not a provider listing.

 @param holders - counts the reading returns or reason it is unknown

 @returns a reader answering those counts

 @example
 ```ts
 standInHolders({ callerPrefix: 'dev', callerVcpus: 0, known: true, mvmVcpus: 0 });
 ```
 */
function standInHolders(holders: QuotaWaitHolders,): () => Promise<QuotaWaitHolders> {
  return function read(): Promise<QuotaWaitHolders> {
    return Promise.resolve(holders,);
  };
}

/**
 The description of a wait at one place and quota.

 @param reason - provider refusal words

 @returns the shared description

 @example
 ```ts
 descriptionOf('quota full');
 ```
 */
function descriptionOf(reason: string,) {
  return {
    lead: 'on Beam for mvm-dev on the spot tier',
    quota: 'the account quota is full (30 vCPUs)',
    reason,
  };
}

//endregion Fixtures

await describe({
  children: [
    it({
      fn: async () => {
        /**
         Collected lines the wait printed.
         */
        const lines: string[] = [];
        /**
         Logger stand-in collecting what the wait reports.
         */
        const rl = {
          info(message: string,): void {
            lines.push(message,);
          },
        };
        /**
         State of a wait that began at the first reading.
         */
        const state: QuotaWaitReportState = {
          startedAt: 1_000_000,
          told: true,
          tries: 1,
        };
        /**
         Stand-in processors the reading returns.
         */
        const holders = standInHolders({
          callerPrefix: 'dev',
          callerVcpus: 4,
          known: true,
          mvmVcpus: 8,
        },);
        expect(await reportQuotaWait({
          callerPrefix: 'dev',
          description: descriptionOf('quota exceeded',),
          forced: true,
          now: 1_000_000,
          readHolders: holders,
          rl,
          state,
        },),).toBe(true,);
        expect(lines,).toHaveLength(1,);
        expect(lines[0],).toContain('waiting for room on Beam for mvm-dev on the spot tier',);
        expect(lines[0],).toContain('the account quota is full (30 vCPUs)',);
        expect(lines[0],).toContain('1 try in 0 s',);
        expect(lines[0],).toContain("mvm's running machines hold 8 vCPUs, 4 of them under the caller's prefix \"dev\"",);
        expect(lines[0],).toContain('use --backend auto',);
        expect(lines[0],).toContain('--backend beam',);
        expect(lines[0],).toContain('--vcpus 2',);
        expect(lines[0],).toContain('--quota-wait-seconds',);
        // One minute later, with the same reason and place, nothing prints.
        state.tries = 2;
        expect(await reportQuotaWait({
          callerPrefix: 'dev',
          description: descriptionOf('quota exceeded',),
          now: 1_060_000,
          readHolders: holders,
          rl,
          state,
        },),).toBe(false,);
        expect(lines,).toHaveLength(1,);
        // The clock moves past the interval: a line with the longer time and more tries.
        state.tries = 10;
        expect(await reportQuotaWait({
          callerPrefix: 'dev',
          description: descriptionOf('quota exceeded',),
          now: 1_000_000 + QUOTA_WAIT_REPORT_INTERVAL_MS,
          readHolders: holders,
          rl,
          state,
        },),).toBe(true,);
        expect(lines,).toHaveLength(2,);
        expect(lines[1],).toContain('10 tries in 3 min 0 s',);
        // The reason changes one millisecond later: a line at once.
        state.tries = 11;
        expect(await reportQuotaWait({
          callerPrefix: 'dev',
          description: descriptionOf('another quota refused',),
          now: 1_000_000 + QUOTA_WAIT_REPORT_INTERVAL_MS + 1,
          readHolders: holders,
          rl,
          state,
        },),).toBe(true,);
        expect(lines,).toHaveLength(3,);
        expect(lines[2],).toContain('another quota refused',);
        expect(lines[2],).toContain('11 tries in 3 min 0 s',);
      },
      name: 'prints at once with time, tries, quota, processors and the way out, then at the interval and on a change, moving the clock and never waiting',
    },),
    it({
      fn: async () => {
        /**
         Collected lines the wait printed.
         */
        const lines: string[] = [];
        /**
         Logger stand-in collecting what the wait reports.
         */
        const rl = {
          info(message: string,): void {
            lines.push(message,);
          },
        };
        expect(await reportQuotaWait({
          callerPrefix: 'dev',
          description: descriptionOf('quota exceeded',),
          forced: true,
          now: 5_000,
          readHolders: standInHolders({
            callerPrefix: 'dev',
            known: false,
            why: 'the listing failed',
          },),
          rl,
          state: { startedAt: 0, told: true, tries: 1 },
        },),).toBe(true,);
        expect(lines[0],).toContain('how many processors mvm\'s machines hold is not known: the listing failed',);
        expect(lines[0],).toContain('caller\'s prefix "dev"',);
        /**
         Reader stand-in that fails with no answer.
         */
        async function failingReader(): Promise<QuotaWaitHolders> {
          throw new Error('no answer',);
        }
        expect(await reportQuotaWait({
          callerPrefix: 'dev',
          description: descriptionOf('quota exceeded',),
          forced: true,
          now: 6_000,
          readHolders: failingReader,
          rl,
          state: { startedAt: 0, told: true, tries: 1 },
        },),).toBe(true,);
        expect(lines[1],).toContain('how many processors mvm\'s machines hold is not known: no answer',);
      },
      name: 'says what is not known when the processors of mvm\'s machines cannot be read, and when the reader throws',
    },),
  ],
  name: 'quota wait report',
},);
