/**
 The shapes a fixture's scripted check is written in: what it does in one pass, what it does before and after the update,
 and what the world records of a check that ran.

 They sit here rather than in the fixture so the runner that answers them can be a sibling without either file using the
 other.

 @module
 */

import type { PackageCheck, } from '../dist/final/node/testing-build.mjs';

/**
 What a scripted check does in one pass.
 */
export type ScriptedPass = {
  /**
   Exit status the check ends with.
   */
  readonly exitCode: number;
  /**
   Whether the check is stopped for running past its time bound.
   */
  readonly timedOut?: boolean;
  /**
   Output the check printed.
   */
  readonly output?: string;
  /**
   Seconds the check took.
   */
  readonly seconds?: number;
};

/**
 What a scripted check does before and after the update.
 */
export type ScriptedCheck = {
  /**
   The pass before the update commits.
   */
  readonly before: ScriptedPass;
  /**
   The pass after the update commits.
   */
  readonly after: ScriptedPass;
};

/**
 One check the fixture ran, recorded in the world.
 */
export type ScriptedCheckRun = {
  /**
   Task name of the check, `//package/x/y:task`.
   */
  readonly key: string;
  /**
   Pass the check ran in.
   */
  readonly pass: 'after' | 'before';
  /**
   Kind the discovery gave the check, which decides its pool.
   */
  readonly kind: PackageCheck['kind'];
  /**
   Time bound the discovery gave the check, in milliseconds.
   */
  readonly timeoutMs: number;
};
