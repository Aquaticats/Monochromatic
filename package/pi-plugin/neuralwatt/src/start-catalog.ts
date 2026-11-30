/**
 The catalog one start serves, decided before Pi resolves a model.

 Pi awaits an extension's asynchronous factory before it resolves `--model`
 (`@earendil-works/pi-coding-agent` 1.7.0 `docs/custom-provider.md`: "Pi waits
 for asynchronous factories before startup continues, so providers registered
 there are available to startup model selection and `pi --list-models`";
 measured 2026-11-30 in a disposable home against a stand-in provider on a local
 port). This module reads the provider's live listing inside that factory, so a
 model the provider added since the last build resolves at this start.

 The owner's answer of 2026-11-30 ("Both, build and read",
 `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`)
 makes the live list the catalog a start serves, and the recording the build
 wrote the fallback for a read that fails, times out, or maps to no serviceable
 model. Each fallback carries one line naming which of the three happened.
 @module
 */

import {
  fetchNeuralWattListing,
  mapNeuralWattListing,
  NEURALWATT_LISTING_TIMEOUT_MS,
  neuralWattListingRecording,
  type NeuralWattListingFetcher,
} from '@monochromatic-dev/agent-harness-shared-neuralwatt-listing/ts';
import {
  tagged,
  type Logger,
} from '@monochromatic-dev/logger-core/ts';
import {
  projectNeuralWattModels,
  type NeuralWattPiModel,
} from './projection.ts';

//region Types

/**
 Why the catalog generated at build serves this start instead of the live list.
 */
export type StartCatalogFallbackReason =
  | 'failed'
    | 'timed-out'
    | 'empty';

/**
 The catalog a start serves, and which read produced it.
 */
export type StartCatalog = {
  /**
   Projected models the provider serves before any refresh.
   */
  readonly models: readonly NeuralWattPiModel[];
  /**
   Read the catalog came from: the listing read now, or the build's recording.
   */
  readonly served: 'live-listing' | 'generated-recording';
  /**
   Present only when the recording serves, carrying the reason and the one line
   a start prints on standard error.
   */
  readonly fallback?: {
    readonly reason: StartCatalogFallbackReason;
    readonly message: string;
  };
};

//endregion Types

//region Failure classification

/**
 Whether a caught listing failure is the fetch bound expiring:
 `AbortSignal.timeout` rejects with a `DOMException` named `TimeoutError`, which
 the listing transport preserves as the failure's cause.

 @param error - value the listing read threw

 @returns `true` when the bound, not the endpoint, ended the read
 */
function isTimeoutFailure(error: unknown): boolean {
  if (!Error.isError(error,))
    return false;
  /**
   The failure's own cause, which the transport preserves.
   */
  const { cause, } = error;
  return Error.isError(cause,) && (cause.name === 'TimeoutError');
}

/**
 The messages of one caught failure and of its causes, from the outside in, so
 the line names what failed and why the transport says it failed.

 @param error - value the listing read threw

 @returns distinct messages joined by a colon, empty when nothing carries one
 */
function causeChainText(error: unknown,): string {
  /**
   Messages collected so far, outside in.
   */
  const messages: string[] = [];
  /**
   Values already read, so a cause loop cannot hold this walk.
   */
  const seen = new Set<unknown>();
  for (let current: unknown = error; ;) {
    if (seen.has(current,))
      break;
    seen.add(current,);
    if (!Error.isError(current,))
      break;
    /**
     Message this link carries, when it carries one the list lacks.
     */
    const message = current.message
      .trim();
    if ((message.length > 0) && (!messages.includes(message,)))
      messages.push(message,);
    current = current.cause;
  }
  return messages.join(': ',);
}

/**
 The one line a start prints when the recording serves, with every newline of a
 caught message folded to a space so standard error keeps one line.

 @param reason - which fallback this start took

 @param detail - caught text or bound to name in the line

 @param timeoutMs - bound the read used, named only for a timeout

 @returns the line, without its newline
 */
