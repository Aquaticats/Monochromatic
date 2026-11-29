// Comparing one chain against the rules IVPN's script writes: which classid it names, where it first stops
// agreeing with a shape, and what a chain reads as when a doubled rule is left out.

import {
  ABSENT,
  found,
  type Found,
  type Rule,
  sameRule,
  valueAfter,
} from './found.ts';
import { CGROUP_FLAG, } from './limit.ts';

/**
 The classid a chain names around its cgroup match.

 @param rules - one chain's rules

 @returns the first classid they name, or the absence

 @example
 ```ts
 classidOf({ rules: [['-m', 'cgroup', '--cgroup', '1230393422', '-j', 'DROP']], },); // 1230393422
 ```
 */
export function classidOf({ rules, }: Readonly<{ rules: readonly Rule[] }>): Found<string> {
  for (const rule of rules) {
    /**
     The classid this rule names, when it names one.
     */
    const classid = valueAfter({
      words: rule,
      flag: CGROUP_FLAG,
    },);
    if (classid.found) return classid;
  }
  return ABSENT;
}

/**
 The first place a chain's rules stop matching a shape.

 @param rules - the chain's rules

 @param shape - the rules the script writes

 @returns the position of that rule, the rule met and the rule expected, or the absence when they agree

 @example
 ```ts
 firstDifference({ rules: [], shape: [['-o', 'lo', '-j', 'ACCEPT']], },);
 ```
 */
export function firstDifference({
  rules,
  shape,
}: Readonly<{
  rules: readonly Rule[];
  shape: readonly Rule[];
}>): Found<Readonly<{
  at: number;
  met: string;
  expected: string
}>> {
  /**
   The longer of the two, so a chain that stops early is compared to its end.
   */
  const longer = Math.max(
    rules.length,
    shape.length,
  );
  for (let index = 0; index < longer; index += 1) {
    /**
     The rule the chain holds at this position, and the one the shape writes there.
     */
    const met = rules[index];
    /**
     The rule the shape writes there.
     */
    const want = shape[index];
    if ((met !== undefined) && (want !== undefined)
      && sameRule({
        left: met,
        right: want,
      },)) {
      continue;
    }
    return found({
      at: index,
      met: met === undefined ? 'no further rule' : met.join(' ',),
      expected: want === undefined ? 'no further rule' : want.join(' ',),
    },);
  }
  return ABSENT;
}

/**
 A chain's rules with every copy of one rule after the first left out, so a doubled rule is read as the chain
 it was meant to be.
 A doubled rule is a client rebuild landing between two steps of one repair, which the pass never leaves
 behind: the round after it is seen removes one copy.

 @param rules - the chain's rules

 @param rule - the rule whose extra copies go

 @returns the chain's rules, with at most one copy of that rule

 @example
 ```ts
 withoutExtraCopies({ rules: [drop, drop], rule: drop, },); // [drop]
 ```
 */
export function withoutExtraCopies({
  rules,
  rule,
}: Readonly<{
  rules: readonly Rule[];
  rule: Rule;
}>): readonly Rule[] {
  /**
   The position of the copy this reading keeps.
   */
  const first = rules.findIndex(function isRule(candidate,) {
    return sameRule({
      left: candidate,
      right: rule,
    },);
  },);
  if (first === (-1)) return rules;
  return rules.filter(function once(
    candidate,
    index,
  ) {
    if (index <= first) return true;
    return !sameRule({
      left: candidate,
      right: rule,
    },);
  },);
}
