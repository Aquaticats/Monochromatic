// What the IPv6 policy rule list says about IVPN's mark rule and the one main-table suppression rule this
// package owns, and the refusal that leaves these rules alone when the list holds one this package does not know.

import * as found from './found.ts';
import * as limit from './limit.ts';

/**
 What the IPv6 policy rule list says about IVPN's mark rule and the suppression rules it holds.
 */
export type PolicyState = Readonly<{
  markPriority: found.Found<number>;
  ours: readonly number[];
  theirs: readonly number[];
}>;

/**
 The policy rules this package understands. Any other line leaves the policy rules as they are, naming the line met.
 */
const KNOWN_POLICY_RULES: ReadonlySet<string> = new Set([
  'from all lookup local',
  'from all lookup main',
  'from all lookup default',
  limit.IVPN_MARK_RULE,
  `not from all fwmark ${limit.SPLITTUN_MARK} lookup 51820`,
],);

/**
 The sentence that leaves the policy rules alone.

 @param line - the rule this package does not know

 @returns the sentence, naming the rule
 */
function unknownRule(line: string,): string {
  return `refused: ip -6 rule show holds "${line}" where this package knows only the kernel's local, main and default rules, IVPN's mark rule, WireGuard's rule and a main-table suppression rule; the IPv6 policy rules were left as they are.`;
}

/**
 Reads the IPv6 policy rule list.

 @param lines - the lines `ip -6 rule show` printed

 @returns what the list says, or the sentence that leaves the policy rules alone

 @example
 ```ts
 assessPolicyRules({ lines: ['32766:\tfrom all lookup main'], },);
 ```
 */
export function assessPolicyRules({ lines, }: Readonly<{ lines: readonly string[] }>): string | PolicyState {
  /**
   The preferences of this package's suppression rules.
   */
  const ours: number[] = [];
  /**
   The preferences of suppression rules another writer made.
   */
  const theirs: number[] = [];
  /**
   The preferences of IVPN's mark rule, when the list holds it.
   */
  const marks: number[] = [];
  for (const raw of lines) {
    /**
     The line without its surrounding whitespace.
     */
    const line = raw.trim();
    if (line === '') continue;
    /**
     Where the preference ends and the rule's words begin.
     */
    const colon = line.indexOf(':',);
    /**
     The rule's preference text.
     */
    const priorityText = line.split(':',)[0] ?? '';
    /**
     The rule's preference.
     */
    const priority = Number(priorityText,);
    if ((colon <= 0) || (priorityText === '')
      || (!Number.isInteger(priority,))
      || (priority < 0)) return unknownRule(line,);
    /**
     The rule's words, after its preference and colon.
     */
    const rest = line.slice(colon + 1,)
      .trim()
      .split(' ',);
    /**
     The rule's words as one text.
     */
    const text = rest.join(' ',);
    if (KNOWN_POLICY_RULES.has(text,)) {
      if (text === limit.IVPN_MARK_RULE) marks.push(priority,);
      continue;
    }
    if (text === limit.SUPPRESSION_RULE) {
      theirs.push(priority,);
      continue;
    }
    /**
     The prefix of a main-table suppression rule that carries a protocol tag.
     */
    const protoPrefix = `${limit.SUPPRESSION_RULE} proto `;
    if (text.startsWith(protoPrefix,)) {
      /**
       The protocol value after the tag.
       */
      const protocol = text.slice(protoPrefix.length,);
      if ((protocol !== '') && Number.isInteger(Number(protocol,))) {
        if (protocol === limit.OUR_RULE_PROTOCOL) ours.push(priority,);
        else theirs.push(priority,);
        continue;
      }
    }
    return unknownRule(line,);
  }
  /**
   IVPN's mark rule, when the list held one.
   */
  const markPriority: found.Found<number> = marks.length === 0 ? found.ABSENT : found.found(marks[0] ?? (-1),);
  return {
    markPriority,
    ours,
    theirs,
  };
}
