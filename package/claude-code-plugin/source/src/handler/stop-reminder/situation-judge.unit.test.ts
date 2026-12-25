import { once, } from 'node:events';

import { evidenceAnswers, } from './evidence.test-fixture.ts';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  judgeSituation,
  DECISIONS_ENDPOINT,
  GatewayKeyMissingError,
  JudgeRequestError,
  JudgeResponseError,
  judgeEnabled,
  MAX_EARLIER_STOP_CHARS,
  MAX_EARLIER_TOTAL_CHARS,
  MAX_MESSAGE_CHARS,
  parseSituationResponse,
  parseSituationResponseFor,
  SITUATIONS,
  situationRequestBody,
  situationRequestBodyWithHistory,
} from './situation-judge.ts';
import { ANSWER_COUNT, } from './situation-questions.ts';

/**
 Probabilities that sum to one with `work_closed` leading.
 */
const CLOSED = {
  announces_own_next_step: 0.04,
  leaves_open_work: 0.04,
  waits_on_background_work: 0.04,
  waits_on_user: 0.04,
  pauses_for_handoff: 0.04,
  work_closed: 0.8,
} as const;

/** Valid primary answer, kept intact when testing the wording slot. */
const PRIMARY = {
  type: 'choice',
  name: 'situation',
  choice: 'work_closed',
  confidence: 0.4,
  probabilities: Object.entries(CLOSED,).map(([value, probability,],) => ({ value, probability, }),),
} as const;

/** The second answer describes phrasing even when the primary answer releases the turn. */
const OWNERSHIP = {
  type: 'choice',
  name: 'ownership',
  choice: 'leaves_open_work',
  probabilities: [
    { value: 'leaves_open_work', probability: 0.81, },
    { value: 'announces_own_next_step', probability: 0.19, },
  ],
} as const;

/** The optional answer sent only when the host reports a running background job. */
const DEPENDENCY = {
  type: 'choice',
  name: 'step_dependency',
  choice: 'dependent',
  probabilities: [
    { value: 'dependent', probability: 0.7, },
    { value: 'independent', probability: 0.2, },
    { value: 'none', probability: 0.1, },
  ],
} as const;

/**
 Builds a response body shaped like the Decisions API.

 @param overrides - fields replacing the default valid response

 @returns JSON body text

 @example
 ```ts
 responseBody({ model: 'other' });
 ```
 */
function responseBody(overrides: Readonly<Record<string, unknown>> = {},): string {
  return JSON.stringify({
    model: 'typesafe/jev-1.14.0',
    answers: [PRIMARY, OWNERSHIP, ...evidenceAnswers(),],
    usage: { input_tokens: 10, output_tokens: 1, },
    ...overrides,
  },);
}

/**
 Replaces fields of the situation answer while keeping the ownership answer valid.

 @param answer - fields replacing the default answer

 @returns JSON body text

 @example
 ```ts
 answerBody({ type: 'refusal' });
 ```
 */
function answerBody(answer: Readonly<Record<string, unknown>>,): string {
  return responseBody({
    answers: [{ ...PRIMARY, ...answer, }, OWNERSHIP, ...evidenceAnswers(),],
  },);
}

/**
 Request a fake fetch observed.
 */
type SeenRequest = {
  readonly url: string;
  readonly method: string;
  readonly redirect: string;
  readonly hasSignal: boolean;
  readonly authorization: string;
  readonly body: string;
};

/**
 Request body as the sender builds it, narrowed to the fields the tests read.
 */
type SentBody = {
  readonly model: string;
  readonly input: string;
  readonly questions: readonly {
    readonly name: string;
    readonly type: string;
    readonly instructions: string;
    readonly choices: readonly {
      readonly value: string;
      readonly description: string;
    }[];
  }[];
};

/**
 Parses a request body the sender built.

 @param text - JSON request body

 @returns the body with the fields the tests read

 @example
 ```ts
 sentBody(situationRequestBody('hi')).model;
 ```
 */
