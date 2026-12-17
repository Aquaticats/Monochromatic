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

//region Public API

export type {
  SituationAction,
  SituationState,
} from './situation-action-core.ts';

export {
  ACTIONS,
  ACT_PROBABILITY,
  SPLIT_BLOCK_PROBABILITY,
} from './situation-action-core.ts';

export { situationAction, } from './situation-action-decision.ts';

export { primaryAction, } from './situation-action-decision.ts';

//endregion Public API
