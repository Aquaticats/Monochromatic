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
 One count an answer states, or that it states none.

 Absence is its own member rather than a nullish value, so a reader cannot take
 an unstated size for a count of zero.
 */
export type AdvisorStatedSize =
  { readonly stated: false }
    | {
      readonly stated: true;
      readonly tokens: number
    };

//endregion Types

//region Shapes

/* oxlint-disable no-restricted-syntax/no-regex -- Each entry is one vendor's documented refusal wording, matched by a literal pattern copied from that producer's own text; the table is a fixed list scanned once per refused request over one provider error body, every pattern is anchored on words, adds no nested quantifier, and no string-API form reads a count out of the wording around it. */
/**
 Refusal shapes that state sizes, each as the producer documents it.

 Groups are named for the size each holds, so a shape says which count it
 states and a reader cannot take one count for another. The order matters only
 for a text that matches two shapes, which no recorded refusal does; the first
 match wins so one answer yields one reading.
 */
const SIZE_REFUSAL_SHAPES: readonly RegExp[] = [
  // Anthropic: "prompt is too long: 213462 tokens > 200000 maximum".
  /prompt is too long: *(?<sent>[\d,]+) tokens? *> *(?<limit>[\d,]+) maximum/iu,
  // Claude Code's API refusal after sending: "Prompt is too long · the request is
  // ~751246 tokens (limit 200000) but this conversation is only ~555416 tokens ...".
  // Capture: `doc/handover/claude-code-mcp-advisor-grilling-evidence/two-shapes-of-a-size-refusal-from-claude-print.txt`,
  // shape two, 2026-12-20. The first count is the request size and the
  // parenthesised count is the limit, not the conversation size after them.
  /the request is ~?(?<sent>[\d,]+) tokens? \(limit (?<limit>[\d,]+)\)/iu,
  // OpenAI-compatible proxies: "Input length (265330) exceeds model's maximum
  // context length (262144).".
  /input length \((?<sent>[\d,]+)\) exceeds model'?s maximum context length \((?<limit>[\d,]+)\)/iu,
  // OpenRouter: "This endpoint's maximum context length is X tokens. However,
  // you requested about Y tokens".
  /maximum context length is (?<limit>[\d,]+) tokens?\. *however,? you requested about (?<sent>[\d,]+) tokens?/iu,
  // OpenRouter and Poolside: "Input length X exceeds the maximum allowed input
  // length of Y tokens.".
  /input length (?<sent>[\d,]+) exceeds the maximum allowed input length of (?<limit>[\d,]+) tokens?/iu,
  // Together AI: "The input (X tokens) is longer than the model's context
  // length (Y tokens).".
  /the input \((?<sent>[\d,]+) tokens?\) is longer than the model'?s context length \((?<limit>[\d,]+) tokens?\)/iu,
  // GitHub Copilot: "prompt token count of X exceeds the limit of Y".
  /prompt token count of (?<sent>[\d,]+) exceeds the limit of (?<limit>[\d,]+)/iu,
  // Kimi For Coding: "Your request exceeded model token limit: X (requested: Y)".
  /exceeded model token limit: *(?<limit>[\d,]+) *\(requested: *(?<sent>[\d,]+)\)/iu,
  // DS4: "Prompt has X tokens, but the configured context size is Y tokens".
  /prompt has (?<sent>[\d,]+) tokens?,? but the configured context size is (?<limit>[\d,]+) tokens?/iu,
  // Mistral: "Prompt contains X tokens ... too large for model with Y maximum
  // context length".
  /prompt contains (?<sent>[\d,]+) tokens?.*too large for model with (?<limit>[\d,]+) maximum context length/iu,
  // Google: "The input token count (X) exceeds the maximum number of tokens
  // allowed (Y)".
  /input token count \((?<sent>[\d,]+)\) exceeds the maximum number of tokens allowed \((?<limit>[\d,]+)\)/iu,
  // xAI: "This model's maximum prompt length is X but the request contains Y
  // tokens".
  /maximum prompt length is (?<limit>[\d,]+) but the request contains (?<sent>[\d,]+) tokens?/iu,
  // OpenAI-compatible proxies (LiteLLM): "Requested token count exceeds the
  // model's maximum context length of 131072 tokens", a limit with no size sent.
  /maximum context length of (?<limit>[\d,]+) tokens?/iu,
  // The same list's parenthesised form: "exceeds model's maximum context length
  // (262144)", a limit with no size sent.
  /maximum context length \((?<limit>[\d,]+)\)/iu,
  // DashScope and the Qwen Token Plan: "Range of input length should be [1, X]",
  // a limit with no size sent.
  /range of input length should be \[1, *(?<limit>[\d,]+)\]/iu,
  // Ollama: "prompt too long; exceeded max context length by X tokens", how far
  // over the request was with no limit stated.
  /exceeded (?:max )?context length by (?<excess>[\d,]+) tokens?/iu,
];
/* oxlint-enable no-restricted-syntax/no-regex */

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
  for (const pattern of SIZE_REFUSAL_SHAPES) {
    /**
     Match of this shape against the refusal text.
     */
    const match = pattern
      .exec(refusalText,);
    if ((match === null) || (match.groups === undefined))
      continue;
    /**
     Limit this shape names, absent when the shape states none.
     */
    const limit = readCount(match.groups
      .limit
      ?? '',);
    /**
     Size this shape says the provider counted, absent when unstated.
     */
    const sent = readCount(match.groups
      .sent
      ?? '',);
    /**
     Distance over the limit this shape names, absent when unstated.
     */
    const excess = readCount(match.groups
      .excess
      ?? '',);
    return {
      ...(limit.stated ? { limitTokens: limit.tokens, } : {}),
      ...(sent.stated ? { sentTokens: sent.tokens, } : {}),
      ...(excess.stated ? { excessTokens: excess.tokens, } : {}),
    };
  }
  return {};
}

//endregion Public API

//region Count reading

/**
 Read one captured count, tolerating the thousands separators providers print.

 @param captured - text the shape captured for one size, empty when unstated

 @returns count the shape states, or that it states none
 */
function readCount(captured: string,): AdvisorStatedSize {
  if (captured === '')
    return { stated: false, };
  /**
   Captured text, with every separator a provider groups thousands with removed.
   */
  const digits = captured
    .replaceAll(
    ',',
    '',
    )
    .replaceAll(
    '_',
    '',
    );
  /**
   Count the shape states.
   */
  const count = Number(digits,);
  return Number.isFinite(count,) && (count > 0)
    ? {
      stated: true,
      tokens: count,
    }
    : { stated: false, };
}

//endregion Count reading
