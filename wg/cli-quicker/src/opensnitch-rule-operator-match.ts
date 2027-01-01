/**
 Operators comparing one value or a destination network against a question subject.

 @module
 */

import { networkContains, } from './opensnitch-network-address.ts';
import type {
  OperatorMatch,
  PreparedOperator,
  RuleSubject,
} from './opensnitch-rule-operator.ts';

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
export function compareValue(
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
 Evaluates a `simple` or `regexp` operator against every possible value of one operand.

 When the address family is unknown, the daemon protocol is one of two values,
 so a condition can match only one of them and the result is `not known`.

 @param operator - Prepared operator.

 @param operandName - Operand name for the diagnostic.

 @param values - Every possible value of the operand here.

 @returns Match, no match, or why the values disagree.

 @example
 ```ts
 evaluateTextValues({ operator: prepared, operandName: 'protocol', values: ['tcp4', 'tcp6'] });
 ```
 */
export function evaluateTextValues(
  {
    operator,
    operandName,
    values,
  }: {
    readonly operator: PreparedOperator;
    readonly operandName: string;
    readonly values: readonly string[];
  },
): OperatorMatch {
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
        .type} on ${operandName} is not modelled here`,
    };
  }
  /**
   Match result for each possible operand value.
   */
  const matches = values.map(function compareOne(value,): boolean {
    return compareValue({
      operator,
      value,
    },);
  },);
  if (matches.every(function isTrue(result,): boolean {
    return result;
  },))
    return { match: 'match', };
  if (matches.every(function isFalse(result,): boolean {
    return !result;
  },))
    return { match: 'no match', };
  return {
    match: 'not known',
    reason: `operand ${operandName} matches only some of the possible values (${values.join(', ',)})`,
  };
}

/**
 Evaluates a `network` operator against the question's destination address.

 @param operator - Prepared network operator.

 @param operandName - Operand name for the diagnostic.

 @param subject - Question subject.

 @returns Match, no match, or why the address is missing or the operator is not a network.

 @example
 ```ts
 evaluateNetworkDestination({ operator: prepared, operandName: 'dest.network', subject });
 ```
 */
export function evaluateNetworkDestination(
  {
    operator,
    operandName,
    subject,
  }: {
    readonly operator: PreparedOperator;
    readonly operandName: string;
    readonly subject: RuleSubject;
  },
): OperatorMatch {
  if (operator.shape
    .type
    === 'lists') {
    return {
      match: 'not known',
      reason: 'operator type lists is not modelled here',
    };
  }
  if (operator.shape
    .type
    !== 'network') {
    return {
      match: 'not known',
      reason: `operator type ${operator.shape
        .type} on ${operandName} is not modelled here`,
    };
  }
  /**
   Destination address the question names.
   */
  const address = subject.destAddress;
  if (address === undefined) {
    return {
      match: 'not known',
      reason: `operand ${operandName} needs a destination address; pass --address`,
    };
  }
  /**
   Networks of the prepared operator,
   one CIDR or the networks of an alias.
   */
  const { networks, } = operator;
  if (networks === undefined) {
    return {
      match: 'not known',
      reason: 'network operator has no parsed network here',
    };
  }
  return networks.some(function containsDestination(network,): boolean {
    return networkContains({
      network,
      address,
    },);
  },)
    ? { match: 'match', }
    : { match: 'no match', };
}