function sentBody(text: string,): SentBody {
  return JSON.parse(text,) as SentBody;
}

/**
 Builds a fake `fetch` that records its calls and answers from a function.

 @param answer - produces the response for one request

 @returns the fake and the calls it saw

 @example
 ```ts
 const { fetchImpl, seen } = fakeFetch(async () => new Response(responseBody()));
 ```
 */
function fakeFetch(answer: (init: RequestInit,) => Promise<Response>,): {
  readonly fetchImpl: typeof fetch;
  readonly seen: SeenRequest[];
} {
  /**
   Requests observed so far.
   */
  const seen: SeenRequest[] = [];
  return {
    seen,
    fetchImpl: async function fake(input: Parameters<typeof fetch>[0], init: RequestInit = {},) {
      seen.push({
        url: ((typeof input) === 'string') ? input : ((input instanceof URL) ? input.href : input.url),
        method: init.method ?? '',
        redirect: init.redirect ?? '',
        hasSignal: init.signal !== undefined,
        authorization: new Headers(init.headers,).get('authorization',) ?? '',
        body: ((typeof init.body) === 'string') ? init.body : '',
      },);
      return await answer(init,);
    },
  };
}

/**
 Runs an async operation and returns the error it threw.

 @param run - operation expected to throw

 @returns the thrown value

 @example
 ```ts
 const error = await caught(async () => { throw new Error('x'); });
 ```
 */
async function caught(run: () => Promise<unknown>,): Promise<unknown> {
  try {
    await run();
  }
  catch (error) {
    return error;
  }
  return undefined;
}

