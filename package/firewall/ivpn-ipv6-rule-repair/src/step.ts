// The one step a round takes: the commands that make the chains what the client's own script would have
// written, or the sentence that ends the pass because there is nothing to do.
//
// Each command names the exact rule text it writes, and the interface repair replaces the nat chain's only
// rule in place with `-R 1`, which can neither add a rule nor remove one. The group's drop rule is added
// only after a fresh read of the chain it goes into, so a client rebuild the moment before cannot leave two
// copies of it.

import {
  countOf,
  hasInterface,
  type Rule,
  valueAfter,
} from './found.ts';
import {
  ruleGroupDrop,
} from './ivpn-rules.ts';
import type { ClientState, } from './assess.ts';
import type { PolicyState, } from './policy-rules.ts';
import type { Snapshot, } from './machine.ts';
import {
  CHAIN_INPUT,
  CHAIN_OUTPUT,
  CHAIN_POSTROUTING,
  DELETE_RULE,
  FILTER_TABLE,
  INSERT_RULE,
  INTERFACE_FOLDER,
  IP,
  IP6TABLES,
  LOCK_WAIT_SECONDS,
  NAT_TABLE,
  OUR_RULE_PROTOCOL,
  OUT_INTERFACE_FLAG,
  PROGRAM_NAME,
  REPLACE_RULE,
  SUPPRESSION_RULE,
} from './limit.ts';

/**
 One command of an edit, and the rule a chain must not already hold before it runs.
 The guard is read fresh as the command is about to run, because the client rewrites these chains whenever
 it reconnects: an edit decided from an earlier reading would add a second copy of a rule the client wrote
 in between.
 */
export type Planned = Readonly<{
  words: Rule;
  skipWhenPresent?: Readonly<{
    table: string;
    chain: string;
    rule: Rule;
  }>;
}>;

/**
 The commands one round runs, and the sentence the pass reports when they were applied.
 */
export type Edit = Readonly<{
  commands: readonly Planned[];
  effect: string;
  addedBlocks: boolean;
}>;

/**
 What one round decides to do.
 */
export type Step = Readonly<{
  kind: 'done';
  line: string;
  quiet: boolean;
}> | Readonly<{
  kind: 'edit';
  edit: Edit;
}>;

/**
 The words that run `ip6tables` with the lock wait, in one table, with one command after them.

 @param table - the table the command acts on

 @param command - the command's own words

 @returns the words of one whole invocation

 @example
 ```ts
 ip6tablesInvocation({ table: NAT_TABLE, command: ['-S'], },);
 ```
 */
export function ip6tablesInvocation({
  table,
  command,
}: Readonly<{
  table: string;
  command: Rule;
}>): Rule {
  return [
    IP6TABLES,
    '-w',
    LOCK_WAIT_SECONDS,
    '-t',
    table,
    ...command,
  ];
}

/**
 The same rule naming another interface, for the one field a build without an IPv6 route left wrong.

 @param rule - the rule the chain holds

 @param device - the interface this machine's IPv6 default route uses

 @returns the rule with that interface in place of the one it named

 @throws when the rule holds no `-o` word to replace

 @example
 ```ts
 withInterface({ rule: ['-o', '1', '-j', 'MASQUERADE'], device: 'wlan0', },);
 ```
 */
export function withInterface({
  rule,
  device,
}: Readonly<{
  rule: Rule;
  device: string;
}>): Rule {
  /**
   Where the interface name stands in the rule.
   */
  const index = rule.indexOf(OUT_INTERFACE_FLAG,);
  if (index === (-1)) {
    throw new Error(
      `${PROGRAM_NAME}: a rule that names no interface cannot be given one: ${rule.join(' ',)}`,
    );
  }
  return [
    ...rule.slice(
      0,
      index + 1,
    ),
    device,
    ...rule.slice(index + 2,),
  ];
}

/**
 The edit that keeps this package's main-table suppression rule in front of IVPN's mark rule, or takes it back
 when the split tunnel is off or IVPN's mark rule is gone, or the sentence that ends the pass.

 @param state - what the IPv6 policy rule list says and whether IVPN's split-tunnel chains are present

 @returns the step: an edit with the commands it runs, or the sentence that ends the pass

 @example
 ```ts
 policyStep({ ...state, splitTunnelOn: true, },);
 ```
 */
