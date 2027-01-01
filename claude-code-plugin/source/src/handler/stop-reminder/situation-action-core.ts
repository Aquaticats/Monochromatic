/**
 The situation-to-action table and its state: the blocking labels, the action per situation, and
 the block reasons each situation carries. @module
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
} from './situation-judge.ts';

//region Action table

/**
 Probability the chosen label must reach before the hook acts on it.

 Interim: no labeled ground truth exists for the 5.5 series because the
 restart nudges that served as labels are 8 of 439 stops and mostly pauses, so
 the value is revisited from the verdict log. The running-job step-dependency
 answer uses the same 0.60 threshold; measured before and after on real stops in
 `package/claude-code-plugin/stop-reminder/doc/running-job-step-dependency.md`.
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

 @example
 ```ts
 blockReason({ label: 'announces_own_next_step', host: 'Claude Code' });
 ```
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
  'If you are waiting on another session, list the peer sessions with ListAgents, check that it is busy,',
  'and name it in your message.',
  'If a run should be going, look at its output: it may have failed to start.',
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

  /**
   Whether the final message speaks of another session (`live-peer-session-evidence.ts`).
   Only then can its wait be a wait on that peer.
   */
  readonly replySpeaksOfPeer?: boolean;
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
      replySpeaksOfPeer = false,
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
    if (livePeerEvidence && replySpeaksOfPeer) {
      return {
        kind: 'release',
        why: 'waits on background work, speaks of another session, and the transcript proves a live peer session',
      };
    }
    return {
      kind: 'block',
      why: livePeerEvidence
        ? 'waits on background work, no background task is running, and the live peer session is not mentioned'
        : 'waits on background work and no background task is running',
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
 One of the labels that block whatever the background state.
 */
type BlockingLabel = 'announces_own_next_step' | 'leaves_open_work' | 'waits_on_user';

/**
 Labels that block whatever the background state, in the order a tie is broken.
 */
const BLOCKING_LABELS: readonly BlockingLabel[] = [
  'announces_own_next_step',
  'leaves_open_work',
  'waits_on_user',
];

/**
 Combined probability of the always-blocking labels at which a split verdict blocks.

 Chosen by the owner on 2026-10-29. A stop scored `waits_on_user` 0.54 and `leaves_open_work` 0.37: neither label
 reached the cutoff, yet 0.95 of the mass said block. In the 832 logged released stops that have all six scores,
 a level of 0.9 fired never and 0.8 fired three times, so 0.9 adds no measured block.
 */
const SPLIT_BLOCK_PROBABILITY = 0.9;

//endregion Action table

export {
  ACT_PROBABILITY,
  ACTIONS,
  BLOCKING_LABELS,
  blockReason,
  NOTHING_RUNNING_REASON,
  SPLIT_BLOCK_PROBABILITY,
  type BlockingLabel,
  type SituationAction,
  type SituationState,
};
