// The whole chains IVPN's script leaves behind in inverse mode, and the reading that decides which one a
// chain is. A shape is a complete chain with its positions, not a set of rules, because the position decides
// what a rule can match: the drop of the group's packets is only worded right above the rule that lets
// everything else through.

import {
  CHAIN_POSTROUTING,
  CGROUP_FLAG,
  IN_INTERFACE_FLAG,
  OUT_INTERFACE_FLAG,
  TARGET_ACCEPT,
  TARGET_DROP,
} from './limit.ts';
import {
  ABSENT,
  type Found,
  type Rule,
  sameRule,
  valueAfter,
} from './found.ts';
import {
  RULES_DNS_RETURN,
  ruleGroupDrop,
  ruleLoopback,
  ruleMark,
  ruleMasquerade,
  ruleOutsideAccept,
} from './ivpn-rules.ts';
import {
  classidOf,
  firstDifference,
} from './rule-compare.ts';
/**
 What one chain could be: the rules, and the two facts the decision reads from them.
 */
export type Shape = Readonly<{
  rules: readonly Rule[];
  blocked: boolean;
  installed: boolean;
}>;

/**
 The shapes IVPN's script writes into the output chain, from `splittun.sh:222`, `:228`, `:236-237`, `:242`
 and `:248`.

 @param classid - the classid the chain names

 @returns every shape the script can leave behind

 @example
 ```ts
 outputShapes({ classid: '1230393422', },).map(function shape(one,) { return one.blocked; },);
 ```
 */
export function outputShapes({ classid, }: Readonly<{ classid: string }>): readonly Shape[] {
  /**
   The group's drop rule, as this build's classid words it.
   */
  const drop = ruleGroupDrop({ classid, },);
  /**
   The rule that lets everything outside the group through, and the loopback rule above it.
   */
  const outside = ruleOutsideAccept({ classid, },);
  /**
   The loopback rule the script writes first in the output chain.
   */
  const loopback = ruleLoopback({ flag: OUT_INTERFACE_FLAG, },);
  return [
    {
      rules: [
        loopback,
        drop,
        ...RULES_DNS_RETURN,
        outside,
      ],
      blocked: true,
      installed: true,
    },
    {
      rules: [
        loopback,
        ...RULES_DNS_RETURN,
        outside,
      ],
      blocked: false,
      installed: true,
    },
    {
      rules: [
        loopback,
        drop,
        ...RULES_DNS_RETURN,
        drop,
      ],
      blocked: true,
      installed: false,
    },
    {
      rules: [
        loopback,
        ...RULES_DNS_RETURN,
        drop,
      ],
      blocked: false,
      installed: false,
    },
  ];
}

/**
 The shapes IVPN's script writes into the input chain, from `splittun.sh:223-224`, `:229-230`, `:243` and
 `:249`.

 @param classid - the classid the chain names

 @returns every shape the script can leave behind

 @example
 ```ts
 inputShapes({ classid: '1230393422', },).map(function shape(one,) { return one.installed; },);
 ```
 */
export function inputShapes({ classid, }: Readonly<{ classid: string }>): readonly Shape[] {
  /**
   The group's drop rule, and the rule that lets everything outside the group through.
   */
  const drop = ruleGroupDrop({ classid, },);
  /**
   The rule that lets everything outside the group through.
   */
  const outside = ruleOutsideAccept({ classid, },);
  /**
   The loopback rule, and the mark rule in the wording each branch gives it.
   */
  const loopback = ruleLoopback({ flag: IN_INTERFACE_FLAG, },);
  /**
   The mark rule in the wording of each branch.
   */
  const markAccept = ruleMark({ target: TARGET_ACCEPT, },);
  /**
   The mark rule in the other branch's wording.
   */
  const markDrop = ruleMark({ target: TARGET_DROP, },);
  return [
    {
      rules: [
        loopback,
        drop,
        markAccept,
        outside,
      ],
      blocked: true,
      installed: true,
    },
    {
      rules: [
        loopback,
        markAccept,
        outside,
      ],
      blocked: false,
      installed: true,
    },
    {
      rules: [
        loopback,
        drop,
        markDrop,
        drop,
      ],
      blocked: true,
      installed: false,
    },
    {
      rules: [
        loopback,
        markDrop,
        drop,
      ],
      blocked: false,
      installed: false,
    },
  ];
}

/**
 A chain read against every shape the script writes into it.
 */
export type Judgement<T> = Readonly<{
  ok: true;
  value: T;
}> | Readonly<{
  ok: false;
  met: string;
  expected: string;
}>;

