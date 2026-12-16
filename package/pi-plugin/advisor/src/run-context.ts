/**
 Pi host adapter assembling the shared Advisor run context.

 The shared core reads the host through three ports; this module builds
 them from pi's `ExtensionContext` (model registry, session manager, and
 pi-coding-agent serialization) exactly once per execution.

 @module
 */

import type { AssistantMessage, } from '@earendil-works/pi-ai';
import {
  convertToLlm,
  serializeConversation,
  type ExtensionContext,
} from '@earendil-works/pi-coding-agent';
import { estimateTextTokens, } from '@earendil-works/pi-ai/utils/estimate';
import { isSizeRefusal, } from '@monochromatic-dev/pi-plugin-rate-limit-fallback/ts/rate-limit-evidence.ts';
import type {
  AdvisorRunContext,
  AdvisorSizeRefusalReading,
  AdvisorTranscriptSerialization,
} from '@monochromatic-dev/agent-harness-shared-advisor/ts';
import type {
  ForeignHostCapability,
} from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';

//region Host surface

/**
 Pi context surface the adapter reads: the typed extension context plus
 the live scope getter pi exposes at runtime beyond the interface.
 */
export type PiAdvisorRunContextSource = ForeignHostCapability<ExtensionContext> & {
  /**
   Live scoped-model getter, present on the runtime context object.
   */
  readonly getScopedModels?: () => unknown;
};

//endregion Host surface

//region Transcript port

/**
 Text separator included between the system prompt and serialized context.
 */
const ADVISOR_CONTEXT_SEPARATOR = '\n\n';

/**
 Estimate Advisor request input tokens with pi's own estimator.

 Pi's estimator counts the request's text at its own characters-per-token figure
 (`estimateTextTokens`, `@earendil-works/pi-ai` `dist/utils/estimate.js`), so the
 Advisor core reads both its token estimate and its character budget from this
 one figure instead of a typed ratio.

 @param options - system prompt and serialized conversation

 @returns pi's estimated token count for the combined request text

 @example
 ```ts
 estimatePiAdvisorInputTokens({ systemPrompt: 'review carefully', contextText: '' });
 ```
 */
function estimatePiAdvisorInputTokens(
  options: Parameters<AdvisorTranscriptSerialization['estimateInputTokens']>[0],
): number {
  return estimateTextTokens(
    `${options.systemPrompt}${ADVISOR_CONTEXT_SEPARATOR}${options.contextText}`,
  );
}

/**
 Transcript serialization seam backed by pi-coding-agent conversion and
 pi's own token estimator.

 Host functions satisfy the port properties directly because the port
 parameters mirror the host's mutable message arrays.
 */
export const piAdvisorTranscriptSerialization: AdvisorTranscriptSerialization = {
  convertToLlm,
  serializeConversation,
  estimateInputTokens: estimatePiAdvisorInputTokens,
};

//endregion Transcript port

//region Size-refusal port

/**
 Pi's reading of a provider answer that refused a request for its size.

 The writer and reviewer pools own the wordings this account's routes answer
 with, one of which pi-ai's own overflow list does not read, so the advisor
 asks the package that already keeps that list instead of restating it here
 (`isSizeRefusal` in `@monochromatic-dev/pi-plugin-rate-limit-fallback`).

 @param message - terminal failed provider response as pi's adapters reported it

 @returns whether the answer refused the request for the size it was sent at

 @example
 ```ts
 readsPiSizeRefusal({ stopReason: 'error', errorMessage: '400 "Context limit exceeded"' });
 ```
 */
function readsPiSizeRefusal(message: AssistantMessage,): boolean {
  return isSizeRefusal({ message, },);
}

/**
 The port value of {@link readsPiSizeRefusal}, typed as the core's reading.
 */
const sizeRefusalReading: AdvisorSizeRefusalReading = readsPiSizeRefusal;

//endregion Size-refusal port

//region Run context
/**
 Assemble the shared Advisor run context from pi capabilities.

 @param ctx - pi extension context

 @returns run context wiring the three Advisor ports to pi

 @example
 ```typescript
 const result = await runAdvisorCore({ ctx: toAdvisorRunContext(ctx), config });
 ```
 */
export function toAdvisorRunContext(
  ctx: PiAdvisorRunContextSource,
): ForeignHostCapability<AdvisorRunContext> {
  return {
    modelRegistry: ctx
      .modelRegistry,
    transcript: {
      ...piAdvisorTranscriptSerialization,
      buildContextEntries(): ReturnType<typeof ctx.sessionManager.buildContextEntries> {
        return ctx.sessionManager
          .buildContextEntries();
      },
    },
    cwd: ctx.cwd,
    readsSizeRefusal: sizeRefusalReading,
    ...(ctx.model
      === undefined ? {} : { model: ctx.model, }),
    ...(ctx.getScopedModels
      === undefined ? {} : { getScopedModels: ctx.getScopedModels, }),
    ...(ctx.scopedModels
      === undefined ? {} : { scopedModels: ctx.scopedModels, }),
  };
}

//endregion Run context