export function policyStep(state: PolicyState & Readonly<{ splitTunnelOn: boolean }>): Step {
  /**
   The commands that remove this package's suppression rules by their own preference and protocol tag.
   */
  const deletes: Planned[] = [];
  for (const priority of state.ours) deletes.push({ words: `${IP} -6 rule del pref ${String(priority,)} ${SUPPRESSION_RULE} protocol ${OUR_RULE_PROTOCOL}`.split(' ',), });
  /**
   Where IVPN's mark rule stands, when the list holds it.
   */
  const mark = state.markPriority;
  /**
   Whether the split tunnel is on with IVPN's mark rule present.
   */
  const keeping = state.splitTunnelOn && mark.found;
  /**
   Where IVPN's mark rule stands.
   */
  const markAt = mark.found ? mark.value : (-1);
  /**
   Whether this package's suppression rule already stands ahead of IVPN's mark rule.
   */
  /**
   Whether one preference stands ahead of IVPN's mark rule.

   @param priority - one suppression rule's preference

   @returns whether it is lower than IVPN's mark rule's preference
   */
  function aheadOf(priority: number,): boolean {
    return priority < markAt;
  }
  /**
   Whether this package's suppression rule already stands ahead of IVPN's mark rule.
   */
  const ahead = keeping
    && state.ours
      .some(aheadOf,);
  /**
   Whether another writer's suppression rule stands ahead of IVPN's mark rule.
   */
  const otherAhead = keeping
    && state.theirs
      .some(aheadOf,);
  /**
   Whether this round adds or moves the suppression rule.
   */
  const add = keeping && (!otherAhead)
    && (!ahead);
  /**
   Whether this round removes this package's suppression rule.
   */
  const remove = ((!keeping) || otherAhead) && (deletes.length > 0);
  if ((!add) && (!remove)) return {
    kind: 'done',
    quiet: true,
    line: `nothing to do: this package's main-table suppression rule needs no change.`,
  };
  if (add) deletes.push({ words: `${IP} -6 rule add ${SUPPRESSION_RULE} protocol ${OUR_RULE_PROTOCOL}`.split(' ',), });
  /**
   What this round did.
   */
  const effect = add ? `repaired: ${deletes.length === 1 ? 'added' : 'moved'} the IPv6 main-table suppression rule in front of IVPN's mark rule.` : `repaired: removed this package's IPv6 main-table suppression rule.`;
  return {
    kind: 'edit',
    edit: {
      commands: deletes,
      effect,
      addedBlocks: false,
    },
  };
}

/**
 What this pass does next, from what the machine says now and what this pass has already added.

 @param state - what IVPN's chains say

 @param snapshot - the whole read, which holds the interfaces and the default route

 @param addedBlocks - whether this pass added the group's drop rule, and so owns a second copy of it

 @returns the step: an edit with the commands it runs, or the sentence that ends the pass

 @example
 ```ts
 nextStep({ state, snapshot, addedBlocks: false, },);
 ```
 */
export function nextStep({
  state,
  snapshot,
  addedBlocks,
}: Readonly<{
  state: ClientState;
  snapshot: Snapshot;
  addedBlocks: boolean;
}>): Step {
  if (addedBlocks && state.duplicated) {
    return duplicateStep({ state, },);
  }
  if (!state.installed) {
    return {
      kind: 'done',
      quiet: true,
      line: `nothing to do: IVPN wrote its chains for a machine with no IPv6 default route, where the nat chain names no interface, and this repair decides no blocking policy of the client's.`,
    };
  }
  /**
   The interface the nat chain names.
   */
  const device = valueAfter({
    words: state.natRule,
    flag: OUT_INTERFACE_FLAG,
  },);
  if (!device.found) {
    return {
      kind: 'done',
      quiet: true,
      line: `nothing to do: ${CHAIN_POSTROUTING} (nat) names no interface.`,
    };
  }
  if (hasInterface({
    interfaces: snapshot.interfaces,
    name: device.value,
  },)) {
    return {
      kind: 'done',
      quiet: true,
      line: `nothing to do: ${CHAIN_POSTROUTING} (nat) names ${device.value}, which is an interface of this machine.`,
    };
  }
  if (!snapshot.defaultDevice
    .found) {
    return {
      kind: 'done',
      quiet: true,
      line: `nothing to do: this machine has no IPv6 default route, so no interface is the right one to name; ${device.value} is left in place.`,
    };
  }
  /**
   The interface this machine's IPv6 default route uses.
   */
  const wanted = snapshot.defaultDevice
    .value;
  if (!hasInterface({
    interfaces: snapshot.interfaces,
    name: wanted,
  },)) {
    return {
      kind: 'done',
      quiet: true,
      line: `nothing to do: the IPv6 default route names ${wanted}, which is not an interface folder under ${INTERFACE_FOLDER}; the repair writes no name it cannot see.`,
    };
  }
  return repairStep({
    state,
    wanted,
    named: device.value,
  },);
}

