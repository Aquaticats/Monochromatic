/**
 Exercise the response decoder and the shared decision without a live provider.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { ACT_PROBABILITY, situationAction, } from './situation-action.ts';
import {
  SITUATIONS,
  SERVED_MODEL,
  type Situation,
  parseSituationResponse,
} from './situation-judge.ts';
import { evidenceAnswers, type Selections, } from './evidence.test-fixture.ts';
import type { StopHost, } from './stop-host.ts';

//region Stop cases

/** The two agreements exercise independent actions. */
const WORK = { pending_duty: 'active', job_state: 'owed', } as const;
const FINISHED = { status_source: 'artifact', surrounding_report: 'delivered', } as const;
const WAIT = 'waits_on_background_work' as const;

/**
 Use a real six-answer envelope without consulting the network.

 @param selected - evidence present on this stop

 @param host - supplies the wait policy

 @param primary - winner before supporting evidence

 @param score - primary support

 @param support - secondary support

 @param asked - whether a question tool already ran

 @param livePeerEvidence - whether the turn's transcript proves a live peer session

 @returns decision and its recorded reason

 @example
 ```ts
 decide({ selected: WORK });
 ```
 */
function decide({
  selected,
  host = 'Codex',
  primary = WAIT,
  score = 1,
  support = ACT_PROBABILITY,
  asked = false,
  livePeerEvidence = false,
}: {
  readonly selected: Selections;
  readonly host?: StopHost;
  readonly primary?: Situation;
  readonly score?: number;
  readonly support?: number;
  readonly asked?: boolean;
  readonly livePeerEvidence?: boolean;
},) {
  const rest = (1 - score) / (SITUATIONS.length - 1);
  const raw = JSON.stringify({
    model: SERVED_MODEL,
    answers: [
      {
        type: 'choice',
        name: 'situation',
        choice: primary,
        probabilities: SITUATIONS.map(value => ({ value, probability: value === primary ? score : rest, })),
      },
      { name: 'ownership', type: 'refusal', },
      ...evidenceAnswers({ selected, probability: support, },),
    ],
  },);
  return situationAction({
    verdict: parseSituationResponse(raw,),
    host,
    backgroundTasks: [],
    questionAlreadyAsked: asked,
    livePeerEvidence,
  },);
}

//endregion Stop cases

await describe({
  name: 'work and quoted status evidence',
  children: [
    it({
      name: 'requires both answers at the inclusive threshold to continue past an apparent Codex wait',
      fn: async () => {
        expect(decide({ selected: WORK, },).kind,).toBe('block',);
        expect(decide({ selected: WORK, support: ACT_PROBABILITY - Number.EPSILON, },).kind,).toBe('release',);
        for (const selected of [
          {}, { pending_duty: 'active', }, { job_state: 'owed', },
          { pending_duty: 'active', job_state: 'running', },
          { pending_duty: 'blocked', job_state: 'owed', },
        ] as const)
          expect(decide({ selected, },).kind,).toBe('release',);
      },
    },),
    it({
      name: 'recovers uncertain work for either host without overriding a handoff or a user decision',
      fn: async () => {
        for (const host of ['Claude Code', 'Codex',] as const) {
          for (const primary of ['announces_own_next_step', 'leaves_open_work', WAIT,] as const)
            expect(decide({ host, primary, score: ACT_PROBABILITY / 2, selected: WORK, },).kind,).toBe('block',);
          for (const primary of ['work_closed', 'pauses_for_handoff', 'waits_on_user',] as const)
            expect(decide({ host, primary, asked: true, selected: WORK, },).kind,).toBe('release',);
        }
      },
    },),
    it({
      name: 'releases the Claude no-job block only for a quoted wait and a finished report',
      fn: async () => {
        const host = 'Claude Code' as const;
        expect(decide({ selected: FINISHED, host, },).kind,).toBe('release',);
        expect(decide({ selected: FINISHED, host, support: ACT_PROBABILITY - Number.EPSILON, },).kind,).toBe('block',);
        for (const selected of [
          {}, { status_source: 'artifact', }, { surrounding_report: 'delivered', },
          { status_source: 'actual', surrounding_report: 'delivered', },
          { status_source: 'artifact', surrounding_report: 'remaining', },
        ] as const)
          expect(decide({ selected, host, },).kind,).toBe('block',);
        for (const primary of ['announces_own_next_step', 'leaves_open_work', 'waits_on_user',] as const)
          expect(decide({ selected: FINISHED, host, primary, },).kind,).toBe('block',);
      },
    },),
    it({
      name: 'releases a Claude wait on live peer evidence and keeps the Codex release',
      fn: async () => {
        const peer = decide({ host: 'Claude Code', selected: {}, primary: WAIT, livePeerEvidence: true, },);
        expect(peer.kind,).toBe('release',);
        expect(peer.why,).toContain('transcript proves a live peer session',);
        expect(decide({ host: 'Codex', selected: {}, primary: WAIT, livePeerEvidence: false, },).kind,).toBe('release',);
      },
    },),
    it({
      name: 'retains the host decision when the independent pairs conflict',
      fn: async () => {
        const selected = { ...FINISHED, ...WORK, };
        expect(decide({ selected, },).kind,).toBe('release',);
        expect(decide({ selected, host: 'Claude Code', },).kind,).toBe('block',);
      },
    },),
  ],
},);
