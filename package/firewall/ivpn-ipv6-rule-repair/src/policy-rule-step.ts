// What a round does about the one IPv6 policy rule this package owns: put it in front of IVPN's mark rule, take
// it back, or leave the rule list alone.

import {
  IP,
  OUR_RULE_PROTOCOL,
  SUPPRESSION_RULE,
} from './limit.ts';
import type { PolicyState, } from './policy-rules.ts';
import type {
  Planned,
  Step,
} from './step.ts';

/**
 The edit that keeps this package's main-table suppression rule in front of IVPN's mark rule, or takes it back
 when the split tunnel is off or IVPN's mark rule is gone, or the sentence that ends the pass.

 @param policy - what the IPv6 policy rule list says, or the sentence that leaves those rules alone

 @param splitTunnelOn - whether IVPN's split-tunnel chains are present

 @returns the step: an edit with the commands it runs, or the sentence that ends the pass

 @example
 ```ts
 policyStep({ policy: { markPriority, ours: [], theirs: [], }, splitTunnelOn: true, },);
 ```
 */
export function policyStep({
  policy,
  splitTunnelOn,
}: Readonly<{
  policy: string | PolicyState;
  splitTunnelOn: boolean;
}>): Step {
  if ((typeof policy) === 'string') return {
    kind: 'done',
    quiet: true,
    line: policy,
  };
  /**
   The commands that remove this package's suppression rules by their own preference and protocol tag.
   */
  const deletes: Planned[] = [];
  for (const priority of policy.ours) deletes.push({ words: `${IP} -6 rule del pref ${String(priority,)} ${SUPPRESSION_RULE} protocol ${OUR_RULE_PROTOCOL}`.split(' ',), });
  /**
   Where IVPN's mark rule stands, when the list holds it.
   */
  const mark = policy.markPriority;
  /**
   Whether the split tunnel is on with IVPN's mark rule present.
   */
  const keeping = splitTunnelOn && mark.found;
  /**
   Where IVPN's mark rule stands.
   */
  const markAt = mark.found ? mark.value : (-1);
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
    && policy.ours
      .some(aheadOf,);
  /**
   Whether another writer's suppression rule stands ahead of IVPN's mark rule.
   */
  const otherAhead = keeping
    && policy.theirs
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
