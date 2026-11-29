// What IVPN's own chains say, and the refusal that ends a pass when they are not IVPN's.
//
// The client rewrites these chains whenever it reconnects, so this file only reads: it never edits a rule,
// and every refusal it writes names the chain it read and the rule it met beside the rule the script writes
// there.

import {
  chainNamed,
  countOf,
  type Chain,
  type Rule,
} from './found.ts';
import {
  inputShapes,
  judgeFilterChain,
  judgeNat,
  outputShapes,
} from './chain-shapes.ts';
import {
  ruleGroupDrop,
  ruleOutsideAccept,
} from './ivpn-rules.ts';
import {
  classidOf,
  withoutExtraCopies,
} from './rule-compare.ts';
import type { Snapshot, } from './machine.ts';
import {
  CHAIN_INPUT,
  CHAIN_OUTPUT,
  CHAIN_POSTROUTING,
  MANGLE_CHAINS,
} from './limit.ts';

/**
 What IVPN's own chains say about the group they carry, once the repair has decided they are IVPN's.
 */
export type ClientState = Readonly<{
  classid: string;
  installed: boolean;
  blocked: boolean;
  natRule: Rule;
  outputRules: readonly Rule[];
  inputRules: readonly Rule[];
  duplicated: boolean;
  ipv4Blocked: boolean;
}>;

/**
 What reading IVPN's chains came to.
 */
export type Assessment = Readonly<{
  kind: 'absent';
}> | Readonly<{
  kind: 'refused';
  line: string;
}> | Readonly<{
  kind: 'known';
  state: ClientState;
}>;

/**
 Whether the IPv4 chains are the same build's, and hold the group's drop rule.
 The two families come from one run of one script, and that script gives IPv6 the block rule whenever it
 gives IPv4 one (`splittun.sh:242-243` against `:226-227`): an IPv4 chain holding both the inverse-mode
 outside accept and the group's drop rule is proof the IPv6 rule was meant to be written. The reverse is
 not proof, so a missing IPv4 rule decides nothing.

 @param chains - the IPv4 filter chains

 @param classid - the classid the IPv6 chains name

 @returns whether both IPv4 chains hold the group's drop rule beside the outside accept

 @example
 ```ts
 ipv4Blocked({ chains: [], classid: '1230393422', },); // false
 ```
 */
export function ipv4Blocked({
  chains,
  classid,
}: Readonly<{
  chains: readonly Chain[];
  classid: string;
}>): boolean {
  /**
   The outside-accept rule and the group's drop rule, as this build's classid words them.
   */
  const accept = ruleOutsideAccept({ classid, },);
  /**
   The group's drop rule, worded with this build's classid.
   */
  const drop = ruleGroupDrop({ classid, },);
  /**
   Whether one IPv4 chain holds both of those rules exactly once.

   @param chain - the chain

   @returns whether it holds each of them once
   */
  function holdsBoth(chain: Chain,): boolean {
    return (countOf({
      rules: chain.rules,
      rule: accept,
    },) === 1) && (countOf({
      rules: chain.rules,
      rule: drop,
    },) === 1);
  }
  /**
   The IPv4 output chain, when the listing declares it.
   */
  const output = chainNamed({
    chains,
    name: CHAIN_OUTPUT,
  },);
  /**
   The IPv4 input chain, when the listing declares it.
   */
  const input = chainNamed({
    chains,
    name: CHAIN_INPUT,
  },);
  if ((!output.found) || (!input.found)) return false;
  return holdsBoth(output.value,) && holdsBoth(input.value,);
}

/**
 The refusal a chain's absence produces.

 @param name - the chain IVPN's script declares and this machine does not have

 @returns the sentence the pass logs

 @example
 ```ts
 missingChainLine({ name: 'IVPN_ST_INPUT', },);
 ```
 */
export function missingChainLine({ name, }: Readonly<{ name: string }>): string {
  return `refused: ip6tables has no chain ${name}, and IVPN's script declares all six of its chains together (splittun.sh:200-205); nothing was changed.`;
}

/**
 The refusal a chain's reading produces.

 @param chain - the chain the reading named

 @param judgement - what the reading found

 @param line - the line of `splittun.sh` that writes the rule the chain was read against

 @returns the sentence the pass logs

 @example
 ```ts
 refusalLine({ chain: 'IVPN_ST_INPUT', judgement: { met: 'x', expected: 'y', }, line: 223, },);
 ```
 */
export function refusalLine({
  chain,
  judgement,
  line,
}: Readonly<{
  chain: string;
  judgement: Readonly<{
    met: string;
    expected: string
  }>;
  line: number;
}>): string {
  return `refused: ${chain} holds "${judgement.met}" where IVPN's script writes "${judgement.expected}" (splittun.sh:${String(line,)}); nothing was changed, and the chain is never edited.`;
}

/**
 Reads what the snapshot says about IVPN's chains.

 @param snapshot - the whole read

 @returns what the chains say, the refusal that ends the pass, or the absence of every chain

 @example
 ```ts
 assess({ snapshot, },); // { kind: 'known', state }, { kind: 'refused', line } or { kind: 'absent' }
 ```
 */
