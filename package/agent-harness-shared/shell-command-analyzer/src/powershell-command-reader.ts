/**
 Walks PowerShell 7 tokens into statements, loop context and nested sources.
 
 A loop condition and body carry the loop mark so a process-name lookup
 inside one is seen as a wait loop, and script blocks and parenthesized
 expressions are walked recursively for the commands they hold.
 
 @module
 */

import {
  MAX_NESTING_DEPTH,
  readNestedSource,
  startsQuoted,
  type PowerShellEvent,
  type ReadSink,
  type ReadTokenRange,
} from './powershell-command-events.ts';
import {
  findClosingToken,
  isOperator,
  isStatementSeparator,
  readStatement,
  type StatementRead,
} from './powershell-statement-reading.ts';
import type {
  PowerShellOperatorToken,
  PowerShellToken,
} from './powershell-token-types.ts';

//region Types

/**
 Result of reading one PowerShell source text.
 */
export type PowerShellSourceRead = {
  /**
   Commands and path assignments in walk order.
   */
  readonly events: readonly PowerShellEvent[];
  /**
   Constructs the reader could not follow.
   */
  readonly unreadReasons: readonly string[];
};

//endregion Types

//region Constants

/**
 Keywords whose parentheses and body are loop context.
 */
const LOOP_KEYWORDS: ReadonlySet<string> = new Set([
  'while',
  'until',
  'for',
  'foreach',
]);

/**
 Keywords whose whole construct this reader does not follow.
 */
const UNREAD_KEYWORDS: ReadonlySet<string> = new Set([
  'class',
  'enum',
  'using',
  'data',
  'configuration',
  'workflow',
]);

//endregion Constants

//region Control flow

/**
 Reads a loop construct whose keyword starts at one index.
 
 @param sink - event and reason lists shared by the whole read
 
 @param source - source text the loop comes from
 
 @param tokens - token list holding the loop
 
 @param startIndex - index of the loop keyword
 
 @param limit - exclusive end index of the token range
 
 @param depth - current nesting depth
 
 @param keyword - lowercase loop keyword text
 
 @returns next token index and separator after the loop
 
 @example
 ```ts
 readLoopKeyword({ sink, source: 'while ($true) { pgrep x }', tokens, startIndex: 0, limit: tokens.length, depth: 0, keyword: 'while' });
 ```
 */
function readLoopKeyword({
  sink,
  source,
  tokens,
  startIndex,
  limit,
  depth,
  keyword,
}: {
  readonly sink: ReadSink;
  readonly source: string;
  readonly tokens: readonly PowerShellToken[];
  readonly startIndex: number;
  readonly limit: number;
  readonly depth: number;
  readonly keyword: string;
},): StatementRead {
  /**
   Reader position after the keyword.
   */
  const state = {
    index: startIndex + 1,
  };
  if (keyword === 'do') {
    /**
     Token following `do`, which opens its body block or single statement.
     */
    const bodyToken = tokens[state.index];
    if (isOperator(bodyToken, '{',)) {
      /**
       Closing token of the loop body.
       */
      const closeIndex = findClosingToken({
        tokens,
        openIndex: state.index,
        limit,
      },);
      if (closeIndex === (-1)) {
        sink.unreadReasons.push('an unclosed `{`',);
        return {
          nextIndex: limit,
          separator: 'end',
        };
      }
      readTokenRange({
        sink,
        source,
        tokens,
        from: state.index + 1,
        to: closeIndex,
        insideLoop: true,
        depth: depth + 1,
        pipelineInput: false,
      },);
      state.index = closeIndex + 1;
    }
    else if (state.index < limit) {
      /**
       Single-statement loop body.
       */
      const body = readStatement({
        sink,
        source,
        tokens,
        startIndex: state.index,
        limit,
        insideLoop: true,
        readsPipelineInput: false,
        depth,
        readRange: readTokenRange,
      },);
      state.index = body.nextIndex;
    }
    /**
     Token after the `do` body, checked for its trailing `while` or `until` condition.
     */
    const trailing = tokens[state.index];
    if ((trailing?.kind === 'word')
      && ((trailing.value.toLowerCase() === 'while') || (trailing.value.toLowerCase() === 'until'))) {
      state.index += 1;
      if (isOperator(tokens[state.index], '(',)) {
        /**
         Closing token of the loop condition.
         */
        const closeIndex = findClosingToken({
          tokens,
          openIndex: state.index,
          limit,
        },);
        if (closeIndex === (-1)) {
          sink.unreadReasons.push('an unclosed `(`',);
          return {
            nextIndex: limit,
            separator: 'end',
          };
        }
        readTokenRange({
          sink,
          source,
          tokens,
          from: state.index + 1,
          to: closeIndex,
          insideLoop: true,
          depth: depth + 1,
          pipelineInput: false,
        },);
        state.index = closeIndex + 1;
      }
    }
    return {
      nextIndex: state.index,
      separator: 'end',
    };
  }
  if (isOperator(tokens[state.index], '(',)) {
    /**
     Closing token of the loop condition.
     */
    const closeIndex = findClosingToken({
      tokens,
      openIndex: state.index,
      limit,
    },);
    if (closeIndex === (-1)) {
      sink.unreadReasons.push('an unclosed `(`',);
      return {
        nextIndex: limit,
        separator: 'end',
      };
    }
    readTokenRange({
      sink,
      source,
      tokens,
      from: state.index + 1,
      to: closeIndex,
      insideLoop: true,
      depth: depth + 1,
      pipelineInput: false,
    },);
    state.index = closeIndex + 1;
  }
  if (isOperator(tokens[state.index], '{',)) {
    /**
     Closing token of the loop body.
     */
    const closeIndex = findClosingToken({
      tokens,
      openIndex: state.index,
      limit,
    },);
    if (closeIndex === (-1)) {
      sink.unreadReasons.push('an unclosed `{`',);
      return {
        nextIndex: limit,
        separator: 'end',
      };
    }
    readTokenRange({
      sink,
      source,
      tokens,
      from: state.index + 1,
      to: closeIndex,
      insideLoop: true,
      depth: depth + 1,
      pipelineInput: false,
    },);
    state.index = closeIndex + 1;
  }
  else if (state.index < limit) {
    /**
     Single-statement loop body.
     */
    const body = readStatement({
      sink,
      source,
      tokens,
      startIndex: state.index,
      limit,
      insideLoop: true,
      readsPipelineInput: false,
      depth,
      readRange: readTokenRange,
    },);
    state.index = body.nextIndex;
  }
  return {
    nextIndex: state.index,
    separator: 'end',
  };
}

