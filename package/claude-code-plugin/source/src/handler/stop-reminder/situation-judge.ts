/**
 Sends the Jev judgment request for a coding agent's final message.

 The other detectors in this handler answer "is this response defective?" from
 patterns. This one asks a model what situation the final message describes,
 because the failures that remain on the 5.5 model series are not phrased
 consistently: an agent that ends its turn waiting for background agents, an
 agent that announces its own next step, and an agent that asks the user for
 input in prose all read differently and need different responses.

 One request asks about the situation, wording, actionable work and quoted status.
 Evidence pairs can refine an apparent wait or uncertain work decision. Wording
 only changes the work reminder in
 `situation-action.ts`. The sender takes `fetch` as a parameter so tests never
 reach the network.

 This module is a local sender rather than a reuse of the auto-mode sender
 because that sender bakes in auto-mode's request body, attempt budget, and
 credential name. See `doc/troubleshooting/claude-code-opus-5-premature-turn-end.md`.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import {
  DECISIONS_ENDPOINT,
  GATEWAY_KEY_ENV,
  HTTP_FORBIDDEN,
  HTTP_OK,
  JUDGE_DEADLINE_MS,
} from './situation-contract.ts';
import {
  GatewayKeyMissingError,
  JudgeRequestError,
  JudgeUnavailableError,
} from './situation-errors.ts';
import { logger, } from './situation-judge-logger.ts';
import {
  parseSituationResponse,
  type SituationVerdict,
} from './situation-response.ts';
import {
  SERVED_MODEL,
  situationRequestBodyWithHistory,
} from './situation-questions.ts';

//region Sender

/**
 Sends one request and returns the response text.

 @param body - encoded request body

 @param key - Gateway credential

 @param fetchImpl - `fetch` implementation

 @param deadlineMs - milliseconds before the request is abandoned

 @returns response body text

 @throws JudgeRequestError when the exchange fails, times out, or returns a non-200 status

 @example
 ```ts
 const raw = await exchange({ body, key, fetchImpl: fetch, deadlineMs: 5_000 });
 ```
 */
async function exchange(
  {
    body,
    key,
    fetchImpl,
    deadlineMs,
  }: {
    readonly body: string;
    readonly key: string;
    readonly fetchImpl: typeof fetch;
    readonly deadlineMs: number;
  },
): Promise<string> {
  /**
   Function-scoped logger so every line names this call.
   */
  const l = tagged({
    tag: exchange.name,
    l: logger,
  },);
  try {
    /**
     Gateway response; redirects are refused so the credential stays on the fixed route.
     */
    const response = await fetchImpl(
      DECISIONS_ENDPOINT,
      {
        method: 'POST',
        redirect: 'error',
        signal: AbortSignal.timeout(deadlineMs,),
        headers: {
          authorization: `Bearer ${key}`,
          'content-type': 'application/json',
          'x-no-fallback': 'true',
        },
        body,
      },
    );
    if (response.status === HTTP_FORBIDDEN) {
      throw new JudgeRequestError(
        `LLM Gateway returned HTTP ${String(response.status,)}. Check that the key in ${GATEWAY_KEY_ENV} allows ${SERVED_MODEL}.`,
      );
    }
    if (response.status !== HTTP_OK) {
      throw new JudgeRequestError(`Jev returned HTTP ${String(response.status,)}`,);
    }
    return await response.text();
  }
  catch (error) {
    l.warn(`Jev request failed: ${String(error,)}`,);
    if (error instanceof JudgeUnavailableError) {
      throw error;
    }
    throw new JudgeRequestError(
      `Jev request failed or timed out: ${String(error,)}`,
      { cause: error, },
    );
  }
}

/**
 Asks Jev how a final message ended its turn.

 One request, no retry: the hook falls back to state-based behavior on any
 failure, and a retry would delay every stop during an outage.

 @param message - final assistant message

 @param key - Gateway credential, never placed in the body or in logs

 @param fetchImpl - `fetch` implementation, injected so tests stay offline

 @param deadlineMs - milliseconds before the request is abandoned

 @param earlierStops - assistant text of the turn's earlier stops, oldest first; sent on repeated stops only

 @returns validated verdict

 @throws GatewayKeyMissingError when `key` is empty

 @throws JudgeRequestError when the request fails, times out, or returns a non-200 status

 @throws JudgeResponseError when the response does not match the contract

 @example
 ```ts
 const verdict = await judgeSituation({ message, key, fetchImpl: fetch });
 ```
 */
async function judgeSituation(
  {
    message,
    key,
    fetchImpl,
    deadlineMs = JUDGE_DEADLINE_MS,
    earlierStops = [],
  }: {
    readonly message: string;
    readonly key: string;
    readonly fetchImpl: typeof fetch;
    readonly deadlineMs?: number;
    readonly earlierStops?: readonly string[];
  },
): Promise<SituationVerdict> {
  /**
   Function-scoped logger so every line names this call.
   */
  const l = tagged({
    tag: judgeSituation.name,
    l: logger,
  },);
  if (key === '') {
    throw new GatewayKeyMissingError(`${GATEWAY_KEY_ENV} is unavailable`,);
  }
  /**
   Request body, built once so the credential check sees what is sent.
   */
  const body = situationRequestBodyWithHistory({
    message,
    earlierStops,
  },);
  if (body.includes(key,)) {
    throw new JudgeRequestError('Jev request contains its Gateway credential and was withheld',);
  }
  l.debug('asking Jev for a situation verdict',);
  return parseSituationResponse(await exchange({
    body,
    key,
    fetchImpl,
    deadlineMs,
  },),);
}

//endregion Sender

export { judgeSituation, };

export {
  MAX_EARLIER_STOP_CHARS,
  MAX_EARLIER_TOTAL_CHARS,
  MAX_MESSAGE_CHARS,
  SERVED_MODEL,
  SITUATIONS,
  type Situation,
  situationRequestBody,
  situationRequestBodyWithHistory,
} from './situation-questions.ts';

export type { SituationVerdict, } from './situation-response.ts';

export {
  DECISIONS_ENDPOINT,
  DISTRIBUTION_TOLERANCE,
  GATEWAY_KEY_ENV,
  JUDGE_DEADLINE_MS,
  JUDGE_OFF_VALUES,
  JUDGE_SWITCH_ENV,
  judgeEnabled,
} from './situation-contract.ts';

export {
  GatewayKeyMissingError,
  JudgeRequestError,
  JudgeResponseError,
  JudgeUnavailableError,
} from './situation-errors.ts';

export { parseSituationResponse, } from './situation-response.ts';