function fallbackMessage({
  reason,
  detail,
  timeoutMs,
}: {
  readonly reason: StartCatalogFallbackReason;
  readonly detail: string;
  readonly timeoutMs: number;
},): string {
  /**
   Caught text folded onto one line: every newline and tab becomes a space, and
   the joins are trimmed. A transport message is one line already; this keeps a
   multi-line refusal from being the exception.
   */
  const oneLine = detail
    .replaceAll(
    '\n',
    ' ',
    )
    .replaceAll(
    '\r',
    ' ',
    )
    .replaceAll(
    '\t',
    ' ',
    )
    .trim();
  if (reason === 'timed-out')
    return `Neuralwatt: the live listing read timed out after ${String(timeoutMs,)} ms${oneLine.length === 0 ? '' : ` (${oneLine})`}, so the catalog generated at build serves this start.`;
  if (reason === 'empty')
    return 'Neuralwatt: the live listing mapped to no serviceable model, so the catalog generated at build serves this start.';
  return `Neuralwatt: the live listing read failed${oneLine.length === 0 ? '' : ` (${oneLine})`}, so the catalog generated at build serves this start.`;
}

//endregion Failure classification

//region Public API

/**
 Project the recording the build wrote, in listing order.

 @returns the recording's projected catalog

 @example
 ```typescript
 const models = recordingCatalog();
 ```
 */
export function recordingCatalog(): NeuralWattPiModel[] {
  return projectNeuralWattModels({
    facts: mapNeuralWattListing({ listing: neuralWattListingRecording, },),
  },);
}

/**
 Read the provider's live listing now and project it, falling back to the
 recording the build wrote when that read fails, times out, or maps to no
 serviceable model.

 @param logger - package logger, re-tagged for this read

 @param fetcher - listing transport override, used by tests so no suite opens a
 connection

 @param timeoutMs - bound on the read, defaulting to the shared listing bound

 @returns the catalog to serve and which read produced it

 @example
 ```typescript
 const catalog = await readStartCatalog({ logger });
 ```
 */
export async function readStartCatalog({
  logger,
  fetcher,
  timeoutMs = NEURALWATT_LISTING_TIMEOUT_MS,
}: {
  readonly logger: Logger;
  readonly fetcher?: NeuralWattListingFetcher;
  readonly timeoutMs?: number;
},): Promise<StartCatalog> {
  /**
   Logger tagged for this read, so records name the entry point.
   */
  const l = tagged({
    tag: readStartCatalog.name,
    l: logger,
  },);
  try {
    /**
     Live listing entries the endpoint answered with.
     */
    const listing = await fetchNeuralWattListing({
      ...(fetcher === undefined ? {} : { fetcher, }),
      timeoutMs,
    },);
    /**
     Catalog the listing earns under the shared mapping and projection.
     */
    const models = projectNeuralWattModels({
      facts: mapNeuralWattListing({ listing, },),
    },);
    if (models.length > 0) {
      l.debug(`the live listing serves this start with ${String(models.length,)} models`,);
      return {
        models,
        served: 'live-listing',
      };
    }
    l.warn('the live listing mapped to no serviceable model at this start',);
    return {
      models: recordingCatalog(),
      served: 'generated-recording',
      fallback: {
        reason: 'empty',
        message: fallbackMessage({
          reason: 'empty',
          detail: '',
          timeoutMs,
        },),
      },
    };
  }
  catch (error) {
    /**
     Which fallback this failure takes: the bound expiring, or any other failure.
     */
    const reason: StartCatalogFallbackReason = isTimeoutFailure(error,)
      ? 'timed-out'
      : 'failed';
    /**
     Caught text the line names, empty for a timeout the bound already explains.
     */
    const detail = reason === 'timed-out'
      ? ''
      : causeChainText(error,);
    l.warn(`the live listing read did not answer at this start (${reason}): ${detail}`,);
    return {
      models: recordingCatalog(),
      served: 'generated-recording',
      fallback: {
        reason,
        message: fallbackMessage({
          reason,
          detail,
          timeoutMs,
        },),
      },
    };
  }
}

//endregion Public API
