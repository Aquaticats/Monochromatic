/**
 What changes in the plan when the Rust tests of a run go to a rented machine (doc/decision/ci-provider.md).

 The check keeps its one job, `rust-tests`. That job then has a single leg, waits for the workflow that rents the machine
 and takes over its result, so every rule about a check and its job stays as it is.

 @module
 */

import type { CheckDecision, } from './ci-push-checks-types.ts';
import {
  isRentedCheckId,
  type RentedCheckId,
} from './ci-rented-checks.data.ts';

/**
 The checks that can go to a rented machine, in the order of their names.
 */
export const RENTED_CHECK_IDS: readonly RentedCheckId[] = [
  'closure-rust',
  'rust-lint',
  'rust-tests',
];

/**
 The one leg of a rented check, as the workflow's matrix reads it.
 */
export const RENTED_MATRIX: string = JSON.stringify([{
  shard: 1,
  shards: 1,
  rented: true,
},],);

/**
 The plan with the checks that can go there on rented machines, or the plan as it is.

 @param decisions - each check's answer

 @param rents - whether this run rents, which the workflow says

 @returns the decisions, in the same order

 @example
 ```ts
 decisionsOnARentedMachine({ decisions: [], rents: true }); // []
 ```
 */
export function decisionsOnARentedMachine({
  decisions,
  rents,
}: {
  readonly decisions: readonly CheckDecision[];
  readonly rents: boolean;
},): readonly CheckDecision[] {
  if (!rents) return decisions;
  return decisions.map(function onItsMachine(decision,): CheckDecision {
    return isRentedCheckId(decision.id,) && decision.run
      ? {
        ...decision,
        matrix: RENTED_MATRIX,
      }
      : decision;
  },);
}

/**
 The plan's lines that say for which checks a machine is rented.

 @param decisions - each check's answer

 @param rents - whether this run rents

 @returns one line for each check that can be rented for, for the step's outputs

 @example
 ```ts
 rentedLinesOf({ decisions: [], rents: true }); // 'check-rust-lint-rented=false\ncheck-rust-tests-rented=false'
 ```
 */
export function rentedLinesOf({
  decisions,
  rents,
}: {
  readonly decisions: readonly CheckDecision[];
  readonly rents: boolean;
},): string {
  return RENTED_CHECK_IDS.map(function lineOf(id,): string {
    /**
     Whether this check runs and goes to a rented machine.
     */
    const rented = rents && decisions.some(function isRented(decision,): boolean {
      return (decision.id === id) && decision.run;
    },);
    return `check-${id}-rented=${String(rented,)}`;
  },)
    .join('\n',);
}

/**
 The plan as the workflow reads it: where each check runs, and the lines that say so.

 @param decisions - each check's answer

 @param rents - whether this run rents, by default what the workflow says

 @returns the decisions to publish and the lines to publish beside them

 @example
 ```ts
 planOnItsMachine({ decisions: [], rents: false }).rentedLines; // one line for each check, all false
 ```
 */
export function planOnItsMachine({
  decisions,
  rents = process.env
    .CI_PUSH_CHECKS_RENTED
    === 'true',
}: {
  readonly decisions: readonly CheckDecision[];
  readonly rents?: boolean;
},): {
  readonly decisions: readonly CheckDecision[];
  readonly rentedLines: string;
} {
  return {
    decisions: decisionsOnARentedMachine({
      decisions,
      rents,
    },),
    rentedLines: rentedLinesOf({
      decisions,
      rents,
    },),
  };
}
