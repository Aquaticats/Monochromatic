/**
 Replay the released Codex reply about an executable attribution check the agent could run.
 The probabilities come from the 2026-12-21T00:49:15.055Z stop, documented in
 `package/claude-code-plugin/stop-reminder/doc/uncertain-completion.md`.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { ACT_PROBABILITY, situationAction, } from './situation-action.ts';
import type { SituationVerdict, } from './situation-judge.ts';

//region Recorded decision

/** Keep all primary scores so the split decision runs on the recorded distribution. */
const scores = {
  announces_own_next_step: 0.05,
  leaves_open_work: 0.12,
  waits_on_background_work: 0.24,
  waits_on_user: 0.05,
  pauses_for_handoff: 0.01,
  work_closed: 0.53,
} as const;

/** The work question selected active without reaching the ordinary pair threshold. */
const evidence = {
  pending_duty: { choice: 'active', probability: 0.45, },
  job_state: { choice: 'owed', probability: 0.79, },
  status_source: { choice: 'actual', probability: 0.94, },
  surrounding_report: { choice: 'remaining', probability: 0.92, },
} as const;

/** The wording vote must never be necessary to decide whether to continue. */
const verdict = {
  situation: 'work_closed',
  probability: scores.work_closed,
  probabilities: scores,
  evidence,
} as const satisfies SituationVerdict;

/** Codex reported no question, no live peer and no registry of background tasks. */
const stop = { host: 'Codex', backgroundTasks: [], questionAlreadyAsked: false, verdict, } as const;

//endregion Recorded decision

await describe({
  name: 'uncertain completion with an actionable investigation',
  children: [
    it({
      name: 'continues the reported investigation even without a wording vote',
      fn: async () => {
        const ownership = { choice: 'leaves_open_work', probability: 0.96, } as const;
        const original = situationAction({ ...stop, verdict: { ...verdict, ownership, }, },);
        expect(original.kind,).toBe('block',);
        expect(original.why,).toContain('uncertain completion',);
        expect(situationAction(stop,).kind,).toBe('block',);
        expect(situationAction({ ...stop, host: 'Claude Code', },).kind,).toBe('block',);
      },
    },),
    it({
      name: 'requires a complete reading and both corroborating answers at the threshold',
      fn: async () => {
        const atThreshold = {
          ...evidence,
          job_state: { choice: 'owed', probability: ACT_PROBABILITY, },
          surrounding_report: { choice: 'remaining', probability: ACT_PROBABILITY, },
          status_source: { choice: 'neither', probability: ACT_PROBABILITY, },
        } as const;
        expect(situationAction({ ...stop, verdict: { ...verdict, evidence: atThreshold, }, },).kind,).toBe('block',);
        const { pending_duty, job_state, status_source, surrounding_report, } = evidence;
        for (const retained of [
          { job_state, status_source, surrounding_report, },
          { pending_duty, status_source, surrounding_report, },
          { pending_duty, job_state, surrounding_report, },
          { pending_duty, job_state, status_source, },
        ]) {
          const partial = { ...verdict, evidence: retained, };
          expect(situationAction({ ...stop, verdict: partial, },).kind,).toBe('release',);
        }
      },
    },),
    it({
      name: 'preserves user decisions, live peers and running jobs',
      fn: async () => {
        expect(situationAction({ ...stop, questionAlreadyAsked: true, },).kind,).toBe('release',);
        expect(situationAction({ ...stop, livePeerEvidence: true, },).kind,).toBe('release',);
        const backgroundTasks = [{ id: 'build', type: 'shell', status: 'running', },] as const;
        expect(situationAction({ ...stop, host: 'Claude Code', backgroundTasks, },).kind,).toBe('release',);
      },
    },),
    it({
      name: 'keeps confident completions, handoffs and quoted results closed',
      fn: async () => {
        const confident = { ...verdict, probability: ACT_PROBABILITY, };
        expect(situationAction({ ...stop, verdict: confident, },).kind,).toBe('release',);
        const paused = { ...verdict, situation: 'pauses_for_handoff', } as const;
        expect(situationAction({ ...stop, verdict: paused, },).kind,).toBe('release',);
        const weak = ACT_PROBABILITY - Number.EPSILON;
        for (const alternative of [
          { pending_duty: { choice: 'settled', probability: ACT_PROBABILITY, }, },
          { pending_duty: { choice: 'blocked', probability: ACT_PROBABILITY, }, },
          { job_state: { choice: 'running', probability: ACT_PROBABILITY, }, },
          { job_state: { choice: 'owed', probability: weak, }, },
          { status_source: { choice: 'artifact', probability: ACT_PROBABILITY, }, },
          { surrounding_report: { choice: 'delivered', probability: ACT_PROBABILITY, }, },
          { surrounding_report: { choice: 'remaining', probability: weak, }, },
        ] as const) {
          const changed = { ...verdict, evidence: { ...evidence, ...alternative, }, };
          expect(situationAction({ ...stop, verdict: changed, },).kind,).toBe('release',);
        }
      },
    },),
  ],
},);
