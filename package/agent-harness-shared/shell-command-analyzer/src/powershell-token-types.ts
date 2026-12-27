/**
 Splits PowerShell 7 source into words and operators the guards can read.
 
 The reader covers command mode: literals in single and double quotes,
 PowerShell here-strings, variable and subexpression expansion, comments,
 and the separators and grouping tokens a command line uses.
 A construct whose boundary this reader cannot find answers an unread reason
 instead of a guess, so the guard can let the call go on with a sentence.
 
 @module
 */

//region Types

/**
 One word token with the source spelling and the value after quoting.
 */
export type PowerShellWordToken = {
  /**
   Token discriminator.
   */
  readonly kind: 'word';
  /**
   Source text of the word, including its quotes and escapes.
   */
  readonly source: string;
  /**
   Text after quote removal, with expansions left as their source spelling.
   */
  readonly value: string;
  /**
   Literal characters only, with expansion sites left empty.
   */
  readonly literalText: string;
  /**
   Whether a variable, subexpression, or array expression computes part of the word.
   */
  readonly expands: boolean;
  /**
   PowerShell source snippets inside `$(...)` or `@(...)` in this word.
   */
  readonly nestedSources: readonly string[];
  /**
   Offset of the word's first character in the source.
   */
  readonly start: number;
  /**
   Offset just past the word's last character in the source.
   */
  readonly end: number;
  /**
   One-based line the word starts on.
   */
  readonly line: number;
};

/**
 One operator token.
 */
export type PowerShellOperatorToken = {
  /**
   Token discriminator.
   */
  readonly kind: 'operator';
  /**
   Operator text as written, such as `;`, `|`, `&&`, `(`, `{`, or `>`.
   */
  readonly text: string;
  /**
   Offset of the operator's first character in the source.
   */
  readonly start: number;
  /**
   Offset just past the operator's last character in the source.
   */
  readonly end: number;
  /**
   One-based line the operator is on.
   */
  readonly line: number;
};

/**
 One token produced by the PowerShell lexer.
 */
export type PowerShellToken = PowerShellWordToken | PowerShellOperatorToken;

/**
 Result of lexing PowerShell source.
 */
export type PowerShellTokenRead =
  | {
    /**
     Every token the reader found.
     */
    readonly ok: true;
    readonly tokens: readonly PowerShellToken[];
  }
    | {
    /**
     The lexer could not read a construct.
     */
      readonly ok: false;
      readonly reason: string;
    };

//endregion Types
