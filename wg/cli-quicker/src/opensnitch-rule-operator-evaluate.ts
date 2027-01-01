/**
 Matching and describing the OpenSnitch 1.8.0 rule operators that decide one program's answer.

 Every operand follows `Operator.Match` in `daemon/rule/operator.go` at tag `v1.8.0`.
 The connection fields come from a stated question:
 destination address, host, port, protocol and the asking account are evaluated;
 fields the question does not name, such as source address and process id, answer `not known`.

 @module
 */

import type {
  OperatorMatch,
  PreparedOperator,
  RuleSubject,
} from './opensnitch-rule-operator.ts';
import {
  compareValue,
  evaluateNetworkDestination,
  evaluateTextValues,
} from './opensnitch-rule-operator-match.ts';

/**
 Operand values the daemon's `Operator.Match` knows but this question does not carry.
 */
const UNKNOWN_CONNECTION_OPERANDS: ReadonlySet<string> = new Set([
  'process.id',
  'process.parent.path',
  'source.ip',
  'source.port',
  'source.network',
  'iface.in',
  'iface.out',
  'lists.domains',
  'lists.domains_regexp',
  'lists.ips',
  'lists.hash.md5',
]);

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
 Evaluates one prepared operator against a question subject the way `Operator.Match` does.

 @param operator - Prepared operator the daemon would load.

 @param subject - Program path, command line and connection question.

 @returns Match, no match, or why the outcome is not known.

 @example
 ```ts
 evaluateOperator({ operator: prepared, subject });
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
  if (operator.operand === 'dest.host') {
    return evaluateTextValues({
      operator,
      operandName: 'dest.host',
      values: [subject.destHost,],
    },);
  }
  if (operator.operand === 'dest.ip') {
    /**
     Destination address the question names.
     */
    const address = subject.destAddress;
    if (address === undefined) {
      return {
        match: 'not known',
        reason: 'operand dest.ip needs a destination address; pass --address',
      };
    }
    return evaluateTextValues({
      operator,
      operandName: 'dest.ip',
      values: [address.text,],
    },);
  }
  if (operator.operand === 'dest.port') {
    return evaluateTextValues({
      operator,
      operandName: 'dest.port',
      values: [String(subject.destPort,),],
    },);
  }
  if (operator.operand === 'protocol') {
    return evaluateTextValues({
      operator,
      operandName: 'protocol',
      values: subject.protocols,
    },);
  }
  if (operator.operand === 'user.id') {
    return evaluateTextValues({
      operator,
      operandName: 'user.id',
      values: [subject.userId,],
    },);
  }
  if (operator.operand === 'user.name') {
    if (operator.shape
      .type
      === 'simple') {
      return (operator.shape
        .data
        !== '')
        && (operator.shape
          .data
          === subject.accountName)
        ? { match: 'match', }
        : { match: 'no match', };
    }
    return evaluateTextValues({
      operator,
      operandName: 'user.name',
      values: [subject.userId,],
    },);
  }
  if ((operator.operand === 'dest.network') || (operator.operand === 'lists.nets')) {
    return evaluateNetworkDestination({
      operator,
      operandName: operator.operand,
      subject,
    },);
  }
  if ((operator.operand === 'process.hash.md5') || (operator.operand === 'process.hash.sha1')) {
    return { match: 'match', };
  }
  if (UNKNOWN_CONNECTION_OPERANDS.has(operator.operand,)
    || operator.operand
      .startsWith(PROCESS_ENV_OPERAND_PREFIX,))
    return {
      match: 'not known',
      reason: `operand ${operator.operand} is not known for this connection question`,
    };
  return { match: 'no match', };
}
