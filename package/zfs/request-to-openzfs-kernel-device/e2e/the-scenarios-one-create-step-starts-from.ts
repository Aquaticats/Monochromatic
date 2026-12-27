// The scenarios of the create-step check, each one way a create can end against the stand-in `mvm`.
//
// What:  the bounds and control files one create-step scenario starts from, named so the check's claims can say which
//        run they are about.
// Why apart: the check file keeps its holds under the linter's line limit.

import {
  SHORT_BOUNDS,
  SLEEP_PAST_THE_CREATE_BOUND,
  type Scenario,
} from './running-the-create-step.ts';

//region The scenarios

/**
 The slowest create this repository recorded, on `ovh`
 (`doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/gb-i2-inside-lock-steps.txt`, `b3-8-flex`).
 The shipped bound is held against it rather than against a figure of its own.
 */
export const SLOWEST_RECORDED_CREATE_MS = 88_129;

/**
 How much room the shipped bound leaves over the slowest create recorded.
 */
export const HEADROOM_OVER_THE_SLOWEST_CREATE = 3;

/**
 The run whose create outlasts the bound it was given, which is the state the defect was found in.
 */
export const KILLED: Scenario = {
  name: 'a create its bound kills',
  backend: 'ovh',
  bounds: SHORT_BOUNDS,
  controls: {
    'create-records-machine': 'yes',
    'create-sleep-ms': SLEEP_PAST_THE_CREATE_BOUND,
    'create-state': 'active',
  },
};

/**
 The run whose create records the machine and then fails, which is a provider that took the request and did not answer.
 */
export const FAILED_AFTER_IT_STARTED: Scenario = {
  name: 'a create that fails after its provider was asked for a machine',
  backend: 'ovh',
  bounds: SHORT_BOUNDS,
  controls: {
    'create-records-machine': 'yes',
    'create-exit': '3',
  },
};

/**
 The run whose create worked and whose folder step after it failed, which is a machine that exists and a step that
 ended.
 */
export const FOLDER_STEP_FAILED: Scenario = {
  name: 'a create that worked and whose folder step then failed',
  backend: 'ovh',
  bounds: SHORT_BOUNDS,
  controls: {
    'create-records-machine': 'yes',
    'exec-exit': '2',
  },
};

/**
 The run whose create fails before the provider held a machine, which is a region with nothing in stock.
 */
export const ASKED_FOR_NOTHING: Scenario = {
  name: 'a create that fails before any machine existed',
  backend: 'ovh',
  bounds: SHORT_BOUNDS,
  controls: { 'create-exit': '1', },
};

/**
 The account processor quota refusal a real shared-tier Beam create answered on 2026-12-17,
 copied from `package/mvm/cli/src/backend/beam/beam-parts.unit.test.ts` where it is recorded.
 */
export const REAL_ACCOUNT_QUOTA_REFUSAL = 'Error: concurrency_limit_reached: cpu quota exceeded';

/**
 The run whose provider refuses the create in its own words, which the refusal must repeat.
 */
export const REFUSED_WITH_REASON: Scenario = {
  name: 'a create the provider refuses with a reason',
  backend: 'beam',
  bounds: SHORT_BOUNDS,
  controls: {
    'create-exit': '1',
    'create-message': REAL_ACCOUNT_QUOTA_REFUSAL,
  },
};

/**
 The run whose create works, which must leave the machine alone: destroying it is the ending step's job.
 */
export const WORKED: Scenario = {
  name: 'a create that works',
  backend: 'ovh',
  bounds: SHORT_BOUNDS,
  controls: { 'create-records-machine': 'yes', },
};

/**
 The run whose create works with the two size floors a backend without named sizes takes, which must reach `mvm create`
 after the image word and before the machine's name.
 */
export const SIZED: Scenario = {
  name: 'a create at the size its caller asked for',
  backend: 'beam',
  bounds: SHORT_BOUNDS,
  controls: { 'create-records-machine': 'yes', },
  sizeWords: [
    '--vcpus',
    '8',
    '--memory',
    '16',
  ],
};

//endregion The scenarios
