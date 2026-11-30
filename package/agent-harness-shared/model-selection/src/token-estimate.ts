/**
 Text-only token estimates shared by Advisor host adapters.

 @module
 */

//region Estimate policy

/**
 UTF-16 code units per estimated token, preserving the text-only estimate
 measured against Pi 1.5.0. This heuristic is not a model tokenizer, and it
 belongs to {@link estimateAdvisorInputTokens} alone: read a character budget
 from the estimator in hand with {@link maximumTextCharactersForTokens} instead
 of multiplying a typed ratio.

 @example
 ```ts
 const contextChars = availableTokens * TOKEN_ESTIMATE_CHARS_PER_TOKEN;
 ```
 */
export const TOKEN_ESTIMATE_CHARS_PER_TOKEN = 4;

/**
 Text separator included between the system prompt and serialized context.
 */
const ADVISOR_CONTEXT_SEPARATOR = '\n\n';

//endregion Estimate policy

//region Types

/**
 Options for estimating Advisor-style request input tokens.
 */
export type EstimateAdvisorTokensOptions = {
  /**
   Advisor model system prompt.
   */
  readonly systemPrompt: string;
  /**
   Serialized conversation context.
   */
  readonly contextText: string;
};

/**
 Options for reading a character budget out of a host token estimator.
 */
export type MaximumTextCharactersOptions = {
  /**
   Host estimator whose own count decides the budget.
   */
  readonly estimateTokens: (text: string) => number;
  /**
   Token budget the text must fit.
   */
  readonly tokens: number;
};

//endregion Types

//region Character budget search

/**
 Probe character repeated to a length the estimator is asked about.

 A single code unit keeps the probe's length and the estimator's own string
 length in step, so a length-counting estimator answers about exactly the
 requested number of characters.
 */
const PROBE_CHARACTER = 'x';

/**
 Doublings of a probe whose count did not rise before the search gives up.

 One flat doubling can happen while the probe is shorter than the estimator's
 first token boundary; a second means the estimator does not follow text length,
 so no longer text can earn a larger token count.
 */
const FLAT_PROBE_DOUBLINGS = 2;

//endregion Character budget search

//region Public API

/**
 Largest text length whose estimated tokens fit a budget, read from the estimator.

 The characters-per-token figure is taken from the estimator in hand rather
 than typed: the search doubles a probe until the estimate exceeds the budget,
 then halves the remaining gap, so exactly the largest length the estimator
 accepts is returned. An estimator whose count stops rising when the probe
 doubles cannot express a larger budget, and the last verified length stands.

 @param options - host estimator and the token budget the text must fit

 @returns largest character count the estimator fits in the budget, `0` when no room exists

 @example
 ```typescript
 maximumTextCharactersForTokens({ estimateTokens: estimateTextTokens, tokens: 1000 });
 ```
 */
export function maximumTextCharactersForTokens(
  options: MaximumTextCharactersOptions,
): number {
  /**
   Whether the caller offered any room at all.
   */
  const anyRoom = Number.isFinite(options.tokens,) && (options.tokens >= 1);
  if (!anyRoom)
    return 0;
  /**
   Longest probe length the estimator accepted so far.
   */
  let fitting = 0;
  /**
   Probe length under test, doubled while the estimator still accepts it.
   */
  let probeLength = 1;
  /**
   Previous doubling's token count, used to notice an estimator blind to length.
   */
  let previousCount = 0;
  /**
   Consecutive doublings whose count did not rise.
   */
  let flatDoublings = 0;
  /**
   Token count the current probe length costs.
   */
  let counted = options.estimateTokens(PROBE_CHARACTER
    .repeat(probeLength,),);
  while (counted
    <= options.tokens) {
    fitting = probeLength;
    flatDoublings = counted === previousCount ? (flatDoublings + 1) : 0;
    if (flatDoublings
      >= FLAT_PROBE_DOUBLINGS)
      return fitting;
    previousCount = counted;
    probeLength *= 2;
    counted = options.estimateTokens(PROBE_CHARACTER
      .repeat(probeLength,),);
  }
  /**
   Shortest probe length the estimator rejected.
   */
  let rejecting = probeLength;
  while ((rejecting
    - fitting)
    > 1) {
    /**
     Probe length bisecting the accepted and rejected bounds.
     */
    const middle = fitting
      + Math.floor((rejecting
        - fitting)
        / 2,);
    if (options.estimateTokens(PROBE_CHARACTER
      .repeat(middle,),)
      <= options.tokens)
      fitting = middle;
    else
      rejecting = middle;
  }
  return fitting;
}

/**
 Estimate Advisor text without importing a host SDK or allocating a combined message.

 Counts JavaScript string code units, including the prompt/context separator,
 and rounds up once for the entire request. Empty input still includes the
 separator. The estimate deliberately retains the previous text-only policy.

 @param options - system prompt and serialized conversation

 @returns estimated token count

 @example
 ```typescript
 estimateAdvisorInputTokens({ systemPrompt, contextText });
 ```
 */
export function estimateAdvisorInputTokens(
  options: EstimateAdvisorTokensOptions,
): number {
  return Math.ceil(
    (options.systemPrompt
      .length
      + ADVISOR_CONTEXT_SEPARATOR.length
      + options.contextText
        .length)
      / TOKEN_ESTIMATE_CHARS_PER_TOKEN,
  );
}

//endregion Public API
