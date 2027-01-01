/**
 What changes in the plan when the Rust tests of a run go to a rented machine (doc/decision/ci-provider.md).

 The check keeps its one job, `rust-tests`. That job then has a single leg, waits for the workflow that rents the machine
 and takes over its result, so every rule about a check and its job stays as it is.

 @module
 */

import type { CheckDecision, } from './ci-push-checks-types.ts';

/**
 The check that can go to a rented machine.
 */
export const RENTED_CHECK_ID = 'rust-tests';

/**
 The one leg of a rented check, as the workflow's matrix reads it.
 */
export const RENTED_MATRIX: string = JSON.stringify([{
  shard: 1,
  shards: 1,
  rented: true,
},],);

/**
 The plan with the Rust tests on a rented machine, or the plan as it is.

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
    return (decision.id === RENTED_CHECK_ID) && decision.run
      ? {
        ...decision,
        matrix: RENTED_MATRIX,
      }
      : decision;
  },);
}

/**
 The plan's line that says whether a machine is rented for the Rust tests.

 @param decisions - each check's answer

 @param rents - whether this run rents

 @returns the line for the step's outputs

 @example
 ```ts
 rentedLineOf({ decisions: [], rents: true }); // 'check-rust-tests-rented=false'
 ```
 */
export function rentedLineOf({
  decisions,
  rents,
}: {
  readonly decisions: readonly CheckDecision[];
  readonly rents: boolean;
},): string {
  /**
   Whether the Rust tests run and go to a rented machine.
   */
  const rented = rents && decisions.some(function isRented(decision,): boolean {
    return (decision.id === RENTED_CHECK_ID) && decision.run;
  },);
  return `check-${RENTED_CHECK_ID}-rented=${String(rented,)}`;
}

/**
 The plan as the workflow reads it: where the Rust tests run, and the line that says so.

 @param decisions - each check's answer

 @param rents - whether this run rents, by default what the workflow says

 @returns the decisions to publish and the line to publish beside them

 @example
 ```ts
 planOnItsMachine({ decisions: [], rents: false }).rentedLine; // 'check-rust-tests-rented=false'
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
  readonly rentedLine: string;
} {
  return {
    decisions: decisionsOnARentedMachine({
      decisions,
      rents,
    },),
    rentedLine: rentedLineOf({
      decisions,
      rents,
    },),
  };
}
