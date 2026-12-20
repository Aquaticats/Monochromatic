/**
 Asking one model again with shorter evidence after it refused a request for size.

 The advisor reserves nothing for a provider's own share of the window. When a
 provider refuses a request for its size, this is where that refusal becomes a
 smaller request to the same model: the evidence is shortened by the answer's
 own numbers, and the model is asked again. The path ends when the request is
 accepted, when no shorter evidence can be sent, or when the answer is a
 failure of any other kind.

 @module
 */

import {
  isContextOverflow,
  type AssistantMessage,
} from '@earendil-works/pi-ai';
import type {
  ForeignBorrowed,
  ForeignHostCapability,
} from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { AdvisorOutputCapacityError, } from './context-capacity-error.ts';
import {
  EVIDENCE_CANNOT_BE_SHORTER,
  shrinkAdvisorEvidence,
} from './evidence-shrink.ts';
import { sizeRefusalNumbers, } from './size-refusal-numbers.ts';
import type {
  AdvisorSizeRefusalReading,
} from './ports.ts';
import type { AdvisorContext, } from './types.ts';

/**
 Retry logger root.
 */
const l = tagged({ tag: 'advisor/size-refusal', },);

//region Types

/**
 Inputs for asking one model with evidence the refusal may have to shorten.
 */
export type AskAdvisorWithShrinkingEvidenceOptions = ForeignHostCapability<{
  /**
   Canonical model slug named in the final capacity refusal.
   */
  readonly modelSlug: string;
  /**
   Prepared request evidence, the first size the model is asked to take.
   */
  readonly advisorContext: AdvisorContext;
  /**
   Host's own reading of a size refusal, absent keeps the core's reading.
   */
  readonly readsSizeRefusal?: AdvisorSizeRefusalReading;
  /**
   Host estimator's count for the whole request carrying this evidence.
   */
  readonly estimateRequestTokens: (evidenceText: string,) => number;
  /**
   Host estimator's count for the evidence alone, which sizes a shortened cut.
   */
  readonly estimateEvidenceTokens: (evidenceText: string,) => number;
  /**
   Provider boundary taking one request's evidence.
   */
  readonly ask: (advisorContext: AdvisorContext,) => Promise<AssistantMessage>;
}>;

//endregion Types

//region Public API

/**
 Ask one model, shortening the evidence and asking again after a refusal for size.

 @param options - model identity, prepared evidence, and provider boundary

 @returns terminal provider response, which the caller classifies

 @mutates options - the provider boundary consumes the supplied host capabilities

 @throws {@link AdvisorOutputCapacityError} when the evidence cannot be made shorter

 @example
 ```typescript
 const response = await askAdvisorWithShrinkingEvidence({ modelSlug, advisorContext, estimateRequestTokens, estimateEvidenceTokens, ask });
 ```
 */
export async function askAdvisorWithShrinkingEvidence(
  options: AskAdvisorWithShrinkingEvidenceOptions,
): Promise<AssistantMessage> {
  /**
   Evidence each request carries, shortened once per size refusal.

   The one `let` sits inside a named function of its own so the retry's state
   cannot leak into any later statement of this one.
   */
  return await (async function askUntilAccepted(): Promise<AssistantMessage> {
    /**
     Evidence the next request carries, shortened once per size refusal.
     */
    let current = options.advisorContext;
    /* oxlint-disable oxc/no-accumulating-spread -- The two spreads in this loop are replacements rather than accumulators: one carries this answer beside the host port, and one carries the shortened evidence replacing the refused evidence in the context record, so neither grows with the loop and the loop ends on the evidence rather than on either value. */
    for (;;) {
      /* oxlint-disable no-await-in-loop -- Each request's answer decides whether another request may be sent and what evidence it carries, so the asks are causally sequential and never independent. */
      /**
       Terminal response to the request carrying `current` evidence.
       */
      const response = await options.ask(current,);
      /* oxlint-enable no-await-in-loop */
      if (!isAdvisorSizeRefusal({
        response,
        ...(options.readsSizeRefusal === undefined ? {} : { readsSizeRefusal: options.readsSizeRefusal, }),
      },))
        return response;
      /**
       Refusal text the provider answered with, which the final refusal repeats.
       */
      const refusalText = response.errorMessage
        ?? `stopReason=${response.stopReason}`;
      /**
       Evidence shortened for one retry, or the sentinel when nothing is left.
       */
      const shrunk = shrinkAdvisorEvidence({
        serializedText: current.serializedText,
        maxChars: current.maxContextChars,
        estimateRequestTokens: options.estimateRequestTokens,
        estimateEvidenceTokens: options.estimateEvidenceTokens,
        numbers: sizeRefusalNumbers(response.errorMessage ?? '',),
      },);
      if (shrunk === EVIDENCE_CANNOT_BE_SHORTER) {
        l.debug(`${options.modelSlug} refused for size with no shorter evidence left: ${refusalText}`,);
        throw new AdvisorOutputCapacityError(
          `${options.modelSlug}: provider refused the request for its size and no shorter evidence can be sent, so its answer stands: ${refusalText}`,
        );
      }
      /**
       Characters the shortened evidence holds, which the next request carries.
       */
      const shortenedChars = shrunk.text
        .length;
      /**
       Sizes the refused request reported, named so the log line keeps one chain step per line.
       */
      const refusedChars = current.finalChars;
      l.debug(`${options.modelSlug} refused for size; asking again with ${String(shortenedChars,)} evidence characters instead of ${String(refusedChars,)}: ${refusalText}`,);
      current = {
        ...current,
        text: shrunk.text,
        maxContextChars: shrunk.maxChars,
        finalChars: shortenedChars,
        truncated: true,
        estimatedInputTokens: options.estimateRequestTokens(shrunk.text,),
      };
    }
    /* oxlint-enable oxc/no-accumulating-spread */
  })();
}

/**
 Whether a terminal response refuses the request for its size.

 Two readings, either of which is enough, because both describe one event: the
 host's own reading, which owns the wordings its routes answer with, and
 pi-ai's overflow detector, which is the list pi itself recovers from
 (`@earendil-works/pi-ai` `dist/utils/overflow.js`). A host that supplies
 neither the port nor a detector leaves every refusal a failure that this path
 does not retry.

 @param response - terminal provider response

 @param readsSizeRefusal - host's own reading, when the host supplies one

 @returns whether the evidence should be shortened and the model asked again

 @example
 ```typescript
 isAdvisorSizeRefusal({ response, readsSizeRefusal: isSizeRefusal });
 ```
 */
function isAdvisorSizeRefusal(
  {
    response,
    readsSizeRefusal,
  }: {
    readonly response: ForeignBorrowed<AssistantMessage>;
    readonly readsSizeRefusal?: AdvisorSizeRefusalReading;
  },
): boolean {
  if (response.stopReason !== 'error')
    return false;
  if (readsSizeRefusal !== undefined)
    return readsSizeRefusal(response,);
  return isContextOverflow(response,);
}

//endregion Public API
