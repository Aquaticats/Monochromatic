/**
 The sizes a provider's refusal for size names, read from its own text.

 A refusal that states how large the request may be, or how far over it was,
 lets the retry shorten the evidence to exactly what that answer allows. A
 refusal that states neither leaves the retry to its own rule, so this module
 answers what the text says rather than guessing.

 Every shape below is one a provider documented for itself, quoted from the
 list `@earendil-works/pi-ai` 1.7.0 keeps at `dist/utils/overflow.js`, which is
 the list pi recovers from. The comment beside each line names the producer
 that list attributes it to.

 @module
 */

//region Types

/**
 What one refusal states about sizes, in provider-counted tokens.

 Fields are separate because a refusal may state only some of them, and the
 retry must say which it read rather than claim a number the answer never gave.
 */
export type AdvisorSizeRefusalNumbers = {
  /**
   Largest request the provider would have taken, when the answer states it.
   */
  readonly limitTokens?: number;
  /**
   Size the provider counted the refused request at, when the answer states it.
   */
  readonly sentTokens?: number;
  /**
   Tokens the request exceeded the limit by, when the answer states only that.
   */
  readonly excessTokens?: number;
};

/**
 One documented refusal shape, with which captured group holds which size.
 */
type SizeRefusalShape = {
  /**
   Shape matched against the refusal text.
   */
  readonly pattern: RegExp;
  /**
   Captured group holding the largest request the provider would take.
   */
  readonly limitGroup?: number;
  /**
   Captured group holding the size the provider counted the request at.
   */
  readonly sentGroup?: number;
  /**
   Captured group holding how far over the request was.
   */
  readonly excessGroup?: number;
};

//endregion Types

//region Shapes

/**
 Refusal shapes that state sizes, each as the producer documents it.

 The order matters only for a text that matches two shapes, which no recorded
 refusal does; the first match wins so one answer yields one reading.
 */
const SIZE_REFUSAL_SHAPES: readonly SizeRefusalShape[] = [
  // Anthropic: "prompt is too long: 213462 tokens > 200000 maximum".
  {
    pattern: /prompt is too long: *([\d,]+) tokens? *> *([\d,]+) maximum/i,
    sentGroup: 1,
    limitGroup: 2,
  },
  // OpenAI-compatible proxies: "Input length (265330) exceeds model's maximum
  // context length (262144).".
  {
    pattern: /input length \(([\d,]+)\) exceeds model'?s maximum context length \(([\d,]+)\)/i,
    sentGroup: 1,
    limitGroup: 2,
  },
  // OpenRouter: "This endpoint's maximum context length is X tokens. However,
  // you requested about Y tokens".
  {
    pattern: /maximum context length is ([\d,]+) tokens?\. *however,? you requested about ([\d,]+) tokens?/i,
    limitGroup: 1,
    sentGroup: 2,
  },
  // OpenRouter and Poolside: "Input length X exceeds the maximum allowed input
  // length of Y tokens.".
  {
    pattern: /input length ([\d,]+) exceeds the maximum allowed input length of ([\d,]+) tokens?/i,
    sentGroup: 1,
    limitGroup: 2,
  },
  // Together AI: "The input (X tokens) is longer than the model's context
  // length (Y tokens).".
  {
    pattern: /the input \(([\d,]+) tokens?\) is longer than the model'?s context length \(([\d,]+) tokens?\)/i,
    sentGroup: 1,
    limitGroup: 2,
  },
  // GitHub Copilot: "prompt token count of X exceeds the limit of Y".
  {
    pattern: /prompt token count of ([\d,]+) exceeds the limit of ([\d,]+)/i,
    sentGroup: 1,
    limitGroup: 2,
  },
  // Kimi For Coding: "Your request exceeded model token limit: X (requested: Y)".
  {
    pattern: /exceeded model token limit: *([\d,]+) *\(requested: *([\d,]+)\)/i,
    limitGroup: 1,
    sentGroup: 2,
  },
  // DS4: "Prompt has X tokens, but the configured context size is Y tokens".
  {
    pattern: /prompt has ([\d,]+) tokens?,? but the configured context size is ([\d,]+) tokens?/i,
    sentGroup: 1,
    limitGroup: 2,
  },
  // Mistral: "Prompt contains X tokens ... too large for model with Y maximum
  // context length".
  {
    pattern: /prompt contains ([\d,]+) tokens?.*too large for model with ([\d,]+) maximum context length/i,
    sentGroup: 1,
    limitGroup: 2,
  },
  // Google: "The input token count (X) exceeds the maximum number of tokens
  // allowed (Y)".
  {
    pattern: /input token count \(([\d,]+)\) exceeds the maximum number of tokens allowed \(([\d,]+)\)/i,
    sentGroup: 1,
    limitGroup: 2,
  },
  // xAI: "This model's maximum prompt length is X but the request contains Y
  // tokens".
  {
    pattern: /maximum prompt length is ([\d,]+) but the request contains ([\d,]+) tokens?/i,
    limitGroup: 1,
    sentGroup: 2,
  },
  // OpenAI-compatible proxies (LiteLLM): "Requested token count exceeds the
  // model's maximum context length of 131072 tokens", a limit with no size sent.
  {
    pattern: /maximum context length of ([\d,]+) tokens?/i,
    limitGroup: 1,
  },
  // The same list's parenthesised form: "exceeds model's maximum context length
  // (262144)", a limit with no size sent.
  {
    pattern: /maximum context length \(([\d,]+)\)/i,
    limitGroup: 1,
  },
  // DashScope and the Qwen Token Plan: "Range of input length should be [1, X]",
  // a limit with no size sent.
  {
    pattern: /range of input length should be \[1, *([\d,]+)\]/i,
    limitGroup: 1,
  },
  // Ollama: "prompt too long; exceeded max context length by X tokens", how far
  // over the request was with no limit stated.
  {
    pattern: /exceeded (?:max )?context length by ([\d,]+) tokens?/i,
    excessGroup: 1,
  },
];

