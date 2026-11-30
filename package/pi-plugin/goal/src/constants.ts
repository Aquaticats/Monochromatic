/**
 Goal extension constants.
 
 @module
 */

/**
 Custom entry type for immutable goal state events.
 */
const GOAL_STATE_ENTRY_TYPE = 'goal:state';

/**
 Terminal diagnostic custom entry type for reviewer exhaustion.
 */
const GOAL_REVIEW_UNAVAILABLE_ENTRY_TYPE = 'goal:review-unavailable';

/**
 Human-only durable completion entry type.
 */
const GOAL_COMPLETION_ENTRY_TYPE = 'goal:completion';

/**
 Custom message type for task-only kickoff and continuation context.
 */
const GOAL_MESSAGE_TYPE = 'goal';

/**
 Footer status key owned by goal extension.
 */
const GOAL_STATUS_KEY = 'goal';

/**
 Maximum normalized objective length.
 */
const MAX_OBJECTIVE_LENGTH = 4_000;

/**
 Maximum displayed objective graphemes in footer.
 */
const MAX_FOOTER_OBJECTIVE_GRAPHEMES = 10;

/**
 Graphemes retained before truncation ellipsis.
 */
const TRUNCATED_FOOTER_OBJECTIVE_GRAPHEMES = 9;

/**
 Direct reviewer timeout for one candidate attempt.
 */
const REVIEW_TIMEOUT_MS = 10_000;

/**
 Stable direct usage diagnostic for rejected command forms.
 */
const GOAL_USAGE = 'Usage: /goal <objective> or /goal clear';

export {
  GOAL_COMPLETION_ENTRY_TYPE,
  GOAL_MESSAGE_TYPE,
  GOAL_REVIEW_UNAVAILABLE_ENTRY_TYPE,
  GOAL_STATE_ENTRY_TYPE,
  GOAL_STATUS_KEY,
  GOAL_USAGE,
  MAX_FOOTER_OBJECTIVE_GRAPHEMES,
  MAX_OBJECTIVE_LENGTH,
  REVIEW_TIMEOUT_MS,
  TRUNCATED_FOOTER_OBJECTIVE_GRAPHEMES,
};
