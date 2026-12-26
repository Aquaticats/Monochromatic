/**
 Preloaded only by the disposable stop-hook child. No request may reach a real provider.
 The sender validates this response against the Gateway Decisions wire contract.

 @module
 */

import { env, } from 'node:process';

/**
 Labels accepted by the deployed decision client.
 */
const LABELS = [
  'announces_own_next_step',
  'leaves_open_work',
  'waits_on_background_work',
  'waits_on_user',
  'pauses_for_handoff',
  'work_closed',
] as const;

/**
 Options from the live gateway. A test that sets no evidence answers simulates explicit refusals.
 */
const EVIDENCE = {
  pending_duty: [
    'active',
    'blocked',
    'settled',
  ],
  job_state: [
    'running',
    'owed',
    'other',
  ],
  status_source: [
    'artifact',
    'actual',
    'neither',
  ],
  surrounding_report: [
    'delivered',
    'remaining',
    'unclear',
  ],
  user_need: [
    'answer',
    'own_steps',
    'nothing',
  ],
} as const;

/**
 Build a valid ordered response for each supporting question.

 @param votes - selected label names, with every other question explicitly refused

 @returns additional wire answers for this case

 @example
 ```ts
 votesFor(new Set(['active', 'owed']));
 ```
 */
function votesFor(votes: ReadonlySet<string>,): readonly object[] {
  return Object.entries(EVIDENCE,)
    .map(function answer([name, labels,],) {
    /**
     None of the fixture's labels are shared between questions.
     */
      const choice = labels.find(function chosen(label,) {
        return votes.has(label,);
      },);
      if (choice === undefined)
        return {
          type: 'refusal',
          name,
        };
      return {
        type: 'choice',
        name,
        choice,
        probabilities: labels.map(function score(value,) {
          return {
            value,
            probability: Number(value === choice,),
          };
        },),
      };
    },);
}

// This process runs only the bundle. Reject unexpected destinations before returning a synthetic verdict.
globalThis.fetch = async function answer(
  input,
  init,
): Promise<Response> {
  /**
   The same request object a network transport would receive.
   */
  const request = new Request(
    input,
    init,
  );
  /**
   A test label cannot be confused with a credential from the host.
   */
  const choice = env.STOP_FIXTURE_VERDICT;
  /**
   Check the alias on the way out and return the version the live gateway serves.
   */
  const body = await request.text();
  /**
   Check the top-level model even if a fixture quotes a valid request in its reply.
   */
  const payload: unknown = JSON.parse(body,);
  if ((request.url !== 'https://api.llmgateway.io/v1/decisions')
    || ((typeof payload) !== 'object')
    || (payload === null)
    || (!('model' in payload))
    || (payload.model !== 'typesafe/jev')
    || (!('questions' in payload))
    || (!Array.isArray(payload.questions,))
    || (payload.questions
      .map(function questionName(question: unknown,) {
        if (((typeof question) !== 'object') || (question === null)
          || (!('name' in question))
          || ((typeof question.name) !== 'string'))
          throw new TypeError('Expected a named decision question',);
        return question.name;
      },)
      .join(',',)
      !== 'situation,ownership,pending_duty,job_state,status_source,surrounding_report,user_need')
    || body.includes('offline-only',))
    throw new TypeError('Unexpected gateway request',);
  if (choice === 'offline')
    throw new TypeError('test provider offline',);
  return Response.json({
    model: 'typesafe/jev-1.14.0',
    answers: [
      {
        type: 'choice',
        name: 'situation',
        choice,
        confidence: 1,
        probabilities: LABELS.map(function score(value,) {
          return {
            value,
            probability: Number(value === choice,),
          };
        },),
      },
      {
        type: 'refusal',
        name: 'ownership',
      },
      ...votesFor(
        new Set(env.STOP_FIXTURE_VOTES
          ?.split(',',),),
      ),
    ],
  },);
};
