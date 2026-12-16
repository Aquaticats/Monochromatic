/**
 What a reviewer attempt asks again with after a provider refuses its request for size.
 
 A refusal is answered by shortening the evidence and nothing else: the rubric, the
 objective and the claim line are copied from the refused request. The asking again
 ends by what it works on, so every room this returns fits a smaller request than the
 one refused, and an attempt whose evidence is already as short as the plugin can make
 it ends on the refusal that names the model and what the provider answered.
 
 @module
 */

import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import {
  readProviderSizeRefusal,
  type StructuredReviewProviderError,
} from '@monochromatic-dev/pi-shared-model-review/ts';

import {
  assembleGoalReviewPrompt,
  narrowerEvidenceRooms,
} from './review-contract.ts';
import type { BudgetedGoalReviewPrompt, } from './review-prompt-types.ts';

//region What one refusal leaves to ask again with

/**
 The provider did not refuse this request for its size, so this path asks nothing again.
 */
type NotASizeRefusal = {
  readonly kind: 'not-a-size-refusal';
};

/**
 A smaller request carrying less evidence.
 */
type ShortenedRefusal = {
  readonly kind: 'shortened';
  readonly prompt: BudgetedGoalReviewPrompt;
};

/**
 The refusal is for size, and the evidence can be made no shorter.
 */
type UnshortenableRefusal = {
  readonly kind: 'cannot-shorten';
  /**
   What the provider answered, as it wrote it.
   */
  readonly providerAnswer: string;
};

/**
 One refusal's outcome for the request it refused.
 */
type RefusalShortening =
  | NotASizeRefusal
    | ShortenedRefusal
    | UnshortenableRefusal;

//endregion What one refusal leaves to ask again with

//region One shorter request

/**
 What the provider answered, in its own words where it wrote any.
 
 @param error - terminal provider failure the transport raised

 @returns the refusal text the provider sent, or the transport's own diagnostic

 @example
 ```ts
 providerAnswer(new StructuredReviewProviderError({ stopReason: 'error', errorMessage: '400 "Context limit exceeded"' }));
 // '400 "Context limit exceeded"'
 ```
 */
function providerAnswer(error: ForeignBorrowed<StructuredReviewProviderError>,): string {
  return error.errorMessage ?? error.message;
}

/**
 Build the request one refusal leaves worth asking again with.
 
 @param prompt - request the provider refused

 @param provider - provider that answered, which Pi's own overflow detector reads

 @param error - terminal provider failure the transport raised

 @returns smaller request, or the refusal that nothing more can be shortened

 @example
 ```ts
 nextPromptAfterRefusal({ prompt, provider: 'synthetic', error });
 ```
 */
function nextPromptAfterRefusal(
  {
    prompt,
    provider,
    error,
  }: {
    readonly prompt: BudgetedGoalReviewPrompt;
    readonly provider: string;
    readonly error: ForeignBorrowed<StructuredReviewProviderError>;
  },
): RefusalShortening {
  /**
   What the refusal says about the size of the request, and the figures it names.
   */
  const reading = readProviderSizeRefusal({
    error,
    provider,
  },);
  if (!reading.refusedForSize)
    return { kind: 'not-a-size-refusal', };
  /**
   Shorter room the refusal's own figures or the evidence's own entries allow, the
   first of which is the only one this attempt keeps when it accepts a request.
   */
  const room = narrowerEvidenceRooms({
    prompt,
    figures: reading.figures,
  },)
    .at(0,);
  if (room === undefined) {
    return {
      kind: 'cannot-shorten',
      providerAnswer: providerAnswer(error,),
    };
  }
  return {
    kind: 'shortened',
    prompt: assembleGoalReviewPrompt({
      systemPrompt: prompt.systemPrompt,
      objective: prompt.objective,
      room,
      maxOutputTokens: prompt.maxOutputTokens,
      framingTokens: prompt.framingTokens,
    },),
  };
}

//endregion One shorter request

export {
  nextPromptAfterRefusal,
  providerAnswer,
};
export type {
  NotASizeRefusal,
  RefusalShortening,
  ShortenedRefusal,
  UnshortenableRefusal,
};
