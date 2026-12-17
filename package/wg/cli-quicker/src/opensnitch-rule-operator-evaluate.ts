/**
 Matching and describing the OpenSnitch 1.8.0 rule operators that decide one program's answer.

 @module
 */

import type {
  OperatorMatch,
  PreparedOperator,
  RuleSubject,
} from './opensnitch-rule-operator.ts';

/**
 Operand values the daemon's `Operator.Match` knows but compares against connection fields
 a program path and command line do not carry.
 */
const CONNECTION_OPERANDS: ReadonlySet<string> = new Set([
  'process.id',
  'process.parent.path',
  'process.hash.md5',
  'process.hash.sha1',
  'user.id',
  'user.name',
  'source.ip',
  'source.port',
  'dest.ip',
  'dest.host',
  'dest.port',
  'dest.network',
  'source.network',
  'protocol',
  'iface.in',
  'iface.out',
  'lists.domains',
  'lists.domains_regexp',
  'lists.ips',
  'lists.nets',
  'lists.hash.md5',
],);

/**
 Prefix of the per-variable environment operands the daemon matches from `process.env.<name>`.
 */
const PROCESS_ENV_OPERAND_PREFIX = 'process.env.';

/**
 Describes an operator for a person reading the answer.

 @param operator - Prepared operator.

 @returns One line naming type, operand, and compare text.

 @example
 ```ts
 describeOperator({ operator: prepared });
 ```
 */
export function describeOperator({ operator, }: { readonly operator: PreparedOperator; },): string {
  if (operator.shape
    .type
    === 'list') {
    return `list: ${operator.children
      .map(function describeChild(child,): string {
        return describeOperator({ operator: child, },);
      },)
      .join(' and ',)}`;
  }
  return `${operator.shape
    .type} ${operator.shape
      .operand} '${operator.shape
        .data}'`;
}

/**
 Compares one string against a ready `simple` or `regexp` operator.

 @param operator - Prepared operator.

 @param value - String the daemon passes to the operator callback.

 @returns Whether the operator matches.

 @example
 ```ts
 compareValue({ operator: prepared, value: '/usr/bin/x' });
 ```
 */
function compareValue(
  {
    operator,
    value,
  }: {
    readonly operator: PreparedOperator;
    readonly value: string;
  },
): boolean {
  if (operator.shape
    .type
    === 'regexp') {
    /**
     Subject text lowered when the rule is case-insensitive.
     */
    const subject = operator.shape
      .sensitive ? value : value.toLowerCase();
    if (operator.regex === undefined)
      return false;
    return operator.regex
      .test(subject,);
  }
  if (operator.shape
    .sensitive)
    return value
      === operator.shape
        .data;
  return value.toLowerCase()
    === operator.shape
      .data
      .toLowerCase();
}

/**
 Evaluates one prepared operator against a program subject the way `Operator.Match` does.

 @param operator - Prepared operator the daemon would load.

 @param subject - Program path and optional command line.

 @returns Match, no match, or why the outcome is not known.

 @example
 ```ts
 evaluateOperator({ operator: prepared, subject: { processPath: '/usr/bin/curl' } });
 ```
 */
export function evaluateOperator(
  {
    operator,
    subject,
  }: {
    readonly operator: PreparedOperator;
    readonly subject: RuleSubject;
  },
): OperatorMatch {
  if (operator.shape
    .type
    === 'list') {
    if (operator.children
      .length
      === 0)
      return { match: 'match', };
    /**
     First child whose match is not known,
     kept while a later child may still certainly not match.
     */
    const uncertain: string[] = [];
    for (const child of operator.children) {
      /**
       Outcome of one child operator.
       */
      const outcome = evaluateOperator({
        operator: child,
        subject,
      },);
      if (outcome.match === 'no match')
        return { match: 'no match', };
      if (outcome.match === 'not known')
        uncertain.push(outcome.reason ?? 'child operator is not known',);
    }
    if (uncertain.length > 0) {
      return {
        match: 'not known',
        reason: uncertain[0] ?? 'child operator is not known here',
      };
    }
    return { match: 'match', };
  }
  if (operator.operand === 'list') {
    return {
      match: 'not known',
      reason: `operator type ${operator.shape
        .type} with operand list is not modelled here`,
    };
  }
  if (operator.operand === 'true')
    return { match: 'match', };
  if ((operator.operand === 'process.path') || (operator.operand === 'process.command')) {
    if (operator.shape
      .type
      === 'regexp') {
      if (operator.regex === undefined) {
        return {
          match: 'not known',
          reason: 'regular expression is not available here',
        };
      }
    }
    else if (operator.shape
      .type
      !== 'simple') {
      return {
        match: 'not known',
        reason: `operator type ${operator.shape
          .type} on ${operator.operand} is not modelled here`,
      };
    }
    /**
     String the daemon compares for this operand.
     */
    const value = operator.operand === 'process.path'
      ? subject.processPath
      : subject.commandLine;
    if (value === undefined) {
      return {
        match: 'not known',
        reason: 'operand process.command needs a command line; pass --command-line',
      };
    }
    return compareValue({
      operator,
      value,
    },)
      ? { match: 'match', }
      : { match: 'no match', };
  }
  if (CONNECTION_OPERANDS.has(operator.operand,)
    || operator.operand
      .startsWith(PROCESS_ENV_OPERAND_PREFIX,))
    return {
      match: 'not known',
      reason: `operand ${operator.operand} is not known for a program`,
    };
  return { match: 'no match', };
}
