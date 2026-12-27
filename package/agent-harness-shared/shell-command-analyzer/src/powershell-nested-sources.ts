/**
 Reads nested PowerShell subexpressions and literal nested scripts.
 
 `$(...)` and `@(...)` words carry source text, while `pwsh -Command` and
 `Invoke-Expression` pass a script string; both are read as PowerShell source
 with the loop context they inherit.
 
 @module
 */

import type { PowerShellWordToken, } from './powershell-token-types.ts';
import { isPowerShellQuote, } from './powershell-quote-characters.ts';
import { readPowerShellTokens, } from './powershell-tokens.ts';
import type {
  ReadSink,
  ReadTokenRange,
} from './powershell-command-events.ts';

//region Constants

/**
 Deepest nesting of groups, script blocks and nested scripts this reader walks.
 */
export const MAX_NESTING_DEPTH = 32;

/**
 Programs whose `-Command` argument is a nested PowerShell script.
 */
const NESTED_POWERSHELL_PROGRAMS: ReadonlySet<string> = new Set([
  'pwsh',
  'pwsh.exe',
  'powershell',
  'powershell.exe',
]);

/**
 Programs that evaluate a string as PowerShell source.
 */
const INVOKE_EXPRESSION_PROGRAMS: ReadonlySet<string> = new Set([
  'invoke-expression',
  'iex',
]);

//endregion Constants

//region Nested sources

/**
 Reads the program name's last path segment for case-insensitive comparison.
 
 @param word - program word value
 
 @returns lowercase last segment after either path separator
 
 @example
 ```ts
 powerShellProgramName('C:\\Program Files\\PowerShell\\7\\pwsh.exe');
 ```
 */
export function powerShellProgramName(word: string,): string {
  /**
   Last forward slash offset.
   */
  const slash = word.lastIndexOf('/',);
  /**
   Last backslash offset.
   */
  const backslash = word.lastIndexOf('\\',);
  /**
   Offset of the last path separator, or -1 when the word has none.
   */
  const separator = Math.max(
    slash,
    backslash,
  );
  return (separator === (-1) ? word : word.slice(separator + 1,))
    .toLowerCase();
}

/**
 Reports whether a word begins as a quoted PowerShell expression.
 
 @param source - word source spelling
 
 @returns whether the word starts with a quote or a here-string opener
 
 @example
 ```ts
 startsQuoted("'literal'"); // true
 ```
 */
export function startsQuoted(source: string,): boolean {
  if (isPowerShellQuote(source.charAt(0,),))
    return true;
  return (source.charAt(0,) === '@')
    && isPowerShellQuote(source.charAt(1,),);
}

/**
 Reads a nested PowerShell source into the shared sink.
 
 @param sink - event and reason lists shared by the whole read
 
 @param source - nested PowerShell source text
 
 @param insideLoop - whether the nested source sits in a loop
 
 @param depth - nesting depth of the nested source
 
 @param readRange - walker that reads a token range into the sink
 
 @example
 ```ts
 readNestedSource({ sink, source: 'bun test', insideLoop: false, depth: 1, readRange });
 ```
 */
export function readNestedSource({
  sink,
  source,
  insideLoop,
  depth,
  readRange,
}: {
  readonly sink: ReadSink;
  readonly source: string;
  readonly insideLoop: boolean;
  readonly depth: number;
  readonly readRange: ReadTokenRange;
},): void {
  if (depth > MAX_NESTING_DEPTH) {
    sink.unreadReasons
      .push('PowerShell nesting is deeper than this reader follows',);
    return;
  }
  /**
   Tokens of the nested source.
   */
  const tokens = readPowerShellTokens({ source, },);
  if (!tokens.ok) {
    sink.unreadReasons
      .push(tokens.reason,);
    return;
  }
  readRange({
    sink,
    source,
    tokens: tokens.tokens,
    from: 0,
    to: tokens.tokens
      .length,
    insideLoop,
    depth,
    pipelineInput: false,
  },);
}

