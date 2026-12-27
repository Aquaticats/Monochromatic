/**
 Walks PowerShell 7 tokens into statements, loop context and nested sources.
 
 A loop condition and body carry the loop mark so a process-name lookup
 inside one is seen as a wait loop, and script blocks and parenthesized
 expressions are walked recursively for the commands they hold.
 
 @module
 */

import type {
  PowerShellEvent,
  ReadSink,
  ReadTokenRange,
} from './powershell-command-events.ts';
import {
  MAX_NESTING_DEPTH,
  readNestedSource,
  startsQuoted,
} from './powershell-nested-sources.ts';
import {
  isStatementSeparator,
  readStatement,
} from './powershell-statement-reading.ts';
import { readLoopKeyword, } from './powershell-loop-reading.ts';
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
    sink.unreadReasons
      .push('PowerShell nesting is deeper than this reader follows',);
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
      sink.unreadReasons
        .push(`an unmatched \`${token.text}\``,);
      state.index += 1;
      continue;
    }
    if ((token.kind === 'word') && (!startsQuoted(token.source,))) {
      /**
       Lowercase keyword candidate.
       */
      const keyword = token.value
        .toLowerCase();
      if (UNREAD_KEYWORDS.has(keyword,)) {
        sink.unreadReasons
          .push(`the PowerShell construct \`${token.value}\` is not read by this guard`,);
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
          readRange: readTokenRange,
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
