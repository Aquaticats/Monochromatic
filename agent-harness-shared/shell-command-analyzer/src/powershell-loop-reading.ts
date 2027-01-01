/**
 Reads a PowerShell loop construct and marks its condition and body.
 
 `while`, `until`, `for` and `foreach` mark both the condition and body,
 while `do` marks its body and the trailing condition.
 
 @module
 */

import type {
  ReadSink,
  ReadTokenRange,
} from './powershell-command-events.ts';
import {
  findClosingToken,
  isOperator,
  NO_POWERSHELL_TOKEN,
  readStatement,
  type StatementRead,
} from './powershell-statement-reading.ts';
import type { PowerShellToken, } from './powershell-token-types.ts';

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
export function readLoopKeyword({
  sink,
  source,
  tokens,
  startIndex,
  limit,
  depth,
  keyword,
  readRange,
}: {
  readonly sink: ReadSink;
  readonly source: string;
  readonly tokens: readonly PowerShellToken[];
  readonly startIndex: number;
  readonly limit: number;
  readonly depth: number;
  readonly keyword: string;
  readonly readRange: ReadTokenRange;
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
    if (isOperator({
      token: bodyToken ?? NO_POWERSHELL_TOKEN,
      text: '{',
    })) {
      /**
       Closing token of the loop body.
       */
      const closeIndex = findClosingToken({
        tokens,
        openIndex: state.index,
        limit,
      },);
      if (closeIndex === (-1)) {
        sink.unreadReasons
          .push('an unclosed `{`',);
        return {
          nextIndex: limit,
          separator: 'end',
        };
      }
      readRange({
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
        readRange,
      },);
      state.index = body.nextIndex;
    }
    /**
     Token after the `do` body, checked for its trailing `while` or `until` condition.
     */
    const trailing = tokens[state.index];
    if ((trailing?.kind === 'word')
      && ((trailing.value
        .toLowerCase()
        === 'while') || (trailing.value
          .toLowerCase()
          === 'until'))) {
      state.index += 1;
      if (isOperator({
        token: tokens[state.index] ?? NO_POWERSHELL_TOKEN,
        text: '(',
      })) {
        /**
         Closing token of the loop condition.
         */
        const closeIndex = findClosingToken({
          tokens,
          openIndex: state.index,
          limit,
        },);
        if (closeIndex === (-1)) {
          sink.unreadReasons
            .push('an unclosed `(`',);
          return {
            nextIndex: limit,
            separator: 'end',
          };
        }
        readRange({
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
  if (isOperator({
    token: tokens[state.index] ?? NO_POWERSHELL_TOKEN,
    text: '(',
  })) {
    /**
     Closing token of the loop condition.
     */
    const closeIndex = findClosingToken({
      tokens,
      openIndex: state.index,
      limit,
    },);
    if (closeIndex === (-1)) {
      sink.unreadReasons
        .push('an unclosed `(`',);
      return {
        nextIndex: limit,
        separator: 'end',
      };
    }
    readRange({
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
  if (isOperator({
    token: tokens[state.index] ?? NO_POWERSHELL_TOKEN,
    text: '{',
  })) {
    /**
     Closing token of the loop body.
     */
    const closeIndex = findClosingToken({
      tokens,
      openIndex: state.index,
      limit,
    },);
    if (closeIndex === (-1)) {
      sink.unreadReasons
        .push('an unclosed `{`',);
      return {
        nextIndex: limit,
        separator: 'end',
      };
    }
    readRange({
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
      readRange,
    },);
    state.index = body.nextIndex;
  }
  return {
    nextIndex: state.index,
    separator: 'end',
  };
}