/**
 Reads the tokens of one PowerShell source range into the shared sink.
 
 @param input - range, source, sink and nesting state
 
 @example
 ```ts
 readTokenRange({ sink, source, tokens, from: 0, to: tokens.length, insideLoop: false, depth: 0, pipelineInput: false });
 ```
 */
function readTokenRange(input: Parameters<ReadTokenRange>[0],): void {
  /**
   Destructured range and sink state.
   */
  const {
    sink,
    source,
    tokens,
    from,
    to,
    insideLoop,
    depth,
    pipelineInput,
  } = input;
  if (depth > MAX_NESTING_DEPTH) {
    sink.unreadReasons.push('PowerShell nesting is deeper than this reader follows',);
    return;
  }
  /**
   Reader position and pipeline state between statements.
   */
  const state = {
    index: from,
    pipelineInput,
  };
  while (state.index < to) {
    /**
     Token at the current position.
     */
    const token = tokens[state.index];
    if (token === undefined)
      break;
    if ((token.kind === 'operator') && isStatementSeparator(token.text,)) {
      state.pipelineInput = token.text === '|';
      state.index += 1;
      continue;
    }
    if ((token.kind === 'operator')
      && ((token.text === ')') || (token.text === '}'))) {
      sink.unreadReasons.push(`an unmatched \`${token.text}\``,);
      state.index += 1;
      continue;
    }
    if ((token.kind === 'word') && (!startsQuoted(token.source,))) {
      /**
       Lowercase keyword candidate.
       */
      const keyword = token.value.toLowerCase();
      if (UNREAD_KEYWORDS.has(keyword,)) {
        sink.unreadReasons.push(`the PowerShell construct \`${token.value}\` is not read by this guard`,);
        state.index += 1;
        continue;
      }
      if ((LOOP_KEYWORDS.has(keyword,)) || (keyword === 'do')) {
        /**
         What the loop reading consumed.
         */
        const loop = readLoopKeyword({
          sink,
          source,
          tokens,
          startIndex: state.index,
          limit: to,
          depth,
          keyword,
        },);
        state.index = loop.nextIndex;
        state.pipelineInput = false;
        continue;
      }
    }
    /**
     Statement read from the current position.
     */
    const statement = readStatement({
      sink,
      source,
      tokens,
      startIndex: state.index,
      limit: to,
      insideLoop,
      readsPipelineInput: state.pipelineInput,
      depth,
      readRange: readTokenRange,
    },);
    state.index = statement.nextIndex;
    state.pipelineInput = statement.separator === '|';
  }
}

//endregion Control flow

//region Public read

/**
 Reads one PowerShell source text into commands and path assignments.
 
 @param source - PowerShell command or script text
 
 @returns events in walk order and the constructs the reader could not follow
 
 @example
 ```ts
 readPowerShellCommands({ source: 'Remove-Item -Recurse $target' });
 ```
 */
export function readPowerShellCommands({ source, }: { readonly source: string; },): PowerShellSourceRead {
  /**
   Shared event and reason lists.
   */
  const sink: ReadSink = {
    events: [],
    unreadReasons: [],
  };
  readNestedSource({
    sink,
    source,
    insideLoop: false,
    depth: 0,
    readRange: readTokenRange,
  },);
  return {
    events: sink.events,
    unreadReasons: sink.unreadReasons,
  };
}

//endregion Public read
