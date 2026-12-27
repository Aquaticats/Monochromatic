/**
 Reads one PowerShell statement into elements and resolves its command or assignment.
 
 Statement elements keep word tokens with their expansion flags, while groups and
 script blocks become expression words whose interiors the token walker reads.
 
 @module
 */

import {
  processStatementElements,
  type ReadSink,
  type ReadTokenRange,
  type StatementElement,
} from './powershell-command-events.ts';
import type {
  PowerShellOperatorToken,
  PowerShellToken,
  PowerShellWordToken,
} from './powershell-token-types.ts';

//region Helpers

/**
 Sentinel passed when a token list has no token at an index.
 */
export const NO_POWERSHELL_TOKEN: unique symbol = Symbol('no PowerShell token at this index',);

/**
 Reports whether one token is the operator named.
 
 @param token - token to inspect
 
 @param text - operator text
 
 @returns whether the token is an operator with that text
 
 @example
 ```ts
 isOperator({ token: tokens[0] ?? NO_POWERSHELL_TOKEN, text: ';' });
 ```
 */
export function isOperator({
  token,
  text,
}: {
  readonly token: PowerShellToken | typeof NO_POWERSHELL_TOKEN;
  readonly text: string;
},): boolean {
  if ((typeof token) === 'symbol')
    return false;
  return (token.kind === 'operator')
    && (token.text === text);
}

/**
 Reports whether an operator ends one pipeline segment.
 
 @param text - operator text
 
 @returns whether the operator separates command statements
 
 @example
 ```ts
 isStatementSeparator('|'); // true
 ```
 */
export function isStatementSeparator(text: string,): boolean {
  return (text === ';')
    || (text === '\n')
    || (text === '|')
    || (text === '&&')
    || (text === '||');
}

/**
 Finds the token that closes a group opened at one index.
 
 @param tokens - token list holding the group
 
 @param openIndex - index of the opening operator
 
 @param limit - exclusive end index to stop at
 
 @returns index of the closing token, or -1 when the range has none
 
 @example
 ```ts
 findClosingToken({ tokens, openIndex: 2, limit: tokens.length });
 ```
 */
export function findClosingToken({
  tokens,
  openIndex,
  limit,
}: {
  readonly tokens: readonly PowerShellToken[];
  readonly openIndex: number;
  readonly limit: number;
},): number {
  /**
   Opening operator token.
   */
  const openToken = tokens[openIndex];
  if ((openToken === undefined) || (openToken.kind !== 'operator'))
    return (-1);
  if ((openToken.text !== '(') && (openToken.text !== '{'))
    return (-1);
  /**
   Matching closing operator text.
   */
  const closeText = openToken.text === '(' ? ')' : '}';
  /**
   Nesting depth of the same group pair.
   */
  const state = { depth: 1 };
  for (let index = openIndex + 1; index < limit; index += 1) {
    /**
     Token inspected for a matching group operator.
     */
    const token = tokens[index];
    if (isOperator({
      token: token ?? NO_POWERSHELL_TOKEN,
      text: openToken.text,
    }))
      state.depth += 1;
    else if (isOperator({
      token: token ?? NO_POWERSHELL_TOKEN,
      text: closeText,
    })) {
      state.depth -= 1;
      if (state.depth === 0)
        return index;
    }
  }
  return (-1);
}

/**
 Builds an expression word standing for a parenthesized or braced group.
 
 @param source - source text the group came from
 
 @param token - opening operator token
 
 @param closeToken - closing operator token
 
 @returns synthetic word with its raw source and expansion flag
 
 @example
 ```ts
 expressionWord({ source: '(Get-Date)', token: open, closeToken: close });
 ```
 */
function expressionWord({
  source,
  token,
  closeToken,
}: {
  readonly source: string;
  readonly token: PowerShellOperatorToken;
  readonly closeToken: PowerShellOperatorToken;
},): PowerShellWordToken {
  /**
   Whole group source spelling.
   */
  const groupSource = source.slice(
    token.start,
    closeToken.end,
  );
  return {
    kind: 'word',
    source: groupSource,
    value: groupSource,
    literalText: '',
    expands: true,
    nestedSources: [],
    start: token.start,
    end: closeToken.end,
    line: token.line,
  };
}

//endregion Helpers

/**
 Result of reading one statement.
 */
export type StatementRead = {
  /**
   Offset of the next token in the range.
   */
  readonly nextIndex: number;
  /**
   Separator that ended the statement, or `end` at the range end.
   */
  readonly separator: string;
};

//region Statement reading