/**
 Reads one filter chain against every shape the script writes into it.

 @param chain - the chain's name, for the refusal

 @param rules - the chain's rules

 @param shapes - the shapes the script writes into that chain

 @returns the shape the chain is, or the rule met and the rule the script writes instead

 @example
 ```ts
 judgeFilterChain({ chain: 'IVPN_ST_OUTPUT', rules: [], shapes: [], },);
 ```
 */
export function judgeFilterChain({
  chain,
  rules,
  shapes,
}: Readonly<{
  chain: string;
  rules: readonly Rule[];
  shapes: readonly Shape[];
}>): Judgement<Readonly<{
  blocked: boolean;
  installed: boolean
}>> {
  /**
   The shape this chain is, when it is one.
   */
  const matched = shapes.find(function isThisOne(shape,) {
    return !firstDifference({
      rules,
      shape: shape.rules,
    },)
      .found;
  },);
  if (matched !== undefined) {
    return {
      ok: true,
      value: {
        blocked: matched.blocked,
        installed: matched.installed,
      },
    };
  }
  /**
   Each shape's first disagreement, so the refusal names the rule that actually differs rather than the
   first one an arbitrary shape expected.
   */
  const compared = shapes.map(function compare(shape,): Readonly<{
    difference: Found<Readonly<{
      at: number;
      met: string;
      expected: string
    }>>;
  }> {
    return {
      difference: firstDifference({
        rules,
        shape: shape.rules,
      },),
    };
  },);
  /**
   The first shape, which the refusal falls back to.
   */
  const [firstShape] = shapes;
  /**
   The first shape's disagreement, as the reduction's starting point.
   */
  const start = {
    difference: firstShape === undefined ? ABSENT : firstDifference({
      rules,
      shape: firstShape.rules,
    },),
  };
  /**
   The shape that agrees with this chain the longest.
   */
  const closest = compared.reduce(
    function nearer(
      best,
      one,
    ) {
      if (!best.difference
        .found) return best;
      if (!one.difference
        .found) return one;
      return one.difference
        .value
        .at
        > best.difference
          .value
          .at ? one : best;
    },
    start,
  );
  return {
    ok: false,
    met: `-A ${chain} ${closest.difference
      .found ? closest.difference
        .value
        .met : 'no rule there'}`,
    expected: closest.difference
      .found
      ? closest.difference
        .value
        .expected
      : 'a rule IVPN writes there',
  };
}

/**
 What IVPN's script writes into the nat chain, read back: one rule naming the interface while the script had
 one (`splittun.sh:212`), and no rule at all while it had none (`splittun.sh:211`).

 @param rules - the chain's rules

 @returns the interface the rule names and the classid, or why this is not that chain

 @example
 ```ts
 judgeNat({ rules: [], },); // one shape of IVPN's, with no interface to name
 ```
 */
export function judgeNat({ rules, }: Readonly<{ rules: readonly Rule[] }>): Judgement<
  Readonly<{
    device: Found<string>;
    classid: Found<string>
  }>
  > {
  if (rules.length === 0) {
    return {
      ok: true,
      value: {
        device: ABSENT,
        classid: ABSENT,
      },
    };
  }
  /**
   The chain's only rule, which is what the script leaves in a chain it filled.
   */
  const [rule] = rules;
  if ((rules.length > 1) || (rule === undefined)) {
    return {
      ok: false,
      met: `-A ${CHAIN_POSTROUTING} ${(rule ?? []).join(' ',)}`,
      expected: 'one rule, or none while the script had no interface to name',
    };
  }
  /**
   The interface and the classid that rule names.
   */
  const device = valueAfter({
    words: rule,
    flag: OUT_INTERFACE_FLAG,
  },);
  /**
   The classid the nat rule names.
   */
  const classid = valueAfter({
    words: rule,
    flag: CGROUP_FLAG,
  },);
  /**
   The rule the script would have written for that interface, which this rule has to be word for word.
   */
  const wanted = device.found && classid.found
    ? ruleMasquerade({
      device: device.value,
      classid: classid.value,
    },)
    : [];
  if ((!device.found) || (!classid.found)
    || (!sameRule({
      left: rule,
      right: wanted,
    },))) {
    return {
      ok: false,
      met: `-A ${CHAIN_POSTROUTING} ${rule.join(' ',)}`,
      expected: ruleMasquerade({
        device: '<interface>',
        classid: '<classid>',
      },)
        .join(' ',),
    };
  }
  return {
    ok: true,
    value: {
      device,
      classid,
    },
  };
}
