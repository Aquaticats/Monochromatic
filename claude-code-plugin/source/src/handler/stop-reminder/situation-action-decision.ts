/**
 Choosing the stop decision from Jev's primary verdict and its paired evidence checks. @module
 */

import type {
  Situation,
  SituationVerdict,
} from './situation-judge.ts';
import type { StopHost, } from './stop-host.ts';
import type { BackgroundTask, } from '@monochromatic-dev/claude-code-plugin-hook-type/ts';
import { hasRunningBackgroundTask, } from './continuation-progress.ts';
import {
  ACT_PROBABILITY,
  ACTIONS,
  BLOCKING_LABELS,
  blockReason,
  SPLIT_BLOCK_PROBABILITY,
  type BlockingLabel,
  type SituationAction,
  type SituationState,
} from './situation-action-core.ts';

//region Choosing the decision

/**
 Whole-percent value of a probability, so a sum such as 0.8999999999999999 compares as the 0.9 it stands for.

 @param probability - probability between zero and one

 @returns the probability as a whole percent

 @example
 ```ts
 wholePercent(0.3 + 0.3 + 0.3); // 90
 ```
 */
function wholePercent(probability: number,): number {
  return Math.round(probability * 100,);
}

/**
 Labels that block in the current hook state.

 A wait on the user does not block when the question tool already asked, so it neither blocks alone
 nor adds to the mass of a split verdict then.

 @param questionAlreadyAsked - whether the question tool already asked: its call is open, or the script limit just closed it

 @returns the always-blocking labels that apply, in tie-break order

 @example
 ```ts
 blockingLabelsFor(true); // ['announces_own_next_step', 'leaves_open_work']
 ```
 */
function blockingLabelsFor(questionAlreadyAsked: boolean,): readonly BlockingLabel[] {
  return questionAlreadyAsked
    ? BLOCKING_LABELS.filter(function blocksWhileAsked(label,) {
      return label !== 'waits_on_user';
    },)
    : BLOCKING_LABELS;
}

/**
 Finds the blocking label with the largest probability.

 @param probabilities - Jev's probability for every label

 @param labels - blocking labels that apply, in tie-break order; never empty

 @returns the largest of those labels, the first of them on a tie

 @example
 ```ts
 largestBlockingLabel({ probabilities: { ...scores, waits_on_user: 0.54, leaves_open_work: 0.37 }, labels: BLOCKING_LABELS }); // 'waits_on_user'
 ```
 */
function largestBlockingLabel(
  {
    probabilities,
    labels,
  }: {
    readonly probabilities: SituationVerdict['probabilities'];
    readonly labels: readonly BlockingLabel[];
  },
): BlockingLabel {
  return labels.reduce(function larger(
    best,
    label,
  ) {
    return (probabilities[label] > probabilities[best]) ? label : best;
  },);
}

/**
 Refine an existing work block. The wording question has no authority to block a release,
 override a question to the user or redirect a background wait.

 @param action - decision reached before applying the optional wording answer

 @param label - primary or split label that supplied the original feedback

 @param host - preserves the applicable question tool

 @param ownership - wording preference if the second answer was available

 @returns original decision with a more specific work reminder when supported

 @example
 ```ts
 withWorkWording({ action, label, host, ownership: verdict.ownership });
 ```
 */
function withWorkWording({
  action,
  label,
  host,
  ownership,
}: {
  readonly action: SituationAction;
  readonly label: Situation;
  readonly host: StopHost;
  readonly ownership: SituationVerdict['ownership'];
},): SituationAction {
  if ((action.kind !== 'block') || (ownership === undefined)
    || (ownership.probability < ACT_PROBABILITY)
    || (ownership.choice === label))
    return action;
  if ((label !== 'announces_own_next_step') && (label !== 'leaves_open_work'))
    return action;
  return {
    kind: action.kind,
    why: `${action.why} (work reminder ${ownership.choice})`,
    reason: blockReason({
      label: ownership.choice,
      host,
    },),
  };
}

/**
 Chooses the initial action from the primary verdict and host state.

 A verdict whose top label is under the cutoff releases, unless the always-blocking labels together reach
 {@link SPLIT_BLOCK_PROBABILITY}: Jev is then sure the stop is premature and only unsure which kind, so the stop
 starts with the largest blocking label's reason. Only the two work reasons can be refined by the wording answer.

 @param verdict - validated Jev reading

 @param backgroundTasks - `background_tasks` from the `Stop` event

 @param questionAlreadyAsked - whether the question tool already asked: its call is open, or the script limit just closed it

 @param livePeerEvidence - whether the current turn's transcript proves a live peer session

 @param replySpeaksOfPeer - whether the final message speaks of another session

 @returns action with a reason that names why, for the verdict log

 @example
 ```ts
 primaryAction({ verdict, backgroundTasks: [] }).kind; // 'block'
 ```
 */