/**
 Reads one statement's elements up to its separator.
 
 @param sink - event and reason lists shared by the whole read
 
 @param source - source text the statement comes from
 
 @param tokens - token list holding the statement
 
 @param startIndex - index of the statement's first token
 
 @param limit - exclusive end index of the token range
 
 @param insideLoop - whether the statement sits in a loop
 
 @param readsPipelineInput - whether a pipeline supplies its input
 
 @param depth - current nesting depth
 
 @returns next token index and the separator that ended the statement
 
 @example
 ```ts
 readStatement({ sink, source, tokens, startIndex: 0, limit: tokens.length, insideLoop: false, readsPipelineInput: false, depth: 0 });
 ```
 */
export function readStatement({
  sink,
  source,
  tokens,
  startIndex,
  limit,
  insideLoop,
  readsPipelineInput,
  depth,
  readRange,
}: {
  readonly sink: ReadSink;
  readonly source: string;
  readonly tokens: readonly PowerShellToken[];
  readonly startIndex: number;
  readonly limit: number;
  readonly insideLoop: boolean;
  readonly readsPipelineInput: boolean;
  readonly depth: number;
  readonly readRange: ReadTokenRange;
},): StatementRead {
  /**
   Elements collected for this statement.
   */
  const elements: StatementElement[] = [];
  /**
   Reader position and whether a call operator opened the statement.
   */
  const state = {
    index: startIndex,
    callOperator: false,
  };
  while (state.index < limit) {
    /**
     Token at the current position.
     */
    const token = tokens[state.index];
    if (token === undefined)
      break;
    if (token.kind === 'operator') {
      if (isStatementSeparator(token.text,)) {
        state.index += 1;
        processStatementElements({
          sink,
          source,
          elements,
          insideLoop,
          readsPipelineInput,
          callOperator: state.callOperator,
          depth,
          readRange,
        },);
        return {
          nextIndex: state.index,
          separator: token.text,
        };
      }
      if ((token.text === '(') || (token.text === '{')) {
        /**
         Index of the token closing this group.
         */
        const closeIndex = findClosingToken({
          tokens,
          openIndex: state.index,
          limit,
        },);
        /**
         Closing token of the group.
         */
        const closeToken = closeIndex === (-1) ? undefined : tokens[closeIndex];
        if ((closeToken === undefined) || (closeToken.kind !== 'operator')) {
          sink.unreadReasons
            .push(`an unclosed \`${token.text}\``,);
          state.index = limit;
          break;
        }
        readRange({
          sink,
          source,
          tokens,
          from: state.index + 1,
          to: closeIndex,
          insideLoop,
          depth: depth + 1,
          pipelineInput: false,
        },);
        elements.push({
          kind: 'word',
          word: expressionWord({
            source,
            token,
            closeToken,
          },),
        },);
        state.index = closeIndex + 1;
        continue;
      }
      if (token.text === '&') {
        if ((elements.length === 0) && (!state.callOperator)) {
          state.callOperator = true;
          state.index += 1;
          continue;
        }
        state.index += 1;
        processStatementElements({
          sink,
          source,
          elements,
          insideLoop,
          readsPipelineInput,
          callOperator: state.callOperator,
          depth,
          readRange,
        },);
        return {
          nextIndex: state.index,
          separator: '&',
        };
      }
      if ((token.text === '=') || (token.text === '+=')) {
        elements.push({
          kind: 'symbol',
          text: token.text,
        },);
        state.index += 1;
        continue;
      }
      if (token.text
        .startsWith('>',)
        || token.text
          .startsWith('<',)
        || (token.text === '*')) {
        state.index += 1;
        /**
         Token following a redirection, which is its target.
         */
        const target = tokens[state.index];
        if (target === undefined)
          continue;
        if (target.kind === 'word') {
          state.index += 1;
          continue;
        }
        if ((target.kind === 'operator')
          && ((target.text === '(') || (target.text === '{'))) {
          /**
           Index closing the redirection target group.
           */
          const closeIndex = findClosingToken({
            tokens,
            openIndex: state.index,
            limit,
          },);
          state.index = closeIndex === (-1) ? limit : closeIndex + 1;
        }
        continue;
      }
      if (token.text === ',') {
        state.index += 1;
        continue;
      }
      state.index += 1;
      continue;
    }
    elements.push({
      kind: 'word',
      word: token,
    },);
    state.index += 1;
  }
  processStatementElements({
    sink,
    source,
    elements,
    insideLoop,
    readsPipelineInput,
    callOperator: state.callOperator,
    depth,
    readRange,
  },);
  return {
    nextIndex: state.index,
    separator: 'end',
  };
}
