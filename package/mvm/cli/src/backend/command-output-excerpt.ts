/**
 How much of a command's output a message quotes: its beginning, its end and its
 length, so that a refusal can be read however much the command printed.

 @module
 */

/**
 Characters quoted from each end of a long output. A choice for a person reading
 a terminal, not a measurement: a machine-types listing that arrived cut off was
 quoted whole, 11 to 18 megabytes in one message, on 2026-12-24 (issue 7302).
 */
export const QUOTED_END_CHARACTERS = 1_000;

/**
 The words of a command's output as a message quotes them. For quoting only: what
 is left out of the middle cannot be matched any more, so whatever reads the
 command's words to decide something reads them before this.

 @param text - output, already masked, so that no identifier is cut in half
 before it is recognized

 @returns the text as it is when its two ends would cover it, else its beginning,
 how much of how much is left out, and its end

 @example
 ```ts
 const quoted = excerptOfCommandOutput(maskedText);
 ```
 */
export function excerptOfCommandOutput(text: string,): string {
  /**
   Longest text its two ends cover.
   */
  const covered = QUOTED_END_CHARACTERS + QUOTED_END_CHARACTERS;
  if (text.length <= covered)
    return text;
  /**
   Characters between the two quoted ends.
   */
  const leftOut = text.length - covered;
  return `${
    text.slice(
      0,
      QUOTED_END_CHARACTERS,
    )
  }\n[... ${String(leftOut,)} of ${String(text.length,)} characters left out ...]\n${text.slice(-QUOTED_END_CHARACTERS,)}`;
}
