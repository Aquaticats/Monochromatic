/**
 Builds PowerShell command and assignment events from statement words.
 
 The statement walker hands the words of one statement here, and this module
 turns them into a command record or an environment assignment, reads the
 subexpressions words carry, and follows literal nested pwsh scripts.
 
 @module
 */

import type {
  PowerShellToken,
  PowerShellWordToken,
} from './powershell-tokens.ts';
import { readPowerShellTokens, } from './powershell-tokens.ts';

//region Types

/**
 One command invocation read from PowerShell source.
 */
export type PowerShellCommand = {
  /**
   Command name followed by its arguments.
   */
  readonly words: readonly PowerShellWordToken[];
  /**
   Source text of the command as written.
   */
  readonly source: string;
  /**
   One-based line the command starts on.
   */
  readonly line: number;
  /**
   Whether the command sits in a loop's condition or body.
   */
  readonly insideLoop: boolean;
  /**
   Whether a pipeline supplies the command's input.
   */
  readonly readsPipelineInput: boolean;
};

/**
 One assignment to an environment variable that a later command inherits.
 */
export type PowerShellPathAssignment = {
  /**
   Variable word on the left side of the assignment.
   */
  readonly variable: PowerShellWordToken;
  /**
   Assignment operator as written.
   */
  readonly operator: '=' | '+=';
  /**
   Words on the right side of the assignment.
   */
  readonly valueWords: readonly PowerShellWordToken[];
};

/**
 One event a check reads in source order.
 */
export type PowerShellEvent =
  | {
    /**
     Event discriminator.
     */
    readonly kind: 'command';
    /**
     Command invocation the event carries.
     */
    readonly command: PowerShellCommand;
  }
  | {
    /**
     Event discriminator.
     */
    readonly kind: 'path-assignment';
    /**
     Assignment the event carries.
     */
    readonly assignment: PowerShellPathAssignment;
  };

/**
 Mutable event and reason lists shared across nested sources.
 */
export type ReadSink = {
  /**
   Events appended in walk order.
   */
  readonly events: PowerShellEvent[];
  /**
   Reasons the reader could not follow a construct.
   */
  readonly unreadReasons: string[];
};

/**
 One element a statement carries before it becomes a command or assignment.
 */
export type StatementElement =
  | {
    /**
     Element discriminator.
     */
    readonly kind: 'word';
    /**
     Word token carried.
     */
    readonly word: PowerShellWordToken;
  }
  | {
    /**
     Element discriminator.
     */
    readonly kind: 'symbol';
    /**
     Symbol text carried.
     */
    readonly text: string;
  };

/**
 Walker that reads one token range of a PowerShell source into a sink.
 */
export type ReadTokenRange = (input: {
  readonly sink: ReadSink;
  readonly source: string;
  readonly tokens: readonly PowerShellToken[];
  readonly from: number;
  readonly to: number;
  readonly insideLoop: boolean;
  readonly depth: number;
  readonly pipelineInput: boolean;
},) => void;

