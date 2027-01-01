/**
 Constants shared by the Advisor evidence-sizing code.

 @module
 */

//region Truncation

/**
 Marker inserted when serialized context is deterministically truncated.
 */
export const CONTEXT_TRUNCATION_MARKER =
  '\n\n[advisor: middle of serialized conversation omitted to fit maxContextChars]\n\n';

//endregion Truncation
