/**
 Built-artifact tests for the size-refusal reading review callers share.

 The reading delegates recognition to Pi's own overflow detector, so a review path and
 Pi's own compaction agree on every wording Pi learns, and adds the one wording caught
 on this machine that Pi's list misses. Figures are read whatever the recognition,
 because which figure is a ceiling is the caller's rule.
 
 @module
 */

import { isContextOverflow, } from '@earendil-works/pi-ai';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  readProviderSizeRefusal,
  StructuredReviewProviderError,
  type ProviderSizeRefusalReading,
} from '../dist/final/node/index.mjs';

//region Recorded refusal texts

/**
 Synthetic's refusal as four runs of 2026-11-29 carry it, verbatim from
 `package/pi-plugin/rate-limit-fallback/doc/captures.md`, "Synthetic's size refusal, quoted form".

 It names no count of its own, and Pi 1.7.0's overflow list reads none of its words.
 */
const SYNTHETIC_SIZE_REFUSAL = '400 "Context limit exceeded"';

/**
 A body in the shape the recorded stand-in member refused with, from
 `package/pi-plugin/rate-limit-fallback/doc/hybrid-native-virtual-model-prototype.md` line 228:
 `400: {"error":{"message":"Input length (148179) exceeds model's maximum context length (140000)."…`.

 The two counts are the ones that capture holds; both are characters in that stand-in,
 which is why the reading reports figures without deciding what unit they are.
 */
const NUMBERED_SIZE_REFUSAL =
  '400: {"error":{"message":"Input length (148179) exceeds model\'s maximum context length (140000)."}}';

/**
 A wording Pi's own list reads, in the form Pi's composer writes for an OpenAI-compatible
 proxy (`<status>: <body>`, `@earendil-works/pi-ai` dist/utils/error-body.js).
 */
const OVERFLOW_LIST_REFUSAL = '400 Context window exceeded';

/**
 A 400 in the adapter's quoted shape whose text names no size.

 Made up: no provider on this machine answers this text, and it is the boundary at which
 a failure ends the attempt at the candidate that produced it
 (`package/pi-plugin/rate-limit-fallback/doc/captures.md`, "Made-up texts").
 */
const UNRECOGNIZED_REFUSAL = '400 "Request rejected"';

/**
 A rate limit, which names no size and is never a refusal this path reads.
 */
const RATE_LIMIT_REFUSAL = '429: {"error":{"message":"rate limit exceeded"}}';

//endregion Recorded refusal texts

//region Fixtures

/**
 Provider that answered the recorded refusals above.
 */
const REFUSING_PROVIDER = 'synthetic';

/**
 Build one terminal provider failure carrying a refusal text.

 @param errorMessage - provider diagnostic the failure carries

 @returns failure the review transport raises for a refused request
 */
function providerFailure(
  { errorMessage, }: { readonly errorMessage: string; },
): StructuredReviewProviderError {
  return new StructuredReviewProviderError({
    stopReason: 'error',
    errorMessage,
  },);
}

/**
 Read one refusal text through the shipped reader.

 @param errorMessage - provider diagnostic to read

 @param provider - provider that answered

 @returns the reading under test
 */
function read(
  {
    errorMessage = SYNTHETIC_SIZE_REFUSAL,
    provider = REFUSING_PROVIDER,
  }: {
    readonly errorMessage?: string;
    readonly provider?: string;
  } = {},
): ProviderSizeRefusalReading {
  return readProviderSizeRefusal({
    error: providerFailure({ errorMessage, },),
    provider,
  },);
}

//endregion Fixtures

await describe({
  name: readProviderSizeRefusal.name,
  children: [
    //region Which refusals are refusals for size

    it({
      name: 'reads the recorded wording that Pi’s own overflow list misses',
      fn: async () => {
        expect(read(),).toEqual({
          refusedForSize: true,
          figures: [],
        },);
        // Control: Pi's own list does not read this wording, which is why this reader does.
        expect(isContextOverflow({
          role: 'assistant',
          content: [],
          api: 'openai-completions',
          provider: REFUSING_PROVIDER,
          model: '',
          usage: {
            input: 0,
            output: 0,
            cacheRead: 0,
            cacheWrite: 0,
            totalTokens: 0,
            cost: {
              input: 0,
              output: 0,
              cacheRead: 0,
              cacheWrite: 0,
              total: 0,
            },
          },
          stopReason: 'error',
          errorMessage: SYNTHETIC_SIZE_REFUSAL,
          timestamp: 0,
        },),).toBe(false,);
      },
    },),
    it({
      name: 'reads a wording Pi’s own overflow list already knows',
      fn: async () => {
        expect(read({ errorMessage: OVERFLOW_LIST_REFUSAL, },),).toEqual({
          refusedForSize: true,
          figures: [],
        },);
      },
    },),
    it({
      name: 'does not read a failure that names no size',
      fn: async () => {
        expect(read({ errorMessage: UNRECOGNIZED_REFUSAL, },),).toEqual({ refusedForSize: false, },);
        expect(read({ errorMessage: RATE_LIMIT_REFUSAL, },),).toEqual({ refusedForSize: false, },);
      },
    },),
    it({
      name: 'does not read an aborted request as a refusal for size',
      fn: async () => {
        expect(readProviderSizeRefusal({
          error: new StructuredReviewProviderError({
            stopReason: 'aborted',
            errorMessage: SYNTHETIC_SIZE_REFUSAL,
          },),
          provider: REFUSING_PROVIDER,
        },),).toEqual({ refusedForSize: false, },);
      },
    },),

    //endregion Which refusals are refusals for size

    //region The figures a refused request leaves to shorten by

    it({
      name: 'reads the counts a refusal names and skips the status it opens with',
      fn: async () => {
        expect(read({ errorMessage: NUMBERED_SIZE_REFUSAL, },),).toEqual({
          refusedForSize: true,
          figures: [148_179, 140_000,],
        },);
      },
    },),
    it({
      name: 'reads figures a refusal groups by thousands',
      fn: async () => {
        expect(read({
          errorMessage: '400: {"error":{"message":"Input length (265,330) exceeds model\'s maximum context length (262,144)."}}',
        },),).toEqual({
          refusedForSize: true,
          figures: [265_330, 262_144,],
        },);
      },
    },),
    it({
      name: 'reads a body without a leading status from its first figure',
      fn: async () => {
        expect(read({
          errorMessage: 'prompt is too long: 213462 tokens > 200000 maximum',
        },),).toEqual({
          refusedForSize: true,
          figures: [213_462, 200_000,],
        },);
      },
    },),

    //endregion The figures a refused request leaves to shorten by
  ],
},);
