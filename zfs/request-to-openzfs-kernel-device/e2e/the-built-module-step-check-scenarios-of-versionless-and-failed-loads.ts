// The built module step's scenarios for versionless modules, missing files and failed inserts.
//
// What:  the states in which a module publishes no version, a built file is absent or unreadable, or an insert comes
//        up as another version.

import {
  NOTHING_LOADED_WORDS,
  NOW_RUNNING_WORDS,
  OTHER_MODULE_WORDS,
  REFUSAL_WORDS,
} from './load-the-built-module-step.ts';
import {
  BUILT_VERSION,
  OTHER_VERSION,
  WRONG_VERSION,
} from './the-built-module-step-check-stand-ins.ts';
import {
  BUILT_SPL,
  BUILT_ZFS,
  READS,
  type Expectation,
} from './the-built-module-step-check-expected-calls.ts';

//region The scenarios

/**
 The second group of states a built module step can meet, in the order the check holds them.
 */
export const VERSIONLESS_AND_FAILED_LOAD_SCENARIOS: readonly Expectation[] = [
  {
    scenario: {
      name: 'a versionless built spl still refuses a loaded spl that publishes another version',
      built: {
        spl: '',
        zfs: BUILT_VERSION,
      },
      loaded: {
        spl: OTHER_VERSION,
        zfs: BUILT_VERSION,
      },
    },
    says: [
      OTHER_MODULE_WORDS,
      `removed spl ${OTHER_VERSION}`,
      NOW_RUNNING_WORDS,
    ],
    status: 'zero',
    calls: [
      ...READS,
      `modprobe --remove zfs`,
      `modprobe --remove spl`,
      `insmod ${BUILT_SPL}`,
      `insmod ${BUILT_ZFS}`,
    ],
    loaded: [
      `zfs ${BUILT_VERSION}`,
      'spl unknown',
    ],
  },
  {
    scenario: {
      name: 'a guest holding spl alone gets both built modules',
      built: {
        spl: BUILT_VERSION,
        zfs: BUILT_VERSION,
      },
      loaded: { spl: OTHER_VERSION, },
    },
    says: [
      OTHER_MODULE_WORDS,
      `removed spl ${OTHER_VERSION}`,
      NOW_RUNNING_WORDS,
    ],
    status: 'zero',
    calls: [
      ...READS,
      `modprobe --remove spl`,
      `insmod ${BUILT_SPL}`,
      `insmod ${BUILT_ZFS}`,
    ],
    loaded: [
      `zfs ${BUILT_VERSION}`,
      `spl ${BUILT_VERSION}`,
    ],
  },
  {
    scenario: {
      name: 'a guest holding zfs alone gets spl and then zfs, because a module rests on what it links',
      built: {
        spl: BUILT_VERSION,
        zfs: BUILT_VERSION,
      },
      loaded: { zfs: OTHER_VERSION, },
    },
    says: [
      OTHER_MODULE_WORDS,
      `removed zfs ${OTHER_VERSION}`,
      NOW_RUNNING_WORDS,
    ],
    status: 'zero',
    calls: [
      ...READS,
      `modprobe --remove zfs`,
      `insmod ${BUILT_SPL}`,
      `insmod ${BUILT_ZFS}`,
    ],
    loaded: [
      `zfs ${BUILT_VERSION}`,
      `spl ${BUILT_VERSION}`,
    ],
  },
  {
    scenario: {
      name: 'a built module file that is not there is refused, and nothing is inserted',
      built: { spl: BUILT_VERSION, },
    },
    says: [
      REFUSAL_WORDS,
      'is not there',
      'make install',
    ],
    status: 'nonzero',
    calls: [],
    loaded: [],
  },
  {
    scenario: {
      name: 'a built zfs module that states no version is refused, because nothing could be compared',
      built: {
        spl: BUILT_VERSION,
        zfs: '',
      },
    },
    says: [
      REFUSAL_WORDS,
      'states no version',
    ],
    status: 'nonzero',
    calls: [`modinfo --field version ${BUILT_ZFS}`,],
    loaded: [],
  },
  {
    scenario: {
      name: 'a modinfo that refuses to answer is refused in words rather than by a bare status',
      built: {
        spl: BUILT_VERSION,
        zfs: BUILT_VERSION,
      },
      unreadable: 'zfs',
    },
    says: [
      REFUSAL_WORDS,
      'modinfo could not read a version',
      'could not read',
    ],
    status: 'nonzero',
    calls: [`modinfo --field version ${BUILT_ZFS}`,],
    loaded: [],
  },
  {
    scenario: {
      name: 'an insert that fails names the file and insmod`s own words, and says what is loaded',
      built: {
        spl: BUILT_VERSION,
        zfs: BUILT_VERSION,
      },
      inserts: { zfs: 'fail', },
    },
    says: [
      REFUSAL_WORDS,
      'Invalid module format',
      `left running: zfs none, spl ${BUILT_VERSION}`,
    ],
    status: 'nonzero',
    calls: [
      ...READS,
      `insmod ${BUILT_SPL}`,
      `insmod ${BUILT_ZFS}`,
    ],
    loaded: [`spl ${BUILT_VERSION}`,],
  },
  {
    scenario: {
      name: 'a module that comes up as another version than its file states is refused',
      built: {
        spl: BUILT_VERSION,
        zfs: BUILT_VERSION,
      },
      inserts: { zfs: 'other-version', },
    },
    says: [
      REFUSAL_WORDS,
      `reports ${WRONG_VERSION}`,
      `states ${BUILT_VERSION}`,
    ],
    status: 'nonzero',
    calls: [
      ...READS,
      `insmod ${BUILT_SPL}`,
      `insmod ${BUILT_ZFS}`,
    ],
    loaded: [
      `zfs ${WRONG_VERSION}`,
      `spl ${BUILT_VERSION}`,
    ],
  },
  {
    scenario: {
      name: 'zfs gone and spl held is refused, and the guest is said to be left with spl alone',
      built: {
        spl: BUILT_VERSION,
        zfs: BUILT_VERSION,
      },
      loaded: {
        spl: OTHER_VERSION,
        zfs: OTHER_VERSION,
      },
      removals: { spl: 'refuse', },
      pools: ['zfsstep3',],
    },
    says: [
      REFUSAL_WORDS,
      `removed zfs ${OTHER_VERSION}`,
      'module spl would not go',
      `left running: zfs none, spl ${OTHER_VERSION}`,
      'the kernel lists these pools imported: zfsstep3',
    ],
    status: 'nonzero',
    calls: [
      ...READS,
      `modprobe --remove zfs`,
      `modprobe --remove spl`,
    ],
    loaded: [`spl ${OTHER_VERSION}`,],
  },
];

//endregion The scenarios
