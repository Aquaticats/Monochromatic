// The template module step's scenarios for loading and replacing the template's module.
//
// What:  the states in which a template guest starts empty, already runs the template's module, or meets a load that
//        fails or replaces another module.

import {
  ALREADY_RUNNING_WORDS,
  LOADED_WORDS,
  NOTHING_LOADED_WORDS,
  REFUSAL_WORDS,
} from './load-the-template-module-step.ts';
import {
  MODULE_FILE,
  OTHER_RELEASE,
  TEMPLATE_RELEASE,
} from './the-template-module-step-check-stand-ins.ts';
import {
  READS,
  type Expectation,
} from './the-template-module-step-check-expected-calls.ts';

//region The scenarios

/**
 The first group of states a template module step can meet, in the order the check holds them.
 */
export const LOADING_SCENARIOS: readonly Expectation[] = [
  {
    scenario: {
      name: 'a fresh guest with nothing loaded gets the module the template installs',
      files: {
        spl: TEMPLATE_RELEASE,
        zfs: TEMPLATE_RELEASE,
      },
    },
    says: [
      NOTHING_LOADED_WORDS,
      LOADED_WORDS,
      `zfs ${TEMPLATE_RELEASE}`,
      `from ${MODULE_FILE}`,
    ],
    status: 'zero',
    calls: [
      ...READS,
      'modprobe zfs',
    ],
    loaded: [
      `zfs ${TEMPLATE_RELEASE}`,
      `spl ${TEMPLATE_RELEASE}`,
    ],
  },
  {
    scenario: {
      name: 'a guest already running the template`s module is left alone and says so',
      files: {
        spl: TEMPLATE_RELEASE,
        zfs: TEMPLATE_RELEASE,
      },
      loaded: {
        spl: TEMPLATE_RELEASE,
        zfs: TEMPLATE_RELEASE,
      },
      modprobe: 'keep',
    },
    says: [
      ALREADY_RUNNING_WORDS,
      'nothing to load',
      `zfs ${TEMPLATE_RELEASE}`,
    ],
    status: 'zero',
    calls: [
      ...READS,
      'modprobe zfs',
    ],
    loaded: [
      `zfs ${TEMPLATE_RELEASE}`,
      `spl ${TEMPLATE_RELEASE}`,
    ],
  },
  {
    scenario: {
      name: 'a load that fails is refused with modprobe`s own words, not hidden',
      files: {
        spl: TEMPLATE_RELEASE,
        zfs: TEMPLATE_RELEASE,
      },
      modprobe: 'fail',
    },
    says: [
      REFUSAL_WORDS,
      'modprobe zfs could not load',
      'modprobe: FATAL: Module zfs not found',
      'loaded now: zfs none, spl none',
      `the file this template installs: ${MODULE_FILE} stating zfs ${TEMPLATE_RELEASE}`,
      `this recipe pins OpenZFS ${TEMPLATE_RELEASE}`,
    ],
    status: 'nonzero',
    calls: [
      ...READS,
      'modprobe zfs',
    ],
    loaded: [],
  },
  {
    scenario: {
      name: 'a load that fails without a word is refused with words of the step`s own',
      files: {
        spl: TEMPLATE_RELEASE,
        zfs: TEMPLATE_RELEASE,
      },
      modprobe: 'fail-quietly',
    },
    says: [
      REFUSAL_WORDS,
      'printed nothing and exited with a failure',
      'loaded now: zfs none, spl none',
    ],
    status: 'nonzero',
    calls: [
      ...READS,
      'modprobe zfs',
    ],
    loaded: [],
  },
  {
    scenario: {
      name: 'another zfs module already loaded is refused, and both versions and the file are named',
      files: {
        spl: TEMPLATE_RELEASE,
        zfs: TEMPLATE_RELEASE,
      },
      loaded: {
        spl: OTHER_RELEASE,
        zfs: OTHER_RELEASE,
      },
      modprobe: 'keep',
    },
    says: [
      REFUSAL_WORDS,
      'runs a module this template did not install',
      `loaded: zfs ${OTHER_RELEASE}, spl ${OTHER_RELEASE}`,
      `stating zfs ${TEMPLATE_RELEASE}`,
      `this recipe pins OpenZFS ${TEMPLATE_RELEASE}`,
      'reboot the guest',
      'modprobe --remove zfs',
    ],
    status: 'nonzero',
    calls: [
      ...READS,
      'modprobe zfs',
    ],
    loaded: [
      `zfs ${OTHER_RELEASE}`,
      `spl ${OTHER_RELEASE}`,
    ],
  },
  {
    scenario: {
      name: 'a loaded spl that publishes another version than its file is refused',
      files: {
        spl: TEMPLATE_RELEASE,
        zfs: TEMPLATE_RELEASE,
      },
      loaded: {
        spl: OTHER_RELEASE,
        zfs: TEMPLATE_RELEASE,
      },
      modprobe: 'keep',
    },
    says: [
      REFUSAL_WORDS,
      `loaded: zfs ${TEMPLATE_RELEASE}, spl ${OTHER_RELEASE}`,
      'runs a module this template did not install',
    ],
    status: 'nonzero',
    calls: [
      ...READS,
      'modprobe zfs',
    ],
    loaded: [
      `zfs ${TEMPLATE_RELEASE}`,
      `spl ${OTHER_RELEASE}`,
    ],
  },
];

//endregion The scenarios
