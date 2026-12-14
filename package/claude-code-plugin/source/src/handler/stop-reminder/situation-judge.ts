/**
 Jev judgment of how a coding agent's turn ended.

 The other detectors in this handler answer "is this response defective?" from
 patterns. This one asks a model what situation the final message describes,
 because the failures that remain on the 5.5 model series are not phrased
 consistently: an agent that ends its turn waiting for background agents, an
 agent that announces its own next step, and an agent that asks the user for
 input in prose all read differently and need different responses.

 One request asks about the situation and the agent's wording. Only the situation
 decides whether to block. The wording can refine which work reminder the agent gets in
 `situation-action.ts`. The sender takes `fetch` as a parameter so tests never
 reach the network.

 This module is a local sender rather than a reuse of the auto-mode sender
 because that sender bakes in auto-mode's request body, attempt budget, and
 credential name. See `doc/troubleshooting/claude-code-opus-5-premature-turn-end.md`.

 @module
 */

import {
  ANSWER_COUNT,
  MAX_EARLIER_STOP_CHARS,
  MAX_EARLIER_TOTAL_CHARS,
  MAX_MESSAGE_CHARS,
  OWNERSHIP_QUESTION,
  QUESTION_NAME,
  REQUESTED_MODEL,
  SERVED_MODEL,
  SITUATIONS,
  type Situation,
  WORK_LABELS,
  type WorkLabel,
  situationRequestBody,
  situationRequestBodyWithHistory,
} from './situation-questions.ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

/**
 Module logger for the Jev sender.
 */
const logger = tagged({ tag: 'stop-reminder-judge', },);

//region Contract

/**
 Gateway route serving the Decisions API.
 */
const DECISIONS_ENDPOINT = 'https://api.llmgateway.io/v1/decisions' as const;

/**
 Environment variable holding the Gateway credential for this hook.
 */
const GATEWAY_KEY_ENV = 'STOP_REMINDER_LLMGATEWAY_API_KEY' as const;

/**
 Keep the original switch name so existing user and project opt-outs still apply to Jev.

 Any of {@link JUDGE_OFF_VALUES} turns the check off and leaves the state-based
 behavior; anything else, including unset, leaves it on.
 */
const JUDGE_SWITCH_ENV = 'MONOCHROMATIC_STOP_LUNA' as const;

/**
 Values of {@link JUDGE_SWITCH_ENV} that turn the model check off.
 */
const JUDGE_OFF_VALUES: ReadonlySet<string> = new Set([
  '0',
  'false',
  'no',
  'off',
],);

/**
 Reports whether the model check is on, given one already-read setting.

 @param rawSetting - value of {@link JUDGE_SWITCH_ENV}, or the empty string

 @returns `false` only for a value in {@link JUDGE_OFF_VALUES}

 @example
 ```ts
 judgeEnabled('off'); // false
 judgeEnabled(''); // true
 ```
 */
function judgeEnabled(rawSetting: string,): boolean {
  return !JUDGE_OFF_VALUES.has(rawSetting.trim()
    .toLowerCase(),);
}

/**
 Status code of a successful Decisions response.
 */
const HTTP_OK = 200;

/**
 The gateway refused Jev with this status until the stop key allowed the serving version.
 */
const HTTP_FORBIDDEN = 403;

/**
 Milliseconds before a request is abandoned and the hook falls back.

 Matches the five-second deadline the auto-mode experiments used; measured
 requests there took 1.2 to 2.1 seconds and 413 milliseconds at the median here.
 */
const JUDGE_DEADLINE_MS = 5_000;

/**
 Largest accepted gap between the probabilities' sum and one.

 Responses round each probability to two decimals, so each label can drift by
 up to 0.005 from a true sum of one; the tolerance covers every label drifting the same way.
 */
const DISTRIBUTION_TOLERANCE = 0.05;

//endregion Contract

//region Errors

/**
 Jev could not produce a usable verdict.

 All failures fall back to evidence about pending tasks. Missing keys are reported to the
 desktop once per session. A failed request keeps the normal inline warning.
 */
class JudgeUnavailableError extends Error {
  /**
   Class name, kept readable after bundling.
   */
  public override readonly name: string = 'JudgeUnavailableError';
}

/**
 No credential was available to send.
 */
class GatewayKeyMissingError extends JudgeUnavailableError {
  /**
   Class name, kept readable after bundling.
   */
  public override readonly name: string = 'GatewayKeyMissingError';
}

/**
 The request failed in transit, timed out, or returned a non-success status.
 */
