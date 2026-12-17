/**
 Compilation and matching of the OpenSnitch 1.8.0 rule operators that decide one program's answer.

 @module
 */

import {
  type OperatorPreparation,
  type OperatorShape,
  type PreparedOperator,
  readOperatorShape,
} from './opensnitch-rule-operator.ts';

/**
 Operators the daemon compiles, from `Operator.Compile`.
 */
const COMPILED_OPERATOR_TYPES: ReadonlySet<string> = new Set([
  'simple',
  'regexp',
  'list',
  'network',
  'lists',
],);

/**
 Shapes whose `data` field may be empty, from the check at the top of `Operator.Compile`.
 */
const EMPTY_DATA_ALLOWED_TYPES: ReadonlySet<string> = new Set([
  'simple',
  'regexp',
  'list',
],);

/**
 Code point of the first backreference digit RE2 rejects.
 */
const RE2_BACKREFERENCE_FIRST = '1'.codePointAt(0,) ?? 0;

/**
 Code point of the last backreference digit RE2 rejects.
 */
const RE2_BACKREFERENCE_LAST = '9'.codePointAt(0,) ?? 0;

/**
 Reports whether a pattern uses syntax Go's RE2 engine rejects,
 which JavaScript would otherwise accept.

 @param pattern - Regular expression text from a rule.

 @returns Whether the pattern holds a lookaround or a backreference.

 @example
 ```ts
 hasRe2UnsupportedSyntax({ pattern: '(?=x)' }); // true
 ```
 */
function hasRe2UnsupportedSyntax({ pattern, }: { readonly pattern: string; },): boolean {
  /**
   RE2 syntax with no JavaScript counterpart.
   */
  const unsupportedMarkers: readonly string[] = [
    '(?=',
    '(?!',
    '(?<=',
    '(?<!',
  ];
  if (unsupportedMarkers.some(function markerIn(patternText,): boolean {
    return pattern.includes(patternText,);
  },))
    return true;
  /**
   Characters of the pattern.
   */
  const characters = Array.from(pattern,);
  for (const [index, character,] of characters.entries()) {
    if (character !== '\\')
      continue;
    /**
     Character after a backslash.
     */
    const next = characters[index + 1];
    if (next === undefined)
      continue;
    /**
     Code point of the character after a backslash.
     */
    const nextCode = next.codePointAt(0,) ?? 0;
    if ((nextCode >= RE2_BACKREFERENCE_FIRST) && (nextCode <= RE2_BACKREFERENCE_LAST))
      return true;
  }
  return false;
}

/**
 Compiles one operator the way `Operator.Compile` does at rule load.

 @param shape - Parsed operator.

 @param nested - Whether this operator is a child of a `list` operator.

 @returns Ready, uncertain, or skipped preparation.

 @example
 ```ts
 prepareOperator({ shape: { type: 'simple', operand: 'process.path', data: '/usr/bin/x', sensitive: true, list: [] } });
 ```
 */
export function prepareOperator(
  {
    shape,
    nested = false,
  }: {
    readonly shape: OperatorShape;
    readonly nested?: boolean;
  },
): OperatorPreparation {
  if (!COMPILED_OPERATOR_TYPES.has(shape.type,))
    return { kind: 'skip', };
  if ((!EMPTY_DATA_ALLOWED_TYPES.has(shape.type,))
    && (shape.operand !== 'true')
    && (shape.data === ''))
    return { kind: 'skip', };
  if (shape.type === 'list') {
    if (nested) {
      return {
        kind: 'uncertain',
        reason: 'a nested list operator is not compiled by the daemon',
      };
    }
    /**
     Child shapes from the list field or the deprecated JSON string.
     */
    const children = shape.list
      .length
      > 0
      ? { value: shape.list, }
      : parseDeprecatedList({
        data: shape.data,
      },);
    if ('failure' in children)
      return { kind: 'skip', };
    /**
     Prepared children.
     */
    const prepared: PreparedOperator[] = [];
    for (const child of children.value) {
      /**
       Preparation of one child operator.
       */
      const childPrepared = prepareOperator({
        shape: child,
        nested: true,
      },);
      if (childPrepared.kind === 'skip')
        return { kind: 'skip', };
      if (childPrepared.kind === 'uncertain') {
        return {
          kind: 'uncertain',
          reason: childPrepared.reason ?? 'child operator is not known here',
        };
      }
      if (childPrepared.operator !== undefined)
        prepared.push(childPrepared.operator,);
    }
    return {
      kind: 'ready',
      operator: {
        shape: {
          ...shape,
          list: children.value,
        },
        operand: 'list',
        children: prepared,
      },
    };
  }
  if (shape.type === 'regexp') {
    /**
     Pattern as the daemon compiles it,
     lowercased when the rule is case-insensitive.
     */
    const pattern = shape.sensitive ? shape.data : shape.data
      .toLowerCase();
    if (hasRe2UnsupportedSyntax({ pattern, },)) {
      return {
        kind: 'uncertain',
        reason: 'regular expression uses syntax RE2 rejects',
      };
    }
    /**
     Compiled JavaScript expression or why it could not be compiled.
     */
    const compiled = (function compilePattern(): { readonly regex: RegExp } | { readonly failure: string } {
      try {
        return {
          // oxlint-disable-next-line no-restricted-syntax/no-regex -- The rule's own RE2 expression is the only matcher available here; the pattern is one rule file's operator data and the subject is one program path or command line.
          regex: new RegExp(
            pattern,
            'u',
          ),
        };
      }
      catch (error) {
        return { failure: String(error,), };
      }
    })();
    if ('failure' in compiled) {
      return {
        kind: 'uncertain',
        reason: `regular expression could not be compiled here: ${compiled.failure}`,
      };
    }
    return {
      kind: 'ready',
      operator: {
        shape,
        operand: shape.operand,
        regex: compiled.regex,
        children: [],
      },
    };
  }
  if ((shape.type === 'network') || (shape.type === 'lists')) {
    return {
      kind: 'uncertain',
      reason: `operator type ${shape.type} is not modelled here`,
    };
  }
  return {
    kind: 'ready',
    operator: {
      shape,
      operand: shape.operand,
      children: [],
    },
  };
}

/**
 Expands the deprecated `list` operator whose children were serialized as a JSON string in `data`.

 @param data - `data` field of the operator.

 @returns Child shapes, or the load failure the daemon reports.

 @example
 ```ts
 parseDeprecatedList({ data: '[]' }); // { value: [] }
 ```
 */
function parseDeprecatedList(
  { data, }: { readonly data: string; },
): { readonly value: readonly OperatorShape[] } | { readonly failure: string } {
  if (data === '')
    return { value: [], };
  /**
   Parsed JSON value of the deprecated list string.
   */
  const parsed = (function parseList(): { readonly parsed: unknown } | { readonly failure: string } {
    try {
      return { parsed: JSON.parse(data,), };
    }
    catch (error) {
      return { failure: `list data is not valid JSON: ${String(error,)}`, };
    }
  })();
  if ('failure' in parsed)
    return { failure: parsed.failure, };
  if (!Array.isArray(parsed.parsed,))
    return { failure: 'list data is not a JSON array', };
  /**
   Child shapes parsed from the deprecated array.
   */
  const children: OperatorShape[] = [];
  for (const child of parsed.parsed) {
    /**
     One parsed child operator.
     */
    const parsedChild = readOperatorShape({ raw: child, },);
    if ('failure' in parsedChild)
      return { failure: parsedChild.failure, };
    children.push(parsedChild.shape,);
  }
  return { value: children, };
}
