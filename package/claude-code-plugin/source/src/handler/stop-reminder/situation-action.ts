/**
 Maps Jev's reading of a final message to a stop decision.

 The situation selects the usual action for this host. A question belongs in
 the host's question tool. A wait releases when a job is running, the current
 turn's transcript proves a live peer session, or the host supplies no task
 registry. Corroborating answers can distinguish a quoted wait from an actual
 dependency and identify independently actionable work.

 A wait on the user is released, and leaves the split-verdict mass, when the question tool already asked:
 a Code Mode script still shows a question tool call (`open-question.ts`), or the limit of the script that asked
 closed it unanswered or the user declined it since the user last typed a turn (`question-closed-unanswered.ts`). Routing the question through
 `AskUserQuestion` again is wrong in both: the first repeats what is on screen, the second waits out the limit again.

 Pure by construction; the handler supplies every input.

 @module
 */

import type { SituationVerdict, } from './situation-judge.ts';
import {
  ACT_PROBABILITY,
  type SituationAction,
  type SituationState,
  blockReason,
  primaryAction,
  withWorkWording,
} from './situation-action-policy.ts';

/**
 Apply the owner's paired checks after the ordinary stop policy.

 A supported quoted status can release only an otherwise unsupported Claude wait.
 A work pair can recover a missed obligation only from an uncertain work release
 or an apparent wait. A conflict leaves the original host decision intact.
 See `package/claude-code-plugin/stop-reminder/doc/additional-stop-questions.md`.

 @param input - original host state and the validated answers about this reply

 @returns stop decision with its explanation for the verdict log

 @example
 ```ts
 situationAction({ verdict, backgroundTasks: [] });
 ```
 */
export function situationAction(input: SituationState & { readonly verdict: SituationVerdict },): SituationAction {
  /**
   The original host decision is also the fallback when neither pair wins.
   */
  const action = primaryAction(input,);
  /**
   Retain the current host's question tool on a rescued work block.
   */
  const {
    verdict,
    host = 'Claude Code',
  } = input;
  /**
   User decisions, completed work and handoffs stay outside both checks.
   */
  const {
    situation,
    evidence,
  } = verdict;
  if (evidence === undefined)
    return action;
  /**
   A quoted status exception can only apply to this label.
   */
  const wait = situation === 'waits_on_background_work';
  if ((!wait) && (situation !== 'announces_own_next_step')
    && (situation !== 'leaves_open_work'))
    return action;
  /**
   The Gateway can refuse each answer separately.
   */
  const {
    pending_duty: duty,
    job_state: job,
    status_source: status,
    surrounding_report: report,
  } = evidence;
  /**
   Both the duty and the ability to act now must be supported.
   */
  const actionable = (duty?.choice === 'active') && (duty.probability >= ACT_PROBABILITY)
    && (job?.choice === 'owed')
    && (job.probability >= ACT_PROBABILITY);
  /**
   A quoted status alone gives no indication that the work is finished.
   */
  const quotedResult = (status?.choice === 'artifact') && (status.probability >= ACT_PROBABILITY)
    && (report?.choice === 'delivered')
    && (report.probability >= ACT_PROBABILITY);
  if (actionable === quotedResult)
    return action;
  if (quotedResult) {
    // A low primary probability may still mean a split block. A quoted status cannot cancel one.
    if (wait && (verdict.probability >= ACT_PROBABILITY)
      && (action.kind === 'block'))
      return {
        kind: 'release',
        why: 'quoted status in a finished report, no actual wait',
      };
    return action;
  }
  if (action.kind !== 'release')
    return action;
  /**
   Only an existing work decision may use the wording vote.
   */
  const label = 'leaves_open_work' as const;
  return withWorkWording({
    host,
    label,
    ownership: verdict.ownership,
    action: {
      kind: 'block',
      why: `actionable work with no required running job (primary: ${situation})`,
      reason: blockReason({
        label,
        host,
      },),
    },
  },);
}

export type {
  SituationAction,
  SituationState,
} from './situation-action-policy.ts';

export {
  ACTIONS,
  ACT_PROBABILITY,
  SPLIT_BLOCK_PROBABILITY,
} from './situation-action-policy.ts';