class JudgeRequestError extends JudgeUnavailableError {
  /**
   Class name, kept readable after bundling.
   */
  public override readonly name: string = 'JudgeRequestError';
}

/**
 The response did not match the contract.
 */
class JudgeResponseError extends JudgeUnavailableError {
  /**
   Class name, kept readable after bundling.
   */
  public override readonly name: string = 'JudgeResponseError';
}

//endregion Errors

//region Response

/**
 Jev's validated reading of one message.
 */
type SituationVerdict = {
  /**
   Optional evidence for choosing between the two work reminders.
   */
  readonly ownership?: {
    readonly choice: WorkLabel;
    readonly probability: number;
  };
  /**
   Label Jev chose.
   */
  readonly situation: Situation;

  /**
   Probability Jev assigned to the chosen label.

   Not the response's separate `confidence` field, which auto-mode records as
   independent and does not admit on.
   */
  readonly probability: number;

  /**
   Probability for every label, kept for the verdict log.
   */
  readonly probabilities: Readonly<Record<Situation, number>>;
};

/**
 Narrows a value to a plain object.

 @param value - parsed JSON node

 @returns whether `value` is a non-null, non-array object

 @example
 ```ts
 isRecord({ a: 1 }); // true
 ```
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Narrows a string to a known situation label.

 @param value - candidate label

 @returns whether `value` is one of {@link SITUATIONS}

 @example
 ```ts
 isSituation('work_closed'); // true
 ```
 */
function isSituation(value: unknown,): value is Situation {
  return SITUATIONS.some(function matches(situation,) {
    return situation === value;
  },);
}

/**
 Reads one probability entry, rejecting values outside zero through one.

 @param entry - parsed `probabilities` element

 @returns label and probability

 @throws JudgeResponseError when the entry is malformed

 @example
 ```ts
 probabilityEntry({ value: 'work_closed', probability: 0.9 }); // ['work_closed', 0.9]
 ```
 */
function probabilityEntry(entry: unknown,): readonly [
  Situation,
  number,
] {
  if (!isRecord(entry,)) {
    throw new JudgeResponseError('Jev probability entry is not an object',);
  }
  /**
   Label and score pulled from the entry for checking.
   */
  const {
    value,
    probability,
  } = entry;
  if ((!isSituation(value,)) || ((typeof probability) !== 'number')
    || (probability < 0)
    || (probability > 1)) {
    throw new JudgeResponseError('Jev probability entry names an unknown label or a score outside zero through one',);
  }
  return [
    value,
    probability,
  ];
}

/**
 Parses a response body as JSON.

 @param raw - response body text

 @returns parsed JSON

 @throws JudgeResponseError when the body is not JSON

 @example
 ```ts
 parseJson('{}'); // {}
 ```
 */
function parseJson(raw: string,): unknown {
  try {
    return JSON.parse(raw,);
  }
  catch (error) {
    tagged({
      tag: parseJson.name,
      l: logger,
    },)
      .warn(`Jev response body is not JSON: ${String(error,)}`,);
    throw new JudgeResponseError(
      'Jev response body is not JSON',
      { cause: error, },
    );
  }
}

/**
 Read one named choice with the distribution for exactly its own labels.

 @param answer - ordered Gateway answer

 @param name - question this answer must identify

 @param labels - accepted response vocabulary

 @returns chosen label and score lookup, or the Gateway's explicit refusal

 @throws JudgeResponseError for misplaced answers or malformed distributions

 @example
 ```ts
 const result = readChoice({ answer, name: QUESTION_NAME, labels: SITUATIONS });
 ```
 */