/**
 Reads nested subexpression sources carried by one word.
 
 @param sink - event and reason lists shared by the whole read
 
 @param word - word carrying nested sources
 
 @param insideLoop - whether the word sits in a loop
 
 @param depth - current nesting depth
 
 @param readRange - walker that reads a token range into the sink
 
 @example
 ```ts
 readWordNestedSources({ sink, word, insideLoop: false, depth: 0, readRange });
 ```
 */
export function readWordNestedSources({
  sink,
  word,
  insideLoop,
  depth,
  readRange,
}: {
  readonly sink: ReadSink;
  readonly word: PowerShellWordToken;
  readonly insideLoop: boolean;
  readonly depth: number;
  readonly readRange: ReadTokenRange;
},): void {
  for (const nestedSource of word.nestedSources) {
    readNestedSource({
      sink,
      source: nestedSource,
      insideLoop,
      depth: depth + 1,
      readRange,
    },);
  }
}

/**
 Sentinel returned when a command passes no nested PowerShell script word.
 */
const NO_SCRIPT_WORD: unique symbol = Symbol('nested PowerShell command carries no script word',);

/**
 Finds the argument word that carries a nested PowerShell script.
 
 @param program - normalized program name after its path segment
 
 @param words - command words, program first
 
 @returns script word, or {@link NO_SCRIPT_WORD} when the command carries none
 
 @example
 ```ts
 nestedScriptWordOf({ program: 'pwsh', words });
 ```
 */
function nestedScriptWordOf({
  program,
  words,
}: {
  readonly program: string;
  readonly words: readonly PowerShellWordToken[];
},): PowerShellWordToken | typeof NO_SCRIPT_WORD {
  if (INVOKE_EXPRESSION_PROGRAMS.has(program,))
    return words.at(1,) ?? NO_SCRIPT_WORD;
  if (!NESTED_POWERSHELL_PROGRAMS.has(program,))
    return NO_SCRIPT_WORD;
  for (let index = 1; index < words.length; index += 1) {
    /**
     Argument word inspected as a nested-script flag or its value.
     */
    const argument = words[index];
    if (argument === undefined)
      break;
    /**
     Lowercase option text.
     */
    const option = argument.value
      .toLowerCase();
    if ((option === '-command') || (option === '-c'))
      return words.at(index + 1,) ?? NO_SCRIPT_WORD;
  }
  return NO_SCRIPT_WORD;
}

/**
 Reads the literal nested script a command passes to pwsh or Invoke-Expression.
 
 @param sink - event and reason lists shared by the whole read
 
 @param words - command words, program first
 
 @param insideLoop - whether the command sits in a loop
 
 @param depth - current nesting depth
 
 @param readRange - walker that reads a token range into the sink
 
 @example
 ```ts
 readNestedPowerShellCalls({ sink, words, insideLoop: false, depth: 0, readRange });
 ```
 */
export function readNestedPowerShellCalls({
  sink,
  words,
  insideLoop,
  depth,
  readRange,
}: {
  readonly sink: ReadSink;
  readonly words: readonly PowerShellWordToken[];
  readonly insideLoop: boolean;
  readonly depth: number;
  readonly readRange: ReadTokenRange;
},): void {
  /**
   Program word of the command.
   */
  const programWord = words.at(0,);
  if (programWord === undefined)
    return;
  /**
   Normalized program name.
   */
  const program = powerShellProgramName(programWord.value,);
  /**
   Word holding the nested script source, when this command carries one.
   */
  const scriptWord = nestedScriptWordOf({
    program,
    words,
  },);
  if ((typeof scriptWord) === 'symbol')
    return;
  if (scriptWord.expands) {
    sink.unreadReasons
      .push('a nested PowerShell script is computed at run time',);
    return;
  }
  readNestedSource({
    sink,
    source: scriptWord.value,
    insideLoop,
    depth: depth + 1,
    readRange,
  },);
}

//endregion Nested sources
