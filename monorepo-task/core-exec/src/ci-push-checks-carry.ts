/**
 The carry token one check's plan-job record step writes into a run on `main`.

 The token lets the next push start a passing check from its last observed pass after the run that observed it leaves the
 run-list window, and it is what makes a failed, cancelled or cut-off run unable to invent a pass. A check that runs at
 night is carried the same way by the daily runs, which are the only ones that read its record.

 @module
 */

import { STATE_MERGE_OF_CHECK, } from './ci-push-checks-per-package-state-checks.ts';
import type { RunKind, } from './ci-push-checks-decision.ts';
import type {
  CheckDecision,
  PushCheck,
  RecordState,
} from './ci-push-checks-types.ts';

/**
 How many milliseconds one second holds, which is the unit the `passedAt` token spells.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 What the check chooser job's carry record step writes for one check on a push to main.

 A check the push did not need is carried as a pass at this head, because nothing it reads changed since its last pass.
 A check that runs, or one another system defers, carries the last pass already observed with the moment of the run that
 observed it, so a later plan can deepen its history to that moment after the run leaves the run-list window. A check
 with no known pass, or one whose record could not be read, carries nothing and cannot invent a pass.

 @param check - the check whose carry token is built

 @param kind - the kind of run

 @param decision - the check's decision

 @param record - what the store answered for the check

 @param headCommit - the commit this run validates

 @returns the state tokens of the check chooser job's carry record step, or an empty string when it writes none

 @example
 ```ts
 carryTokenOf({ check, kind: 'push-main', decision, record, headCommit });
 ```
 */
export function carryTokenOf({
  check,
  kind,
  decision,
  record,
  headCommit,
}: {
  readonly check: PushCheck;
  readonly kind: RunKind;
  readonly decision: CheckDecision;
  readonly record: RecordState;
  readonly headCommit: string;
},): string {
  /**
   Whether this run is one that writes this check's carried pass.
   */
  const carries = check.nightly === true ? kind === 'schedule' : kind === 'push-main';
  if ((!carries) || decision.fail) return '';
  if (record.kind !== 'found') return '';
  /**
   The state tokens the carry record step's name spells after its marker.
   */
  const tokens: string[] = [];
  if (decision.record === 'always') {
    if (STATE_MERGE_OF_CHECK.has(check.id,)) tokens.push('state=0',);
    tokens.push(`passed=${headCommit}`,);
    return tokens.join(' ',);
  }
  if (STATE_MERGE_OF_CHECK.has(check.id,) && (record.state !== undefined)) {
    // The stored record state is already the whole token, `state=...`, as the record step spells it.
    tokens.push(record.state,);
  }
  tokens.push(`passed=${record.commit}`,);
  if (record.observedAt !== undefined) {
    tokens.push(`passedAt=${String(Math.floor(record.observedAt
      .getTime()
      / MILLISECONDS_PER_SECOND,),)}`,);
  }
  return tokens.join(' ',);
}