export function primaryAction(
  {
    verdict,
    host = 'Claude Code',
    backgroundTasks,
    questionAlreadyAsked = false,
    livePeerEvidence = false,
    replySpeaksOfPeer = false,
  }: {
    readonly verdict: SituationVerdict;
    readonly host?: StopHost;
    readonly backgroundTasks: readonly BackgroundTask[];
    readonly questionAlreadyAsked?: boolean;
    readonly livePeerEvidence?: boolean;
    readonly replySpeaksOfPeer?: boolean;
  },
): SituationAction {
  if (verdict.probability < ACT_PROBABILITY) {
    /**
     Labels that block in this hook state.
     */
    const labels = blockingLabelsFor(questionAlreadyAsked,);
    /**
     Combined probability of the labels that block whatever the background state.
     */
    const blockingMass = labels.reduce(
      function sum(
        running,
        label,
      ) {
        return running + verdict.probabilities[label];
      },
      0,
    );
    if (wholePercent(blockingMass,) >= wholePercent(SPLIT_BLOCK_PROBABILITY,)) {
      /**
       Label whose reason the split verdict borrows.
       */
      const largest = largestBlockingLabel({
        probabilities: verdict.probabilities,
        labels,
      },);
      return withWorkWording({
        label: largest,
        host,
        ownership: verdict.ownership,
        action: {
          kind: 'block',
          why: `blocking labels together ${blockingMass.toFixed(2,)} with none at ${String(ACT_PROBABILITY,)}; largest ${largest}`,
          reason: blockReason({
            label: largest,
            host,
          },),
        },
      },);
    }
    return {
      kind: 'release',
      why: `probability ${String(verdict.probability,)} for ${verdict.situation} is below ${String(ACT_PROBABILITY,)}`,
    };
  }
  return withWorkWording({
    label: verdict.situation,
    host,
    ownership: verdict.ownership,
    action: ACTIONS[verdict.situation]({
      host,
      backgroundTasks,
      questionAlreadyAsked,
      livePeerEvidence,
      replySpeaksOfPeer,
    },),
  },);
}

/**
 Apply the owner's paired checks after the ordinary stop policy.

 A supported quoted status can release only an otherwise unsupported Claude wait.
 A work pair can recover a missed obligation from an uncertain work release
 or an apparent wait. An uncertain completion needs a separate check for unfinished work.
 A conflict leaves the original host decision intact.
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
   Retain the current host's question tool on a rescued work block.
   */
  const {
    verdict,
    host = 'Claude Code',
    backgroundTasks,
  } = input;
  /**
   Preserve user decisions, confident completions and deliberate handoffs.
   */
  const {
    situation,
    evidence,
    stepDependency,
  } = verdict;
  /**
   When the host reports a running job, a work block whose next step depends on that job is a wait. The
   measured 0.60 threshold is in `package/claude-code-plugin/stop-reminder/doc/running-job-step-dependency.md`.
   */
  if ((stepDependency?.choice === 'dependent')
    && (stepDependency.probability >= ACT_PROBABILITY)
    && hasRunningBackgroundTask(backgroundTasks,)
    && ((situation === 'announces_own_next_step') || (situation === 'waits_on_background_work')))
    return {
      kind: 'release',
      why: `next step depends on a running job (dependency ${String(stepDependency.probability,)})`,
    };
  /**
   The original host decision is also the fallback when neither pair wins.
   */
  const action = primaryAction(input,);
  if (evidence === undefined)
    return action;
  /**
   What the reply needs from the user. Steps the user carries out by hand leave nothing to ask, so telling the agent
   to put up a question is wrong there. Only a confident wait on the user is released; a split verdict keeps its block.
   See `package/claude-code-plugin/stop-reminder/doc/steps-the-user-carries-out.md`.
   */
  const { user_need: need, } = evidence;
  if ((situation === 'waits_on_user')
    && (action.kind === 'block')
    && (verdict.probability >= ACT_PROBABILITY)
    && (need?.choice === 'own_steps')
    && (need.probability >= ACT_PROBABILITY))
    return {
      kind: 'release',
      why: `gave steps for the user to carry out and needs no answer (${String(need.probability,)})`,
    };
  /**
   A quoted status exception can only apply to this label.
   */
  const wait = situation === 'waits_on_background_work';
  /**
   A weak completion can conceal the next step of the current investigation.
   */
  const uncertainCompletion = (situation === 'work_closed') && (verdict.probability < ACT_PROBABILITY);
  if ((!wait)
    && (!uncertainCompletion)
    && (situation !== 'announces_own_next_step')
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
  // Do not reopen a possible wait, user decision or quoted example.
  if (uncertainCompletion
    && (input.questionAlreadyAsked
      || (input.livePeerEvidence === true)
      || hasRunningBackgroundTask(backgroundTasks,)
      || (status === undefined)
      || (status.choice === 'artifact')))
    return action;
  /**
   Require strong evidence that the report is unfinished for an uncertain completion.
   Ordinary work and wait decisions still require strong support for the active duty itself.
   See `package/claude-code-plugin/stop-reminder/doc/uncertain-completion.md`.
   */
  const supported = uncertainCompletion
    ? (report?.choice === 'remaining') && (report.probability >= ACT_PROBABILITY)
    : (duty !== undefined) && (duty.probability >= ACT_PROBABILITY);
  /**
   Both checks require an active duty and a concrete action available now.
   */
  const actionable = (duty?.choice === 'active')
    && supported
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
      why: uncertainCompletion
        ? 'uncertain completion with an active duty, remaining work and an action available now'
        : `actionable work with no required running job (primary: ${situation})`,
      reason: blockReason({
        label,
        host,
      },),
    },
  },);
}

//endregion Choosing the decision