//endregion Shapes

//region Public API

/**
 Read the sizes one refusal states, in provider-counted tokens.

 @param refusalText - failed response's own error text

 @returns every size the text states, empty when it states none

 @example
 ```typescript
 sizeRefusalNumbers('prompt is too long: 213462 tokens > 200000 maximum');
 // { sentTokens: 213462, limitTokens: 200000 }
 ```
 */
export function sizeRefusalNumbers(refusalText: string,): AdvisorSizeRefusalNumbers {
  for (const shape of SIZE_REFUSAL_SHAPES) {
    /**
     Match of this shape against the refusal text.
     */
    const match = shape.pattern
      .exec(refusalText,);
    if (match === null)
      continue;
    /**
     Limit this shape names, absent when the shape states none.
     */
    const limitTokens = readGroup(match, shape.limitGroup,);
    /**
     Size this shape says the provider counted, absent when unstated.
     */
    const sentTokens = readGroup(match, shape.sentGroup,);
    /**
     Distance over the limit this shape names, absent when unstated.
     */
    const excessTokens = readGroup(match, shape.excessGroup,);
    return {
      ...(limitTokens === undefined ? {} : { limitTokens, }),
      ...(sentTokens === undefined ? {} : { sentTokens, }),
      ...(excessTokens === undefined ? {} : { excessTokens, }),
    };
  }
  return {};
}

//endregion Public API

//region Group reading

/**
 Read one captured count, tolerating the thousands separators providers print.

 @param match - match of a documented refusal shape

 @param group - captured group holding the count, absent for unstated sizes

 @returns parsed count, or undefined when the shape states none
 */
function readGroup(
  match: RegExpExecArray,
  group: number | undefined,
): number | undefined {
  if (group === undefined)
    return undefined;
  /**
   Captured text, with every separator a provider groups thousands with removed.
   */
  const digits = match[group]
    ?.replaceAll(
      /[,_]/g,
      '',
    );
  if ((digits === undefined) || (digits === ''))
    return undefined;
  /**
   Count the shape states.
   */
  const count = Number(digits,);
  return Number.isFinite(count,) && (count > 0) ? count : undefined;
}

//endregion Group reading
