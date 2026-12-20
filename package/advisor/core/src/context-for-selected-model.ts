/**
 Serialized-context lookup or capacity refusal for an explicitly requested model.

 @module
 */

import { AdvisorOutputCapacityError, } from './context-capacity-error.ts';
import type { AdvisorContext, } from './types.ts';

//region Public API

/**
 Return the context built for an explicitly requested model.

 @param contexts - context built per canonical slug

 @param unsizedDiagnostics - capacity diagnostic per canonical slug

 @param canonicalSlug - canonical slug of the explicitly requested model

 @returns serialized context using the requested model's own budget

 @throws {@link AdvisorOutputCapacityError} when the requested model cannot size a review

 @example
 ```typescript
 contextForSelectedModel({ contexts, unsizedDiagnostics, canonicalSlug: 'provider/model' });
 ```
 */
export function contextForSelectedModel(
  {
    contexts,
    unsizedDiagnostics,
    canonicalSlug,
  }: {
    readonly contexts: ReadonlyMap<string, AdvisorContext>;
    readonly unsizedDiagnostics: ReadonlyMap<string, string>;
    readonly canonicalSlug: string;
  },
): AdvisorContext {
  /**
   Context built for the requested model, absent when its cap cannot size a review.
   */
  const advisorContext = contexts.get(canonicalSlug,);
  if (advisorContext !== undefined)
    return advisorContext;
  /**
   Capacity diagnostic the requested model raised, absent when it was never sized.
   */
  const diagnostic = unsizedDiagnostics.get(canonicalSlug,);
  throw new AdvisorOutputCapacityError(
    diagnostic ?? `${canonicalSlug}: requested model has no context budget`,
  );
}

//endregion Public API