//endregion Types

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
  const separator = Math.max(slash, backslash,);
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
  return source.startsWith('\'',)
    || source.startsWith('"',)
    || source.startsWith('@\'',)
    || source.startsWith('@"',);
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
    sink.unreadReasons.push('PowerShell nesting is deeper than this reader follows',);
    return;
  }
  /**
   Tokens of the nested source.
   */
  const tokens = readPowerShellTokens({ source, },);
  if (!tokens.ok) {
    sink.unreadReasons.push(tokens.reason,);
    return;
  }
  readRange({
    sink,
    source,
    tokens: tokens.tokens,
    from: 0,
    to: tokens.tokens.length,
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
function readWordNestedSources({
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
function readNestedPowerShellCalls({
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
  let scriptWord: PowerShellWordToken | undefined;
  if (INVOKE_EXPRESSION_PROGRAMS.has(program,)) {
    scriptWord = words.at(1,);
  }
  else if (NESTED_POWERSHELL_PROGRAMS.has(program,)) {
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
      const option = argument.value.toLowerCase();
      if ((option === '-command') || (option === '-c')) {
        scriptWord = words.at(index + 1,);
        break;
      }
    }
  }
  if (scriptWord === undefined)
    return;
  if (scriptWord.expands) {
    sink.unreadReasons.push('a nested PowerShell script is computed at run time',);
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

//region Statement commands

/**
 Processes a statement's command words or its assignment.
 
 @param sink - event and reason lists shared by the whole read
 
 @param source - source text the statement came from
 
 @param elements - statement elements in source order
 
 @param insideLoop - whether the statement sits in a loop
 
 @param readsPipelineInput - whether a pipeline supplies its input
 
 @param callOperator - whether a `&` call operator opened the statement
 
 @param depth - current nesting depth
 
 @param readRange - walker that reads a token range into the sink
 
 @example
 ```ts
 processStatementElements({ sink, source: 'bun test', elements, insideLoop: false, readsPipelineInput: false, callOperator: false, depth: 0, readRange });
 ```
 */
export function processStatementElements({
  sink,
  source,
  elements,
  insideLoop,
  readsPipelineInput,
  callOperator,
  depth,
  readRange,
}: {
  readonly sink: ReadSink;
  readonly source: string;
  readonly elements: readonly StatementElement[];
  readonly insideLoop: boolean;
  readonly readsPipelineInput: boolean;
  readonly callOperator: boolean;
  readonly depth: number;
  readonly readRange: ReadTokenRange;
},): void {
  /**
   Words the statement carries.
   */
  const words = elements
    .flatMap(function wordOf(element,): readonly PowerShellWordToken[] {
      return element.kind === 'word' ? [element.word,] : [];
    },);
  for (const word of words) {
    readWordNestedSources({
      sink,
      word,
      insideLoop,
      depth,
      readRange,
    },);
  }
  /**
   First word of the statement.
   */
  const first = words.at(0,);
  if (first === undefined)
    return;
  /**
   Whether the first word is a variable on the left of an assignment.
   */
  const startsVariable = first.source.startsWith('$',);
  /**
   Second element checked for an assignment operator.
   */
  const second = elements.at(1,);
  if (startsVariable
    && (second?.kind === 'symbol')
    && ((second.text === '=') || (second.text === '+='))) {
    sink.events.push({
      kind: 'path-assignment',
      assignment: {
        variable: first,
        operator: second.text === '=' ? '=' : '+=',
        valueWords: elements
          .slice(2,)
          .flatMap(function rightWord(element,): readonly PowerShellWordToken[] {
            return element.kind === 'word' ? [element.word,] : [];
          },),
      },
    },);
    processStatementElements({
      sink,
      source,
      elements: elements.slice(2,),
      insideLoop,
      readsPipelineInput: false,
      callOperator: false,
      depth,
      readRange,
    },);
    return;
  }
  if (first.expands && startsVariable) {
    if (callOperator)
      sink.unreadReasons.push('a command name is computed at run time',);
    return;
  }
  if (first.source.startsWith('[',)) {
    sink.unreadReasons.push('a .NET type member call is not read by this guard',);
    return;
  }
  if (first.source.startsWith('{',)
    || first.source.startsWith('@(',)
    || first.source.startsWith('(',)) {
    if (callOperator && !first.source.startsWith('{',))
      sink.unreadReasons.push('a command name is computed at run time',);
    return;
  }
  if (startsQuoted(first.source,) && (!callOperator))
    return;
  /**
   Last word of the command, which decides where its source text ends.
   */
  const last = words.at(-1,);
  if (last === undefined)
    return;
  /**
   Command invocation built from the statement.
   */
  const command: PowerShellCommand = {
    words,
    source: source.slice(
      first.start,
      last.end,
    ),
    line: first.line,
    insideLoop,
    readsPipelineInput,
  };
  sink.events.push({
    kind: 'command',
    command,
  },);
  readNestedPowerShellCalls({
    sink,
    words,
    insideLoop,
    depth,
    readRange,
  },);
}

//endregion Statement commands
