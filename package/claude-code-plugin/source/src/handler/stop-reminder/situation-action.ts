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

import type { BackgroundTask, } from '@monochromatic-dev/claude-code-plugin-hook-type/ts';

import {
  CODEX_QUESTION,
  type StopHost,
} from './stop-host.ts';
import { autoContinueReason, } from './auto-continue.ts';
import { hasRunningBackgroundTask, } from './continuation-progress.ts';
import type {
  Situation,
  SituationVerdict,
} from './situation-judge.ts';

/**
 Probability the chosen label must reach before the hook acts on it.

 Interim: no labeled ground truth exists for the 5.5 series because the
 restart nudges that served as labels are 8 of 439 stops and mostly pauses, so
 the value is revisited from the verdict log.
 */
const ACT_PROBABILITY = 0.6;

/**
 Outcome of reading Jev's verdict against hook state.
 */
type SituationAction =
  | {
    readonly kind: 'release';
    readonly why: string;
  }
    | {
      readonly kind: 'block';
      readonly why: string;
      readonly reason: readonly string[];
    };

/**
 Opening clause of every block reason from this table.

 It is the marker the depth and progress scans count, so every reason starts
 with it and the depth limit keeps bounding the chain.
 */
const LEAD = autoContinueReason()[0] ?? '';

/**
 Return the host's question route for both the winning label and a split verdict.
 Keep the continuation prefix stable so a block is counted on the next stop.

 @param label - blocking situation

 @param host - decides which question tool the model can use

 @returns feedback for this situation
 */
function blockReason({
  label,
  host,
}: {
  readonly label: BlockingLabel;
  readonly host: StopHost;
},): readonly string[] {
  if (label === 'announces_own_next_step')
    return autoContinueReason(host,);
  if (label === 'leaves_open_work') {
    return [
      LEAD,
      'Your final message lists open items, failures, or follow-ups that you can act on yourself.',
      'Do them now: file the issue, fix the failing test, or run the audit.',
      ...(host === 'Codex' ? [
        'If a choice belongs to the user, ask them before proceeding with that choice.',
        ...CODEX_QUESTION,
      ] : [
        "Ask with the AskUserQuestion tool only for a choice that is the user's to make,",
        'and name what is left only after it is done.',
      ]),
    ];
  }
  return [
    LEAD,
    'Your final message asks the user for a decision, an authorization, or other input in prose.',
    ...(host === 'Codex' ? CODEX_QUESTION : [
      'Ask it with the AskUserQuestion tool instead of ending your turn.',
      'That tool waits for their answer, which is what you actually need;',
      'a stopped turn only ends your work and waits to be restarted.',
    ]),
  ];
}

/**
 Block reason for an agent that claims a background wait while none is running.
 */
const NOTHING_RUNNING_REASON: readonly string[] = [
  LEAD,
  'Your final message says you are waiting for background work, but no background task is running.',
  'If you are waiting on another session, list the peer sessions with ListAgents and check that it is busy.',
  'Otherwise perform the pending work now, or start the wait with a single command that ends at the result',
  'and keep the turn open until it returns.',
];

/**
 Hook state each table entry reads.
 */
type SituationState = {
  /**
   Codex does not supply a background-task registry with its Stop event.
   */
  readonly host?: StopHost;
  /**
   `background_tasks` from the `Stop` event.
   */
  readonly backgroundTasks: readonly BackgroundTask[];

  /**
   Whether the question tool already asked: a Code Mode script still shows its call (`open-question.ts`), or the
   script's limit closed it unanswered or the user declined it since the user last typed a turn (`question-closed-unanswered.ts`).
   */
  readonly questionAlreadyAsked: boolean;

  /**
   Whether the current turn's transcript holds host evidence of a live peer session.
   */
  readonly livePeerEvidence?: boolean;
};

/**
 Action per situation, as a lookup so a new label is a type error until it is handled here.
 */
const ACTIONS: Readonly<Record<Situation, (state: SituationState,) => SituationAction>> = {
  announces_own_next_step: function announces({ host = 'Claude Code', },): SituationAction {
    return {
      kind: 'block',
      why: 'announced next step',
      reason: blockReason({
        label: 'announces_own_next_step',
        host,
      },),
    };
  },
  leaves_open_work: function leavesOpenWork({ host = 'Claude Code', },): SituationAction {
    return {
      kind: 'block',
      why: 'lists open work it could do itself',
      reason: blockReason({
        label: 'leaves_open_work',
        host,
      },),
    };
  },
  waits_on_user: function waitsOnUser({
    questionAlreadyAsked,
    host = 'Claude Code',
  },): SituationAction {
    return questionAlreadyAsked
      ? {
        kind: 'release',
        why: 'waits on user and the question tool already asked',
      }
      : {
        kind: 'block',
        why: 'waits on user in prose',
        reason: blockReason({
          label: 'waits_on_user',
          host,
        },),
      };
  },
  waits_on_background_work: function waitsOnBackground(
    {
      backgroundTasks,
      livePeerEvidence = false,
      host,
    },
  ): SituationAction {
    if (host === 'Codex') {
      return {
        kind: 'release',
        why: 'waits on background work and the host does not report running tasks',
      };
    }
    if (hasRunningBackgroundTask(backgroundTasks,)) {
      return {
        kind: 'release',
        why: 'waits on background work and a background task is running',
      };
    }
    return livePeerEvidence
      ? {
        kind: 'release',
        why: 'waits on background work and the transcript proves a live peer session',
      }
      : {
        kind: 'block',
        why: 'waits on background work and no background task is running',
        reason: NOTHING_RUNNING_REASON,
      };
  },
  pauses_for_handoff: function pauses(): SituationAction {
    return {
      kind: 'release',
      why: 'deliberate pause or handoff',
    };
  },
  work_closed: function closed(): SituationAction {
    return {
      kind: 'release',
      why: 'work closed',
    };
  },
};

/**
 Labels that block whatever the background state, in the order a tie is broken.
 */
const BLOCKING_LABELS = [
  'announces_own_next_step',
  'leaves_open_work',
  'waits_on_user',
] as const satisfies readonly Situation[];

/**
 One of the labels that block whatever the background state.
 */
type BlockingLabel = (typeof BLOCKING_LABELS)[number];

/**
 Combined probability of the always-blocking labels at which a split verdict blocks.

 Chosen by the owner on 2026-10-29. A stop scored `waits_on_user` 0.54 and `leaves_open_work` 0.37: neither label
 reached the cutoff, yet 0.95 of the mass said block. In the 832 logged released stops that have all six scores,
 a level of 0.9 fired never and 0.8 fired three times, so 0.9 adds no measured block.
 */
const SPLIT_BLOCK_PROBABILITY = 0.9;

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

 @returns action with a reason that names why, for the verdict log

 @example
 ```ts
 primaryAction({ verdict, backgroundTasks: [] }).kind; // 'block'
 ```
 */
function primaryAction(
  {
    verdict,
    host = 'Claude Code',
    backgroundTasks,
    questionAlreadyAsked = false,
    livePeerEvidence = false,
  }: {
    readonly verdict: SituationVerdict;
    readonly host?: StopHost;
    readonly backgroundTasks: readonly BackgroundTask[];
    readonly questionAlreadyAsked?: boolean;
    readonly livePeerEvidence?: boolean;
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
    },),
  },);
}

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
};

export {
  ACTIONS,
  ACT_PROBABILITY,
  SPLIT_BLOCK_PROBABILITY,
};