function readChoice<const Label extends Situation>({
  answer,
  name,
  labels,
}: {
  readonly answer: unknown;
  readonly name: string;
  readonly labels: readonly Label[];
},): { readonly type: 'refusal' } | {
  readonly type: 'choice';
  readonly choice: Label;
  readonly scoreOf: (label: Label) => number
} {
  if ((!isRecord(answer,)) || (answer.name !== name))
    throw new JudgeResponseError(`Expected the Jev answer for ${name}`,);
  if (answer.type === 'refusal')
    return { type: 'refusal', };
  /**
   Restrict each answer to the options actually supplied for its question.
   */
  const choice = labels.find(function matching(label,) {
    return label === answer.choice;
  },);
  if ((answer.type !== 'choice') || (choice === undefined)
    || (!Array.isArray(answer.probabilities,))
    || (answer.probabilities
      .length
      !== labels.length))
    throw new JudgeResponseError(`Incomplete Jev choice for ${name}`,);
  /**
   A repeated label collapses in the map. Checking each expected key catches cross-question labels too.
   */
  const scores = new Map(answer.probabilities
    .map(probabilityEntry,),);
  if (labels.some(function missing(label,) {
    return !scores.has(label,);
  },))
    throw new JudgeResponseError(`Jev distribution repeats or omits a label for ${name}`,);
  /**
   Rounding of individual Gateway probabilities can move the total slightly away from one.
   */
  const total = [...scores.values(),].reduce(
    function sum(
      running,
      score,
    ) { return running + score; },
    0,
  );
  if (Math.abs(total - 1,) > DISTRIBUTION_TOLERANCE)
    throw new JudgeResponseError(`Jev distribution is not normalized for ${name}`,);
  /**
   @param label - validated choice to look up

   @returns probability assigned by Jev

   @throws JudgeResponseError for a label missing from the distribution

   @example
   ```ts
   scoreOf(choice);
   ```
   */
  function scoreOf(label: Label,): number {
    /**
     Scores are already checked for completeness.
     */
    const score = scores.get(label,);
    if (score === undefined)
      throw new JudgeResponseError(`Jev distribution omits ${label}`,);
    return score;
  }
  return {
    type: 'choice',
    choice,
    scoreOf,
  };
}

/**
 Validates a Decisions response and returns the verdict.

 Every requirement mirrors one the auto-mode decoder enforces: serving model,
 answer identity, complete label membership with no repeats, and a normalized
 distribution. A refused situation falls back to local evidence. A refused wording
 question has no bearing on the situation.

 @param raw - response body text

 @returns validated verdict

 @throws JudgeResponseError when the body does not match the contract

 @example
 ```ts
 parseSituationResponse(body).situation; // 'work_closed'
 ```
 */
function parseSituationResponse(raw: string,): SituationVerdict {
  /**
   Parsed body; a non-JSON body is a contract violation, not a crash.
   */
  const parsed = parseJson(raw,);
  if ((!isRecord(parsed,)) || (parsed.model !== SERVED_MODEL)) {
    throw new JudgeResponseError(
      `Expected ${SERVED_MODEL} from LLM Gateway. Check which version ${REQUESTED_MODEL} now serves.`,
    );
  }
  if ((!Array.isArray(parsed.answers,)) || (parsed.answers
    .length
    !== ANSWER_COUNT))
    throw new JudgeResponseError('Expected a situation and a work wording answer from Jev',);
  /**
   Only the primary question can cause a block.
   */
  const primary = readChoice({
    answer: parsed.answers[0],
    name: QUESTION_NAME,
    labels: SITUATIONS,
  },);
  if (primary.type === 'refusal')
    throw new JudgeResponseError('Jev refused the situation question',);
  /**
   A refusal in the wording slot leaves the primary decision and its original reminder intact.
   */
  const wording = readChoice({
    answer: parsed.answers[1],
    name: OWNERSHIP_QUESTION.name,
    labels: WORK_LABELS,
  },);
  /**
   Use the label's probability even when the independent confidence field differs.
   */
  const {
    choice,
    scoreOf,
  } = primary;
  return {
    situation: choice,
    probability: scoreOf(choice,),
    ...(wording.type === 'refusal' ? {} : {
      ownership: {
        choice: wording.choice,
        probability: wording.scoreOf(wording.choice,),
      },
    }),
    probabilities: {
      announces_own_next_step: scoreOf('announces_own_next_step',),
      leaves_open_work: scoreOf('leaves_open_work',),
      waits_on_background_work: scoreOf('waits_on_background_work',),
      waits_on_user: scoreOf('waits_on_user',),
      pauses_for_handoff: scoreOf('pauses_for_handoff',),
      work_closed: scoreOf('work_closed',),
    },
  };
}

//endregion Response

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

export type {
  Situation,
  SituationVerdict,
};

export {
  judgeSituation,
  DISTRIBUTION_TOLERANCE,
  JUDGE_DEADLINE_MS,
  DECISIONS_ENDPOINT,
  GATEWAY_KEY_ENV,
  SERVED_MODEL,
  JUDGE_OFF_VALUES,
  JUDGE_SWITCH_ENV,
  GatewayKeyMissingError,
  JudgeRequestError,
  JudgeResponseError,
  JudgeUnavailableError,
  judgeEnabled,
  MAX_EARLIER_STOP_CHARS,
  MAX_EARLIER_TOTAL_CHARS,
  MAX_MESSAGE_CHARS,
  parseSituationResponse,
  SITUATIONS,
  situationRequestBody,
  situationRequestBodyWithHistory,
};
