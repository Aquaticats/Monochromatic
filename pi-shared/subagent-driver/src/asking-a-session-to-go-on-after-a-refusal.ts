/**
 What the driver does about a refusal for size that Pi compacted the transcript after: the compaction it reads, whether that is
 enough to ask the session to go on, and the words the ask carries.

 Kept apart from `retries-of-a-model-error.ts`, which reads the failure's text alone: this file reads the run's own events beside
 that text, and it is the one place a reader of "another attempt cannot fix a context overflow" finds the exception.

 @module
 */

import { FEED_PREVIEW_CHARACTERS, } from './driver-constants.ts';
import { preview, } from './previews-of-pi-messages.ts';
import type { ModelErrorKind, } from './retries-of-a-model-error.ts';

/**
 What Pi reported of a compaction that finished after the assistant message the run's model error stands on, or that none came.

 A compaction that failed, was aborted, or never came is none: the transcript an attempt would read is the one the refusal was
 about, so nothing about the next request would differ.
 */
export type CompactionAfterARefusal =
  | { readonly compacted: false }
    | {
      readonly compacted: true;

    /**
     Why Pi began the compaction, as `compaction_start` reported it: `manual`, `threshold` or `overflow`.
     */
      readonly reason: string;
    };

/**
 What the driver knows of a compaction after a refusal before Pi reports one, so a caller reads one shape rather than a nullish
 member.
 */
export const NO_COMPACTION_AFTER_A_REFUSAL: CompactionAfterARefusal = Object.freeze({ compacted: false, });

/**
 What the driver does after Pi settles on a model error of the kind `refused-for-size`: ask the session to go on, naming the
 compaction that makes a request built now a different one, or ask nothing.
 */
export type AskToGoOnAfterARefusal =
  | { readonly asked: false }
    | {
      readonly asked: true;

    /**
     The prompt Pi is given: what happened, in one sentence, and nothing new asked for.
     */
      readonly prompt: string;

    /**
     Why Pi began the compaction that finished after the refusal, as `compaction_start` reported it.
     */
      readonly compactionReason: string;
    };

/**
 Writes the message that asks a session to go on after a refusal for size that Pi compacted the transcript after.

 It says what happened in one sentence and asks for nothing new, which is all the attempt may do: the task the run was given has
 not changed, and a message that named work of its own would send the agent somewhere the run never asked it to go. The
 provider's own words are quoted, because Pi drops the assistant message that ended in the error when it builds the request, so
 the agent never sees them otherwise.

 @param problem - what the model said when its message ended in the refusal

 @returns the prompt for the going-on

 @example
 ```ts
 const prompt = promptThatSendsTheSessionOn({ problem: '400 "Context limit exceeded"', },);
 ```
 */
export function promptThatSendsTheSessionOn({ problem, }: { readonly problem: string },): string {
  return [
    `The previous attempt was refused for the size of its request (${preview({
      value: problem,
      length: FEED_PREVIEW_CHARACTERS.modelError,
    },)}), and Pi has compacted the transcript since, so a request built now reads the small one.`,
    'Carry the task on from where the session stands, and start nothing new.',
  ].join('\n\n',);
}

/**
 Reads whether the driver asks its session to go on after a refusal for size, and with what words.

 The transcript is the whole difference: Pi drops an assistant message that ended in an error when it builds a request
 (`packages/ai/src/api/transform-messages.ts` in `earendil-works/pi`), so with a compaction behind the refusal the next request
 reads the compacted session, and without one it reads the request the provider refused. A refusal for any other cause is
 unchanged: no compaction makes a key the provider does not accept, or a model that does not exist, pass.

 The driver asks once per run. A session that meets the same refusal again has shown that the transcript Pi compacted to is still
 more than the member takes, so a second request built from it earns the same answer; the run ends on the refusal, and its summary
 names the attempt and the going-on together.

 @param kind - what kind of failure a model error is

 @param problem - what the model said when its message ended in the refusal

 @param compaction - what Pi reported of a compaction that finished after the refusal

 @returns whether the driver asks, and the prompt and compaction when it does

 @example
 ```ts
 const ask = askToGoOnAfterARefusal({
   kind: 'refused-for-size',
   problem: '400 "Context limit exceeded"',
   compaction: { compacted: true, reason: 'threshold', },
 },);
 ```
 */
export function askToGoOnAfterARefusal({
  kind,
  problem,
  compaction,
}: {
  readonly kind: ModelErrorKind;
  readonly problem: string;
  readonly compaction: CompactionAfterARefusal
},): AskToGoOnAfterARefusal {
  if ((kind !== 'refused-for-size') || (!compaction.compacted)) {
    return { asked: false, };
  }
  return {
    asked: true,
    prompt: promptThatSendsTheSessionOn({ problem, },),
    compactionReason: compaction.reason,
  };
}
