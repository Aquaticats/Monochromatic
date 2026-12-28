// The call expectations and claim shape shared by the template module step's check scenarios.
//
// What:  names the three reads every run begins with, and the shape of one scenario's claims.

import type { Scenario, } from './the-template-module-step-check-stand-ins.ts';

//region The expected calls

/**
 The three reads every run begins with, in the order the step makes them: the file this
 template installs, the version that file states, and the version its spl file states.
 The step reads these before it loads anything, so a file that is not there or carries
 another release is refused with nothing loaded.
 */
export const READS: readonly string[] = [
  'modinfo --field filename zfs',
  'modinfo --field version zfs',
  'modinfo --field version spl',
];

//endregion The expected calls

//region One scenario's claims

/**
 Every claim one scenario makes, said in the words a reader needs when it fails.
 */
export type Expectation = {
  /**
   The state the template guest starts from.
   */
  readonly scenario: Scenario;
  /**
   The words the step's output must hold.
   */
  readonly says: readonly string[];
  /**
   Whether the step must end with status zero or a refusal.
   */
  readonly status: 'zero' | 'nonzero';
  /**
   The stand-in calls the step must make, in order.
   */
  readonly calls: readonly string[];
  /**
   The modules the step must leave loaded, each as `name version`.
   */
  readonly loaded: readonly string[];
};

//endregion One scenario's claims