export function assess({ snapshot, }: Readonly<{ snapshot: Snapshot }>): Assessment {
  /**
   The IPv6 output chain, when the listing declares it.
   */
  const output = chainNamed({
    chains: snapshot.filter,
    name: CHAIN_OUTPUT,
  },);
  /**
   The IPv6 input chain, when the listing declares it.
   */
  const input = chainNamed({
    chains: snapshot.filter,
    name: CHAIN_INPUT,
  },);
  /**
   The nat chain the source-address rule sits in.
   */
  const nat = chainNamed({
    chains: snapshot.nat,
    name: CHAIN_POSTROUTING,
  },);
  /**
   Each mangle chain's declaration, in the order this program requires them.
   */
  const mangle = MANGLE_CHAINS.map(function present(name,) {
    return chainNamed({
      chains: snapshot.mangle,
      name,
    },);
  },);
  /**
   Which of the six chains this machine has.
   */
  const present = [
    output.found,
    input.found,
    nat.found,
    ...mangle.map(function isThere(chain,) {
      return chain.found;
    },),
  ];
  if (!present.includes(true,)) return { kind: 'absent', };
  if (!output.found) {
    return {
      kind: 'refused',
      line: missingChainLine({ name: CHAIN_OUTPUT, },),
    };
  }
  if (!input.found) {
    return {
      kind: 'refused',
      line: missingChainLine({ name: CHAIN_INPUT, },),
    };
  }
  if (!nat.found) {
    return {
      kind: 'refused',
      line: missingChainLine({ name: `${CHAIN_POSTROUTING} (nat)`, },),
    };
  }
  for (const [index, chain] of mangle.entries()) {
    if (chain.found) continue;
    /**
     The mangle chain this machine lacks.
     */
    const name = MANGLE_CHAINS[index] ?? '';
    return {
      kind: 'refused',
      line: missingChainLine({ name: `${name} (mangle)`, },),
    };
  }
  /**
   What the nat chain's one rule says.
   */
  const natJudgement = judgeNat({ rules: nat.value
    .rules, },);
  if (!natJudgement.ok) {
    return {
      kind: 'refused',
      line: refusalLine({
        chain: `${CHAIN_POSTROUTING} (nat)`,
        judgement: natJudgement,
        line: 212,
      },),
    };
  }
  /**
   The classid the nat rule names, when it names one.
   */
  const named = natJudgement.value
    .classid;
  /**
   The classid every chain of this build names.
   */
  const classid = named.found ? named : classidOf({ rules: output.value
    .rules, },);
  if (!classid.found) {
    return {
      kind: 'refused',
      line: `refused: ${CHAIN_OUTPUT} names no cgroup classid where IVPN's script writes one in every rule of the group's chains (splittun.sh:28); nothing was changed.`,
    };
  }
  /**
   The group's drop rule, as this build words it.
   */
  const drop = ruleGroupDrop({ classid: classid.value, },);
  /**
   Whether a chain holds the drop rule more than once.
   */
  const duplicated = (countOf({
    rules: output.value
      .rules,
    rule: drop,
  },) > 1) || (countOf({
    rules: input.value
      .rules,
    rule: drop,
  },) > 1);
  /**
   What the output chain says, read against the shapes the script writes.
   */
  const outputJudgement = judgeFilterChain({
    chain: CHAIN_OUTPUT,
    rules: withoutExtraCopies({
      rules: output.value
        .rules,
      rule: drop,
    },),
    shapes: outputShapes({ classid: classid.value, },),
  },);
  if (!outputJudgement.ok) {
    return {
      kind: 'refused',
      line: refusalLine({
        chain: CHAIN_OUTPUT,
        judgement: outputJudgement,
        line: 222,
      },),
    };
  }
  /**
   What the input chain says, read against the shapes the script writes.
   */
  const inputJudgement = judgeFilterChain({
    chain: CHAIN_INPUT,
    rules: withoutExtraCopies({
      rules: input.value
        .rules,
      rule: drop,
    },),
    shapes: inputShapes({ classid: classid.value, },),
  },);
  if (!inputJudgement.ok) {
    return {
      kind: 'refused',
      line: refusalLine({
        chain: CHAIN_INPUT,
        judgement: inputJudgement,
        line: 223,
      },),
    };
  }
  if (outputJudgement.value
    .installed
    !== natJudgement.value
      .device
      .found) {
    return {
      kind: 'refused',
      line: `refused: ${CHAIN_OUTPUT} is written for a machine ${outputJudgement.value
        .installed ? 'with' : 'without'} an interface to name and ${CHAIN_POSTROUTING} (nat) ${natJudgement.value
          .device
          .found ? 'names' : 'names no'} interface, where IVPN's script writes both from one variable (splittun.sh:211-231); nothing was changed.`,
    };
  }
  if (outputJudgement.value
    .installed
    !== inputJudgement.value
      .installed) {
    return {
      kind: 'refused',
      line: `refused: ${CHAIN_OUTPUT} and ${CHAIN_INPUT} are written for different machines, one with an interface to name and one without, where IVPN's script writes both from one variable (splittun.sh:221-231); nothing was changed.`,
    };
  }
  if (outputJudgement.value
    .blocked
    !== inputJudgement.value
      .blocked) {
    return {
      kind: 'refused',
      line: `refused: ${CHAIN_OUTPUT} ${outputJudgement.value
        .blocked ? 'holds' : 'lacks'} the group's drop rule and ${CHAIN_INPUT} ${inputJudgement.value
          .blocked ? 'holds' : 'lacks'} it, where IVPN's script writes both or neither (splittun.sh:242-243); nothing was changed.`,
    };
  }
  return {
    kind: 'known',
    state: {
      classid: classid.value,
      installed: natJudgement.value
        .device
        .found,
      blocked: outputJudgement.value
        .blocked,
      natRule: nat.value
        .rules[0]
        ?? [],
      outputRules: output.value
        .rules,
      inputRules: input.value
        .rules,
      duplicated,
      ipv4Blocked: ipv4Blocked({
        chains: snapshot.ipv4Filter,
        classid: classid.value,
      },),
    },
  };
}
