/**
 Constants shared by the Advisor core.
 
 @module
 */

import type { AdvisorRequestRecovery, } from './operation-types.ts';

//region Extension identity

/**
 Tool name exposed to the primary model.
 */
export const ADVISOR_TOOL_NAME = 'advisor';

/**
 Human-readable custom message type for manual Advisor command output.
 */
export const ADVISOR_MESSAGE_TYPE = 'pi-advisor.review';

/**
 Durable failed-operation metadata, excluded from model context and duplicate usage totals.
 */
export const ADVISOR_OPERATION_TYPE = 'pi-advisor.operation';

/**
 File name used for global and project extension configuration.
 */
export const CONFIG_FILE_NAME = 'pi-advisor.json';

//endregion Extension identity

//region Recovery reasons

/**
 Recovery reason of an attempt's first request.

 Named here so no record leaves a reader to infer it from an absent field.
 */
export const ADVISOR_INITIAL_RECOVERY: AdvisorRequestRecovery = 'initial';

/**
 Recovery reason of an endpoint asked again one reasoning step down.

 A successful answer that carried no visible text is retried this way, because
 repeating the identical request is what issue 412 asks Advisor not to do.
 */
export const ADVISOR_NO_TEXT_RECOVERY: AdvisorRequestRecovery = 'no-text-lower-reasoning';

/**
 Recovery reason of a request sent again with evidence short enough for a refusal.
 */
export const ADVISOR_SIZE_REFUSAL_RECOVERY: AdvisorRequestRecovery = 'size-refusal';

//endregion Recovery reasons

//region Defaults

/**
 Default total Advisor operation deadline in milliseconds.
 */
export const DEFAULT_TIMEOUT_MS = 600_000;

/**
 Default post-success collection grace, capped by the original operation deadline.
 */
export const DEFAULT_COLLECTION_GRACE_MS = 30_000;

/**
 Largest millisecond timer supported without overflow to a one-millisecond Node timer.

 Node.js 26.13.1's timers documentation, in the section
 "setTimeout(callback[, delay[, ...args]])", read 2026-11-30:
 "When delay is larger than 2147483647 or less than 1 or NaN, the delay will be set to 1."
 https://nodejs.org/api/timers.html#settimeoutcallback-delay-args:~:text=When%20delay%20is%20larger%20than%202147483647
 */
export const MAX_ADVISOR_TIMER_MS = 2_147_483_647;

/**
 Default maximum output tokens requested from the advisor model.
 */
export const DEFAULT_MAX_ADVISOR_OUTPUT_TOKENS = 32_000;

/**
 Latest user prompt excerpt length shown in details and status output.
 */
export const LATEST_USER_EXCERPT_CHARS = 240;

//endregion Defaults
