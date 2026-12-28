// The call expectations and claim shape shared by the built module step's check scenarios.
//
// What:  names the built module files the stand-in `insmod` and `modinfo` are handed, the two reads every run that has
//        both module files begins with, and the shape of one scenario's claims.

import { join, } from 'node:path';

import { THE_BUILT_MODULE_STEP_CHECK_WORK, } from './the-built-module-step-check-trees.ts';
import {
  STAND_IN_KERNEL,
  type Scenario,
} from './the-built-module-step-check-stand-ins.ts';

//region The expected calls

/**
 The module file the stand-in `insmod` is handed, which every call expectation spells out.
 */
export const BUILT_SPL: string = join(
  THE_BUILT_MODULE_STEP_CHECK_WORK,
  'modules',
  STAND_IN_KERNEL,
  'extra',
  'spl.ko',
);

/**
 The zfs module file, which every call expectation spells out.
 */
export const BUILT_ZFS: string = join(
  THE_BUILT_MODULE_STEP_CHECK_WORK,
  'modules',
  STAND_IN_KERNEL,
  'extra',
  'zfs.ko',
);

/**
 The two reads every run that has both module files begins with, in the order the step
 makes them: this recipe's own zfs file first, which is the version the whole decision
 rests on, then spl's.
 */
export const READS: readonly string[] = [
  `modinfo --field version ${BUILT_ZFS}`,
  `modinfo --field version ${BUILT_SPL}`,
];

//endregion The expected calls

//region One scenario's claims

/**
 Every claim one scenario makes, said in the words a reader needs when it fails.
 */
export type Expectation = {
  /**
   The state a guest starts from.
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
