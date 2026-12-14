/**
 Preloaded only by the disposable stop-hook child. No request may reach a real provider.
 The sender validates this response against the Gateway Decisions wire contract.
 
 @module
 */

/** Labels accepted by the deployed decision client. */
const LABELS = [
  'announces_own_next_step',
  'leaves_open_work',
  'waits_on_background_work',
  'waits_on_user',
  'pauses_for_handoff',
  'work_closed',
] as const;

/** A deterministic choice for real bundle tests that need the network boundary. */
globalThis.fetch = async function answer(): Promise<Response> {
  const choice = process.env.STOP_FIXTURE_VERDICT;
  if (choice === 'offline')
    throw new TypeError('test provider offline',);
  return Response.json({
    model: 'openai/gpt-6-luna-decisions',
    answers: [{
      type: 'choice',
      name: 'situation',
      choice,
      confidence: 1,
      probabilities: LABELS.map(value => ({ value, probability: Number(value === choice,), })),
    },],
  },);
};
