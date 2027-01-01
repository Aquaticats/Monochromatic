/**
 Removing the policy rules of one interface at the exact preferences its claim records.

 A `suppress_prefixlength 0` rule names no interface and no table, so a delete by shape
 takes whichever rule of that shape comes first, which belonged to another tunnel as often
 as to this one. The preference in the claim is what makes the removal exact.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { isAbsentDelete, } from './ip-delete.ts';
import { runAllowingFailure, } from './runner.ts';
import {
  releasePolicyClaim,
  type ClaimFamily,
  type PolicyClaim,
} from './tunnel-policy-claim.ts';

/**
 Module logger for the removal of claimed rules.
 */
const l = tagged({ tag: 'tunnel-route-claimed-removal', },);

/**
 Removes one rule of one family at an exact preference, tolerating its absence.
 
 @param proto - Address family.

 @param preference - Preference of the rule.

 @example
 ```ts
 await removeRuleAtPreference({ proto: '-4', preference: 32764 });
 ```
 */
async function removeRuleAtPreference(
  {
    proto,
    preference,
  }: {
    readonly proto: ClaimFamily;
    readonly preference: number;
  },
): Promise<void> {
  /**
   What the delete ended with.
   */
  const deletion = await runAllowingFailure({
    command: 'ip',
    args: [
      proto,
      'rule',
      'delete',
      'pref',
      String(preference,),
    ],
  },);
  if ((deletion.exitCode === 0) || isAbsentDelete({ result: deletion, },))
    return;
  l.warn(
    `could not remove the ${proto} rule at preference ${String(preference,)}: ${deletion.stderr
      .trim()}`,
  );
}

/**
 Removes the policy rules an interface's claim names, and the claim itself.

 The preferences are what makes this exact: the suppression rule names no interface
 and no table, so a delete by shape takes whichever rule of that shape comes first,
 which is how the `down` of one tunnel used to delete another tunnel's suppression.
 The families are the ones the tunnel installed rules for, so a tunnel that never
 had an IPv6 rule leaves its neighbour's IPv6 rule alone.

 @param claim - What the interface owns.

 @example
 ```ts
 await removeClaimedRules({ claim });
 ```
 */
export async function removeClaimedRules({ claim, }: { readonly claim: PolicyClaim; },): Promise<void> {
  /* oxlint-disable eslint/no-await-in-loop -- Each preference is removed in turn so a failure names it. */
  for (const proto of claim.families) {
    await removeRuleAtPreference({
      proto,
      preference: claim.suppressionPreference,
    },);
    await removeRuleAtPreference({
      proto,
      preference: claim.suppressionPreference + 1,
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  await releasePolicyClaim({ claim, },);
}
