// The template module step's scenarios for version mismatches and loads that leave nothing loaded.
//
// What:  the states in which a module comes up as another build, a file states no version or another release, modinfo
//        refuses, or modprobe exits zero and loads nothing.

import { NO_PUBLISHED_VERSION, } from './fixture.the-module-step-check-run.ts';
import {
  ALREADY_RUNNING_WORDS,
  REFUSAL_WORDS,
} from './load-the-template-module-step.ts';
import {
  MODULE_FILE,
  REBUILT_RELEASE,
  TEMPLATE_RELEASE,
  WRONG_VERSION,
} from './the-template-module-step-check-stand-ins.ts';
import {
  READS,
  type Expectation,
} from './the-template-module-step-check-expected-calls.ts';

//region The scenarios

/**
 The second group of states a template module step can meet, in the order the check holds them.
 */
export const REFUSING_SCENARIOS: readonly Expectation[] = [
  {
    scenario: {
      name: 'a module that comes up as another version than its file states is refused',
      files: {
        spl: TEMPLATE_RELEASE,
        zfs: TEMPLATE_RELEASE,
      },
      loadedVersions: { zfs: WRONG_VERSION, },
    },
    says: [
      REFUSAL_WORDS,
      `loaded: zfs ${WRONG_VERSION}, spl ${TEMPLATE_RELEASE}`,
      `stating zfs ${TEMPLATE_RELEASE}`,
      'runs a module this template did not install',
    ],
    status: 'nonzero',
    calls: [
      ...READS,
      'modprobe zfs',
    ],
    loaded: [
      `zfs ${WRONG_VERSION}`,
      `spl ${TEMPLATE_RELEASE}`,
    ],
  },
  {
    scenario: {
      name: 'a spl file that states no version is compared as a build that records none',
      files: {
        spl: '',
        zfs: TEMPLATE_RELEASE,
      },
      loaded: {
        spl: NO_PUBLISHED_VERSION,
        zfs: TEMPLATE_RELEASE,
      },
      modprobe: 'keep',
    },
    says: [
      ALREADY_RUNNING_WORDS,
      'nothing to load',
    ],
    status: 'zero',
    calls: [
      ...READS,
      'modprobe zfs',
    ],
    loaded: [
      `zfs ${TEMPLATE_RELEASE}`,
      'spl unknown',
    ],
  },
  {
    scenario: {
      name: 'a zfs file that states another release than this recipe pins is refused before anything is loaded',
      files: {
        spl: REBUILT_RELEASE,
        zfs: REBUILT_RELEASE,
      },
    },
    says: [
      REFUSAL_WORDS,
      `states zfs ${REBUILT_RELEASE} where this recipe pins`,
      `this recipe pins OpenZFS ${TEMPLATE_RELEASE}`,
      `the file: ${MODULE_FILE}`,
      'nothing was loaded here',
    ],
    status: 'nonzero',
    calls: [...READS,],
    loaded: [],
  },
  {
    scenario: {
      name: 'an spl file that states another release than this recipe pins is refused before anything is loaded',
      files: {
        spl: REBUILT_RELEASE,
        zfs: TEMPLATE_RELEASE,
      },
    },
    says: [
      REFUSAL_WORDS,
      `states spl ${REBUILT_RELEASE} where this recipe pins`,
      `this recipe pins OpenZFS ${TEMPLATE_RELEASE}`,
      'nothing was loaded here',
    ],
    status: 'nonzero',
    calls: [...READS,],
    loaded: [],
  },
  {
    scenario: {
      name: 'a modinfo that refuses to answer is refused in words, and nothing is loaded',
      files: {
        spl: TEMPLATE_RELEASE,
        zfs: TEMPLATE_RELEASE,
      },
      unreadable: 'zfs',
    },
    says: [
      REFUSAL_WORDS,
      'nothing here says which module this template installs',
      'modinfo: ERROR: could not read zfs',
      'nothing was loaded here',
    ],
    status: 'nonzero',
    calls: [
      'modinfo --field filename zfs',
      'modinfo --field version zfs',
    ],
    loaded: [],
  },
  {
    scenario: {
      name: 'a modprobe that exits zero and loads nothing is refused, not read as loaded',
      files: {
        spl: TEMPLATE_RELEASE,
        zfs: TEMPLATE_RELEASE,
      },
      modprobe: 'keep',
    },
    says: [
      REFUSAL_WORDS,
      'no zfs module is loaded',
      `the file this template installs: ${MODULE_FILE}`,
    ],
    status: 'nonzero',
    calls: [
      ...READS,
      'modprobe zfs',
    ],
    loaded: [],
  },
];

//endregion The scenarios
