/**
 Work-item builders for parameter expansion operations.
 
 @module
 */

import type { ParameterExpansionPart as UnbashParameterExpansionPart, } from 'unbash';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import type { ShellCommandContext, } from './types.ts';
import {
  EMPTY_VISIT_RESULT,
  visitResultForUnreadNodeKind,
  type VisitResult,
} from './internal-types.ts';
import { wordWorkItems, } from './work-item-builders.ts';

/**
 Build nested word work from parameter expansion.

 Every operation form that carries words is listed here,
 and the parser's own `Unknown` operation is reported as unread rather than
 treated as wordless: its operator keeps the source text the parser could not
 split into words.

 @param part - parameter expansion part

 @param context - execution context inherited by nested words

 @returns word work items in source order, or the unread operation kind

 @example
 ```ts
 parameterExpansionResult({ part, context });
 ```
 */
function parameterExpansionResult(
  {
    part,
    context,
  }: {
    readonly part: ForeignBorrowed<UnbashParameterExpansionPart>;
    readonly context: ShellCommandContext;
  },
): VisitResult {
  /**
   Index substitutions execute independently of an optional parameter operation.
   */
  const indexItems = part.index === undefined ? [] : wordWorkItems({
    word: part.index,
    context,
  },);
  /**
   Discriminated operation contains only the words belonging to that expansion form.
   */
  const { operation, } = part;
  if (operation === undefined) {
    return {
      ...EMPTY_VISIT_RESULT,
      workItems: indexItems,
    };
  }
  /**
   Parser kind of this operation, kept so an operation no visitor covers is named.
   */
  const operationKind: string = operation.type;
  if (operation.type === 'Unknown')
    return visitResultForUnreadNodeKind(operationKind,);
  if ((operation.type === 'Default')
    || (operation.type === 'Remove')
    || (operation.type === 'CaseModification')
    || (operation.type === 'Transform')) {
    return {
      ...EMPTY_VISIT_RESULT,
      workItems: [
        ...indexItems,
        ...(operation.operand === undefined ? [] : wordWorkItems({
          word: operation.operand,
          context,
        },)),
      ],
    };
  }
  if (operation.type === 'Slice') {
    return {
      ...EMPTY_VISIT_RESULT,
      workItems: [
        ...indexItems,
        ...wordWorkItems({
          word: operation.offset,
          context,
        },),
        ...(operation.length === undefined ? [] : wordWorkItems({
          word: operation.length,
          context,
        },)),
      ],
    };
  }
  if (operation.type === 'Replace') {
    return {
      ...EMPTY_VISIT_RESULT,
      workItems: [
        ...indexItems,
        ...wordWorkItems({
          word: operation.pattern,
          context,
        },),
        ...wordWorkItems({
          word: operation.replacement,
          context,
        },),
      ],
    };
  }
  if (operation.type === 'Names') {
    return {
      ...EMPTY_VISIT_RESULT,
      workItems: indexItems,
    };
  }
  return visitResultForUnreadNodeKind(operationKind,);
}

export { parameterExpansionResult, };