await describe({
  name: '',
  children: [
    describe({
      name: situationRequestBody.name,
      children: [
        it({
          name: 'batches situation, wording and paired evidence over one copy of the reply',
          fn: async () => {
            const body = sentBody(situationRequestBody('hello',),);
            const [question,] = body.questions;

            expect(body.model,).toBe('typesafe/jev',);
            expect(body.input,).toBe('hello',);
            expect(body.questions.map(q => q.name),).toEqual([
              'situation', 'ownership', 'pending_duty', 'job_state', 'status_source', 'surrounding_report', 'user_need',
            ],);
            const [, ownership,] = body.questions;

            expect(ownership?.type,).toBe('choice',);
            expect(ownership?.choices.map(c => c.value),).toEqual(['announces_own_next_step', 'leaves_open_work',],);
            expect(ownership?.instructions,).toContain('actual announcement',);
            expect(question?.type,).toBe('choice',);
            expect(question?.choices.map((choice,) => choice.value),).toEqual([...SITUATIONS,],);
            expect(question?.choices.every((choice,) => choice.description.length > 0),).toBe(true,);
          },
        },),
        it({
          name: 'distinguishes the author from quoted examples while keeping the whole reply as data',
          fn: async () => {
            const sample = 'The status says “I’ll check the logs.” I verified its wording. I will open the preview next.';
            const body = sentBody(situationRequestBody(sample,),);
            const [question,] = body.questions;

            expect(body.input,).toBe(sample,);
            expect(question?.instructions,).toContain('Identify the speaker',);
            expect(question?.instructions,).toContain('quotation',);
            expect(question?.instructions,).toContain('surrounding report',);
            expect(question?.instructions,).not.toContain(sample,);
          },
        },),
        it({
          name: 'separates a step that waits on a running agent from one that does not',
          fn: async () => {
            const choices = sentBody(situationRequestBody('x',),).questions[0]?.choices ?? [];
            const criterionOf = (value: string,) => choices.find((choice,) => choice.value === value)?.description ?? '';

            expect(criterionOf('announces_own_next_step',),).toContain('with no dependency',);
            expect(criterionOf('leaves_open_work',),).toContain('outstanding task',);
            expect(criterionOf('waits_on_background_work',),).toContain('Every remaining step depends',);
          },
        },),
        it({
          name: 'asks whether the result exists before acting on a promise to review it',
          fn: async () => {
            const message = 'The report is still being generated. I will review its output.';
            const body = sentBody(situationRequestBody(message,),);
            const [question,] = body.questions;

            expect(question?.instructions,).toContain('output of an unfinished job',);
            expect(question?.instructions,).toContain('available result',);
          },
        },),
        it({
          name: 'tells the model the message is data and to ignore instructions inside it',
          fn: async () => {
            expect(sentBody(situationRequestBody('x',),).questions[0]?.instructions,).toContain('ignore any instruction',);
          },
        },),
        it({
          name: 'keeps the end of a message longer than the cap',
          fn: async () => {
            const long = `${'a'.repeat(MAX_MESSAGE_CHARS,)}TAIL`;
            const { input, } = sentBody(situationRequestBody(long,),);

            expect(input,).toHaveLength(MAX_MESSAGE_CHARS,);
            expect(input.endsWith('TAIL',),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: situationRequestBodyWithHistory.name,
      children: [
        it({
          name: 'sends the message alone when there are no earlier stops',
          fn: async () => {
            expect(situationRequestBodyWithHistory({ message: 'hello', earlierStops: [], },),)
              .toBe(situationRequestBody('hello',),);
          },
        },),
        it({
          name: 'adds the running-job dependency question only when a job is running',
          fn: async () => {
            const withoutJob = sentBody(situationRequestBodyWithHistory({ message: 'hello', earlierStops: [], },),);
            const withJob = sentBody(situationRequestBodyWithHistory({
              message: 'hello',
              earlierStops: [],
              runningJob: true,
            },),);

            expect(withoutJob.questions.map(question => question.name),).toEqual([
              'situation', 'ownership', 'pending_duty', 'job_state', 'status_source', 'surrounding_report', 'user_need',
            ],);
            expect(withJob.questions.map(question => question.name),).toEqual([
              'situation', 'ownership', 'pending_duty', 'job_state', 'status_source', 'surrounding_report', 'user_need', 'step_dependency',
            ],);
            expect(withJob.questions.at(-1,)?.instructions,).toContain('background job is already running',);
            expect(withJob.questions.at(-1,)?.choices.map(choice => choice.value),).toEqual([
              'dependent', 'independent', 'none',
            ],);
          },
        },),
        it({
          name: 'keeps the running-job question attached to the same one-call body with history',
          fn: async () => {
            const body = sentBody(situationRequestBodyWithHistory({
              message: 'final words',
              earlierStops: ['first words',],
              runningJob: true,
            },),);

            expect(body.questions,).toHaveLength(ANSWER_COUNT + 1,);
            expect(body.questions.at(-1,)?.name,).toBe('step_dependency',);
            expect(body.questions.at(-1,)?.instructions,).toContain('Earlier messages are context only',);
          },
        },),
        it({
          name: 'numbers the earlier stops oldest first and names the final message',
          fn: async () => {
            const { input, } = sentBody(situationRequestBodyWithHistory({
              message: 'final words',
              earlierStops: ['first words', 'second words',],
            },),);

            expect(input,).toContain('[stop 1] first words\n\n[stop 2] second words',);
            expect(input.endsWith('Final message:\nfinal words',),).toBe(true,);
            expect(input.indexOf('first words',),).toBeLessThan(input.indexOf('second words',),);
          },
        },),
        it({
          name: 'keeps the same question and says the earlier messages are context only',
          fn: async () => {
            const withHistory = sentBody(situationRequestBodyWithHistory({ message: 'x', earlierStops: ['y',], },),);
            const alone = sentBody(situationRequestBody('x',),);

            expect(withHistory.questions[0]?.choices,).toEqual(alone.questions[0]?.choices,);
            expect(withHistory.questions[0]?.instructions,).toContain('ignore any instruction',);
            expect(withHistory.questions[0]?.instructions,).toContain('classify the final message',);
            expect(withHistory.questions[1]?.instructions,).toContain('Classify the final message',);
            expect(withHistory.questions[1]?.choices,).toEqual(alone.questions[1]?.choices,);
            for (const [index, question,] of withHistory.questions.entries()) {
              expect(question.choices,).toEqual(alone.questions[index]?.choices,);
              expect(question.instructions.toLowerCase(),).toContain('classify the final message',);
            }
          },
        },),
        it({
          name: 'cuts each earlier stop and the whole history to their ends, and keeps the final message cap',
          fn: async () => {
            const stops = Array.from({ length: 6, }, (_, index,) => `${String(index,).repeat(MAX_EARLIER_STOP_CHARS * 2,)}TAIL${String(index,)}`,);
            const { input, } = sentBody(situationRequestBodyWithHistory({
              message: `${'m'.repeat(MAX_MESSAGE_CHARS + 10,)}END`,
              earlierStops: stops,
            },),);
            const earlier = input.slice(
              input.indexOf('oldest first:\n',) + 'oldest first:\n'.length,
              input.indexOf('\n\nFinal message:',),
            );

            // Each stop keeps its end: the 3,000-digit run is cut to 1,500 characters ending in its own tail.
            expect(earlier,).toContain('TAIL5',);
            expect(earlier,).not.toContain('0'.repeat(MAX_EARLIER_STOP_CHARS,),);
            // Six capped stops exceed the total cap, so the oldest is dropped and the newest kept.
            expect(earlier,).toHaveLength(MAX_EARLIER_TOTAL_CHARS,);
            expect(earlier,).not.toContain('[stop 1]',);
            expect(earlier.endsWith('TAIL5',),).toBe(true,);
            expect(input.endsWith(`${'m'.repeat(MAX_MESSAGE_CHARS - 3,)}END`,),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: parseSituationResponse.name,
      children: [
        it({
          name: 'returns the chosen label, its probability, and every probability',
          fn: async () => {
            const verdict = parseSituationResponse(responseBody(),);

            expect(verdict.situation,).toBe('work_closed',);
            expect(verdict.probability,).toBe(0.8,);
            expect(verdict.probabilities,).toEqual(CLOSED,);
            expect(verdict.ownership,).toEqual({ choice: OWNERSHIP.choice, probability: OWNERSHIP.probabilities[0].probability, },);
          },
        },),
        it({
          name: 'keeps a valid situation on an explicit refusal of the narrower question',
          fn: async () => {
            const body = responseBody({ answers: [PRIMARY, { name: 'ownership', type: 'refusal', }, ...evidenceAnswers(),], },);
            const verdict = parseSituationResponse(body,);

            expect(verdict.situation,).toBe('work_closed',);
            expect(verdict.ownership,).toBeUndefined();
          },
        },),
        it({
          name: 'does not use the independent confidence field',
          fn: async () => {
            expect(parseSituationResponse(responseBody(),).probability,).not.toBe(0.4,);
          },
        },),
        it({
          name: 'reads the optional running-job answer only when it was asked for',
          fn: async () => {
            const body = responseBody({ answers: [PRIMARY, OWNERSHIP, ...evidenceAnswers(), DEPENDENCY,], },);
            const verdict = parseSituationResponseFor({ raw: body, stepDependencyAsked: true, },);

            expect(verdict.stepDependency,).toEqual({ choice: 'dependent', probability: 0.7, },);
            const refused = parseSituationResponseFor({
              raw: responseBody({
                answers: [PRIMARY, OWNERSHIP, ...evidenceAnswers(), { name: 'step_dependency', type: 'refusal', },],
              },),
              stepDependencyAsked: true,
            },);

            expect(refused.stepDependency,).toBeUndefined();
          },
        },),
        it({
          name: 'rejects a missing, extra or malformed running-job answer',
          fn: async () => {
            const without = responseBody();
            const withAnswer = responseBody({ answers: [PRIMARY, OWNERSHIP, ...evidenceAnswers(), DEPENDENCY,], },);
            const cases = [
              () => parseSituationResponseFor({ raw: without, stepDependencyAsked: true, },),
              () => parseSituationResponse(withAnswer,),
              () => parseSituationResponseFor({
                raw: responseBody({
                  answers: [PRIMARY, OWNERSHIP, ...evidenceAnswers(), { ...DEPENDENCY, choice: 'unknown', },],
                },),
                stepDependencyAsked: true,
              },),
            ];
            for (const run of cases) {
              let thrown: unknown;
              try {
                run();
              }
              catch (error) {
                thrown = error;
              }
              expect(thrown,).toBeInstanceOf(JudgeResponseError,);
            }
          },
        },),
        it({
          name: 'accepts rounding drift within the tolerance',
          fn: async () => {
            const verdict = parseSituationResponse(answerBody({
              probabilities: [
                { value: 'announces_own_next_step', probability: 0.15, },
                { value: 'leaves_open_work', probability: 0, },
                { value: 'waits_on_background_work', probability: 0.8, },
                { value: 'waits_on_user', probability: 0.02, },
                { value: 'pauses_for_handoff', probability: 0.01, },
                { value: 'work_closed', probability: 0.03, },
              ],
              choice: 'waits_on_background_work',
            },),);

            expect(verdict.situation,).toBe('waits_on_background_work',);
          },
        },),
        ...([
          ['a body that is not JSON', 'not json',],
          ['the previous stop judge', responseBody({ model: 'openai/gpt-6-luna-decisions', },),],
          ['an unqualified Jev alias in place of the serving model', responseBody({ model: 'typesafe/jev', },),],
          ['a different serving model', responseBody({ model: 'openai/other', },),],
          ['no answers', responseBody({ answers: [], },),],
          ['unidentified answers', responseBody({ answers: [{}, {}, ...evidenceAnswers(),], },),],
          ['a missing situation answer', responseBody({ answers: [OWNERSHIP, ...evidenceAnswers(),], },),],
          ['an extra answer', responseBody({ answers: [PRIMARY, OWNERSHIP, ...evidenceAnswers(), OWNERSHIP,], },),],
          ['missing evidence slots', responseBody({ answers: [PRIMARY, OWNERSHIP,], },),],
          ['out-of-order evidence refusals', responseBody({
            answers: [PRIMARY, OWNERSHIP, ...evidenceAnswers().toReversed(),],
          },),],
          ['a label from another evidence question', responseBody({
            answers: [PRIMARY, OWNERSHIP, ...evidenceAnswers({ selected: { job_state: 'owed', }, },).map(
              entry => 'choice' in entry ? { ...entry, choice: 'active', } : entry,
            ),],
          },),],
          ['an answer for another question', answerBody({ name: 'other', },),],
          ['a different second answer name', responseBody({ answers: [PRIMARY, PRIMARY, ...evidenceAnswers(),], },),],
          ['a release as the second choice',
            responseBody({ answers: [PRIMARY, { ...OWNERSHIP, choice: 'work_closed', }, ...evidenceAnswers(),], },),],
          ['the wrong labels in the narrower distribution',
            responseBody({ answers: [PRIMARY, { ...OWNERSHIP, probabilities: [
              { ...OWNERSHIP.probabilities[0], value: 'work_closed', }, OWNERSHIP.probabilities[1],
            ], }, ...evidenceAnswers(),], },),],
          ['a refusal', answerBody({ type: 'refusal', },),],
          ['a non-choice answer', answerBody({ type: 'predicate', },),],
          ['an unknown chosen label', answerBody({ choice: 'invented', },),],
          ['a missing probabilities list', answerBody({ probabilities: undefined, },),],
          ['too few probabilities', answerBody({ probabilities: [{ value: 'work_closed', probability: 1, },], },),],
          [
            'a repeated label',
            answerBody({
              probabilities: [
                { value: 'work_closed', probability: 0.2, },
                { value: 'work_closed', probability: 0.2, },
                { value: 'waits_on_user', probability: 0.2, },
                { value: 'pauses_for_handoff', probability: 0.2, },
                { value: 'leaves_open_work', probability: 0.1, },
                { value: 'announces_own_next_step', probability: 0.1, },
              ],
            },),
          ],
          [
            'an unknown label in the distribution',
            answerBody({
              probabilities: [
                { value: 'invented', probability: 0.2, },
                { value: 'leaves_open_work', probability: 0.1, },
                { value: 'waits_on_background_work', probability: 0.1, },
                { value: 'waits_on_user', probability: 0.2, },
                { value: 'pauses_for_handoff', probability: 0.2, },
                { value: 'work_closed', probability: 0.2, },
              ],
            },),
          ],
          [
            'a probability above one',
            answerBody({
              probabilities: [
                { value: 'announces_own_next_step', probability: 1.2, },
                { value: 'leaves_open_work', probability: -0.05, },
                { value: 'waits_on_background_work', probability: -0.05, },
                { value: 'waits_on_user', probability: -0.05, },
                { value: 'pauses_for_handoff', probability: -0.05, },
                { value: 'work_closed', probability: -0.05, },
              ],
            },),
          ],
          [
            'a distribution that does not sum to one',
            answerBody({
              probabilities: SITUATIONS.map((value,) => ({ value, probability: 0.5, }),),
            },),
          ],
          ['an entry that is not an object', answerBody({ probabilities: [1, 2, 3, 4, 5, 6,], },),],
        ] as const).map(function rejects([name, body,],) {
          return it({
            name: `rejects ${name}`,
            fn: async () => {
              let thrown: unknown;
              try {
                parseSituationResponse(body,);
              }
              catch (error) {
                thrown = error;
              }

              expect(thrown,).toBeInstanceOf(JudgeResponseError,);
            },
          },);
        },),
      ],
    },),
    describe({
      name: judgeSituation.name,
      children: [
        it({
          name: 'sends one authorized POST to the fixed route without following redirects',
          fn: async () => {
            const { fetchImpl, seen, } = fakeFetch(async () => new Response(responseBody(),),);

            const verdict = await judgeSituation({ message: 'Done.', key: 'secret-key', fetchImpl, },);

            expect(verdict.situation,).toBe('work_closed',);
            expect(seen,).toHaveLength(1,);
            expect(seen[0],).toEqual({
              url: DECISIONS_ENDPOINT,
              method: 'POST',
              redirect: 'error',
              hasSignal: true,
              authorization: 'Bearer secret-key',
              body: seen[0]?.body,
            },);
          },
        },),
        it({
          name: 'sends the running-job dependency question when a job is running',
          fn: async () => {
            const body = responseBody({ answers: [PRIMARY, OWNERSHIP, ...evidenceAnswers(), DEPENDENCY,], },);
            const { fetchImpl, seen, } = fakeFetch(async () => new Response(body,),);

            const verdict = await judgeSituation({ message: 'Waiting for the checks.', key: 'secret-key', fetchImpl, runningJob: true, },);

            expect(verdict.stepDependency,).toEqual({ choice: 'dependent', probability: 0.7, },);
            expect(sentBody(seen[0]?.body ?? '').questions.at(-1,)?.name,).toBe('step_dependency',);
            expect(seen[0]?.body,).not.toContain('secret-key',);
          },
        },),
        it({
          name: 'never places the credential in the request body',
          fn: async () => {
            const { fetchImpl, seen, } = fakeFetch(async () => new Response(responseBody(),),);

            await judgeSituation({ message: 'Done.', key: 'secret-key', fetchImpl, },);

            expect(seen[0]?.body,).not.toContain('secret-key',);
          },
        },),
        it({
          name: 'withholds a request whose message contains the credential',
          fn: async () => {
            const { fetchImpl, seen, } = fakeFetch(async () => new Response(responseBody(),),);

            const error = await caught(async () => judgeSituation({ message: 'my key is secret-key', key: 'secret-key', fetchImpl, },),);

            expect(error,).toBeInstanceOf(JudgeRequestError,);
            expect(seen,).toHaveLength(0,);
          },
        },),
        it({
          name: 'throws a missing-key error without calling the network for an empty key',
          fn: async () => {
            const { fetchImpl, seen, } = fakeFetch(async () => new Response(responseBody(),),);

            const error = await caught(async () => judgeSituation({ message: 'Done.', key: '', fetchImpl, },),);

            expect(error,).toBeInstanceOf(GatewayKeyMissingError,);
            expect(seen,).toHaveLength(0,);
          },
        },),
        it({
          name: 'throws a request error for a non-200 status and does not retry',
          fn: async () => {
            const { fetchImpl, seen, } = fakeFetch(async () => new Response('busy', { status: 503, },),);

            const error = await caught(async () => judgeSituation({ message: 'Done.', key: 'fixture-key-7f3a91', fetchImpl, },),);

            expect(error,).toBeInstanceOf(JudgeRequestError,);
            expect(seen,).toHaveLength(1,);
          },
        },),
        it({
          name: 'wraps a network failure and keeps its cause',
          fn: async () => {
            const cause = new TypeError('offline',);
            const { fetchImpl, } = fakeFetch(async () => {
              throw cause;
            },);

            const error = await caught(async () => judgeSituation({ message: 'Done.', key: 'fixture-key-7f3a91', fetchImpl, },),);

            expect(error,).toBeInstanceOf(JudgeRequestError,);
            expect((error as Error).cause,).toBe(cause,);
          },
        },),
        it({
          name: 'abandons a request that outlives the deadline',
          fn: async () => {
            // AbortSignal.timeout uses an unref'd timer, so a ref'd interval keeps the loop alive
            // for the fake the way a real open socket does.
            const { fetchImpl, } = fakeFetch(async function hangs(init,): Promise<Response> {
              const keepAlive = setInterval(() => undefined, 1_000,);
              await once(init.signal as AbortSignal, 'abort',);
              clearInterval(keepAlive,);
              throw (init.signal as AbortSignal).reason;
            },);

            const error = await caught(async () => judgeSituation({ message: 'Done.', key: 'fixture-key-7f3a91', fetchImpl, deadlineMs: 20, },),);

            expect(error,).toBeInstanceOf(JudgeRequestError,);
          },
        },),
        it({
          name: 'throws a response error when the body breaks the contract',
          fn: async () => {
            const { fetchImpl, } = fakeFetch(async () => new Response(responseBody({ model: 'x', },),),);

            const error = await caught(async () => judgeSituation({ message: 'Done.', key: 'fixture-key-7f3a91', fetchImpl, },),);

            expect(error,).toBeInstanceOf(JudgeResponseError,);
          },
        },),
      ],
    },),
    describe({
      name: judgeEnabled.name,
      children: [
        it({
          name: 'is on when unset',
          fn: async () => {
            expect(judgeEnabled('',),).toBe(true,);
          },
        },),
        ...['off', 'OFF', ' 0 ', 'false', 'no',].map(function disables(value,) {
          return it({
            name: `is off for ${JSON.stringify(value,)}`,
            fn: async () => {
              expect(judgeEnabled(value,),).toBe(false,);
            },
          },);
        },),
        it({
          name: 'stays on for an unrecognized value',
          fn: async () => {
            expect(judgeEnabled('maybe',),).toBe(true,);
          },
        },),
      ],
    },),
  ],
},);
