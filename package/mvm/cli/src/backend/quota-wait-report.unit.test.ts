/**
 Controls for the shared words of a wait for room: the first full line, a
 short repeated line on a clock the case moves (no waiting), a changed reason
 at once, ways out that name no chosen backend and only fewer possible
 processors, and what is said when one provider's listing cannot be read.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  QUOTA_WAIT_REPORT_INTERVAL_MS,
  quotaWaitWayOut,
  reportQuotaWait,
  type QuotaWaitHolders,
  type QuotaWaitReportState,
} from '../../dist/final/node/index.mjs';

//region Fixtures

function standInHolders(holders: QuotaWaitHolders,): () => Promise<QuotaWaitHolders> {
  return function read(): Promise<QuotaWaitHolders> {
    return Promise.resolve(holders,);
  };
}

function descriptionOf(reason: string,) {
  return {
    chosenBackend: 'gcloud',
    lead: 'on Google Cloud for mvm-dev in us-central1-a on the SPOT model',
    quota: "Quota 'CPUS_ALL_REGIONS' is full for all regions",
    reason,
    requestVcpus: 8,
    shortLead: 'on Google Cloud for mvm-dev',
  };
}

//endregion Fixtures

await describe({
  children: [
    it({
      fn: async () => {
        const lines: string[] = [];
        const rl = {
          info(message: string,): void {
            lines.push(message,);
          },
        };
        const state: QuotaWaitReportState = {
          startedAt: 1_000_000,
          told: true,
          tries: 1,
        };
        const holders = standInHolders({
          callerPrefix: 'dev',
          parts: [{
            callerVcpus: 4,
            known: true,
            mvmVcpus: 8,
            provider: 'Google Cloud',
          },],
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
        expect(lines[0],).toContain('waiting for room on Google Cloud for mvm-dev',);
        expect(lines[0],).toContain("Quota 'CPUS_ALL_REGIONS' is full for all regions",);
        expect(lines[0],).toContain('this create asks for 8 vCPUs',);
        expect(lines[0],).toContain('1 try in 0 s',);
        expect(lines[0],).toContain('Google Cloud holds 8 vCPUs (4 under caller\'s prefix "dev")',);
        expect(lines[0],).toContain('--backend auto asks every place',);
        expect(lines[0],).toContain('--backend beam or --backend aws asks one other place',);
        expect(lines[0],).not.toContain('--backend gcloud',);
        expect(lines[0],).toContain('a smaller --vcpus than 8 finds room sooner',);
        expect(lines[0],).toContain('--quota-wait-seconds',);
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
        expect(lines[1],).toContain('still waiting for room on Google Cloud for mvm-dev',);
        expect(lines[1],).toContain('10 tries in 3 min 0 s',);
        expect(lines[1],).toContain('Google Cloud holds 8 vCPUs (4 under caller\'s prefix "dev")',);
        expect(lines[1],).toContain('ways out: see the first line',);
        expect(lines[1],).not.toContain('quota exceeded',);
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
        expect(lines[2],).toContain('still waiting for room',);
        expect(lines[2],).toContain('refusal now: (another quota refused)',);
        expect(lines[2],).toContain('11 tries in 3 min 0 s',);
      },
      name: 'prints a full first line, short repeated lines at the interval and on a changed reason, moving the clock and never waiting',
    },),
    it({
      fn: async () => {
        const lines: string[] = [];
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
            parts: [
              { callerVcpus: 4, known: true, mvmVcpus: 8, provider: 'Google Cloud', },
              { known: false, provider: 'beam', why: 'the listing failed', },
            ],
          },),
          rl,
          state: { startedAt: 0, told: true, tries: 1 },
        },),).toBe(true,);
        expect(lines[0],).toContain('Google Cloud holds 8 vCPUs (4 under caller\'s prefix "dev")',);
        expect(lines[0],).toContain('beam is not known: the listing failed',);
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
        expect(lines[1],).toContain('the provider is not known: no answer',);
      },
      name: 'says what other providers hold and which one is not known, and when the reader throws',
    },),
    it({
      fn: async () => {
        const one = quotaWaitWayOut({ chosenBackend: 'beam', requestVcpus: 1, },);
        expect(one,).not.toContain('--backend beam',);
        expect(one,).toContain('--backend gcloud',);
        expect(one,).not.toContain('--vcpus',);
        const automatic = quotaWaitWayOut({ chosenBackend: 'auto', requestVcpus: 4, },);
        expect(automatic,).not.toContain('--backend auto',);
        expect(automatic,).not.toContain('--backend gcloud',);
        expect(automatic,).toContain('--vcpus',);
      },
      name: 'names no backend the caller already chose and fewer processors only when more than one is asked for',
    },),
  ],
  name: 'quota wait report',
},);