/**
 The commands that remove the second copy of the group's drop rule this pass added, when a client rebuild
 landed between its first edit and the next read.

 @param state - what IVPN's chains say now

 @returns the edit that removes one copy from each chain that holds two

 @example
 ```ts
 duplicateStep({ state, },);
 ```
 */
export function duplicateStep({ state, }: Readonly<{ state: ClientState }>): Step {
  /**
   The group's drop rule, as this build words it.
   */
  const drop = ruleGroupDrop({ classid: state.classid, },);
  /**
   The commands that remove one copy from each chain holding two.
   */
  const commands: Planned[] = [];
  /**
   The chains those commands touch, for the sentence they earn.
   */
  const chains: string[] = [];
  for (const [chain, rules] of [
    [
      CHAIN_OUTPUT,
      state.outputRules,
    ],
    [
      CHAIN_INPUT,
      state.inputRules,
    ],
  ] as const) {
    if (countOf({
      rules,
      rule: drop,
    },) < 2) {
      continue;
    }
    chains.push(chain,);
    commands.push({
      words: ip6tablesInvocation({
        table: FILTER_TABLE,
        command: [
          DELETE_RULE,
          chain,
          ...drop,
        ],
      },),
    },);
  }
  return {
    kind: 'edit',
    edit: {
      commands,
      effect: `removed the second copy of the group's drop rule this repair had added to ${chains.join(' and ',)}, where the client rebuilt its chains between this repair's two steps`,
      addedBlocks: true,
    },
  };
}

/**
 The commands that name the right interface in the nat chain, and add the group's drop rule where this
 build's IPv4 chains hold it.

 @param state - what IVPN's chains say

 @param wanted - the interface this machine's IPv6 default route uses

 @param named - the interface the chain names now, which is on no interface folder

 @returns the repair's edit

 @example
 ```ts
 repairStep({ state, wanted: 'wlan0', named: '1', },);
 ```
 */
export function repairStep({
  state,
  wanted,
  named,
}: Readonly<{
  state: ClientState;
  wanted: string;
  named: string;
}>): Step {
  /**
   The commands that repair the interface, and then the group's rule.
   */
  const commands: Planned[] = [
    {
      words: ip6tablesInvocation({
        table: NAT_TABLE,
        command: [
          REPLACE_RULE,
          CHAIN_POSTROUTING,
          '1',
          ...withInterface({
            rule: state.natRule,
            device: wanted,
          },),
        ],
      },),
    },
  ];
  /**
   What this repair did, for the one line the pass logs.
   */
  const effects: string[] = [
    `${CHAIN_POSTROUTING} (nat) names ${wanted}, the interface of this machine's IPv6 default route, where it named ${named}, which no interface folder holds`,
  ];
  /**
   Whether this build's IPv4 chains prove the group's rule was meant to be written.
   */
  const addBlocks = (!state.blocked) && state.ipv4Blocked;
  if (addBlocks) {
    /**
     The group's drop rule, as this build words it.
     */
    const drop = ruleGroupDrop({ classid: state.classid, },);
    for (const chain of [
      CHAIN_OUTPUT,
      CHAIN_INPUT,
    ]) {
      commands.push({
        words: ip6tablesInvocation({
          table: FILTER_TABLE,
          command: [
            INSERT_RULE,
            chain,
            '2',
            ...drop,
          ],
        },),
        skipWhenPresent: {
          table: FILTER_TABLE,
          chain,
          rule: drop,
        },
      },);
    }
    effects.push(`added the group's drop rule to ${CHAIN_OUTPUT} and ${CHAIN_INPUT}, where this build's IPv4 chains hold it and the IPv6 ones lacked it`);
  }
  return {
    kind: 'edit',
    edit: {
      commands,
      effect: `repaired: ${effects.join('; ',)}. IVPN's next rebuild of its rules replaces them.`,
      addedBlocks: addBlocks,
    },
  };
}
