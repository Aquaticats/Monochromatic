// The built module step's scenarios for fresh guests, matching modules and removal refusals.
//
// What:  the states in which a guest starts with none of the built modules, already runs them, runs another build, or
//        refuses to give a held module up.

import { NO_PUBLISHED_VERSION, } from './fixture.the-module-step-check-run.ts';
import {
  ALREADY_RUNNING_WORDS,
  NOTHING_LOADED_WORDS,
  NOW_RUNNING_WORDS,
  OTHER_MODULE_WORDS,
  REFUSAL_WORDS,
} from './load-the-built-module-step.ts';
import {
  BUILT_VERSION,
  HELD_REFERENCES,
  OTHER_VERSION,
} from './the-built-module-step-check-stand-ins.ts';
import {
  BUILT_SPL,
  BUILT_ZFS,
  READS,
  type Expectation,
} from './the-built-module-step-check-expected-calls.ts';

//region The scenarios

/**
 The first group of states a built module step can meet, in the order the check holds them.
 */
export const LOADING_AND_REPLACING_SCENARIOS: readonly Expectation[] = [
  {
    scenario: {
      name: 'a fresh guest gets the built modules',
      built: {
        spl: BUILT_VERSION,
        zfs: BUILT_VERSION,
      },
    },
    says: [
      'check:',
      NOTHING_LOADED_WORDS,
      NOW_RUNNING_WORDS,
      `zfs ${BUILT_VERSION}`,
    ],
    status: 'zero',
    calls: [
      ...READS,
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
      name: 'a guest already running the built modules keeps them, and its pools',
      built: {
        spl: BUILT_VERSION,
        zfs: BUILT_VERSION,
      },
      loaded: {
        spl: BUILT_VERSION,
        zfs: BUILT_VERSION,
      },
      pools: ['zfsstep2-account',],
    },
    says: [
      ALREADY_RUNNING_WORDS,
      'nothing was removed and nothing was inserted',
      `stating ${BUILT_VERSION}`,
    ],
    status: 'zero',
    calls: [...READS,],
    loaded: [
      `zfs ${BUILT_VERSION}`,
      `spl ${BUILT_VERSION}`,
    ],
  },
  {
    scenario: {
      name: 'a guest running the distribution module gets the built one, zfs first out and zfs last in',
      built: {
        spl: BUILT_VERSION,
        zfs: BUILT_VERSION,
      },
      loaded: {
        spl: OTHER_VERSION,
        zfs: OTHER_VERSION,
      },
    },
    says: [
      OTHER_MODULE_WORDS,
      `removed zfs ${OTHER_VERSION}`,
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
      `spl ${BUILT_VERSION}`,
    ],
  },
  {
    scenario: {
      name: 'a module an imported pool holds is refused, and the pools and both versions are named',
      built: {
        spl: BUILT_VERSION,
        zfs: BUILT_VERSION,
      },
      loaded: {
        spl: OTHER_VERSION,
        zfs: OTHER_VERSION,
      },
      removals: { zfs: 'refuse', },
      refcounts: { zfs: HELD_REFERENCES, },
      pools: [
        'zfsstep2-account',
        'zfsstep4',
      ],
      mounts: ['zfsstep2-account/checkout',],
    },
    says: [
      REFUSAL_WORDS,
      `loaded: zfs ${OTHER_VERSION}`,
      `built: zfs ${BUILT_VERSION}`,
      'Module zfs is in use',
      `the kernel counts ${HELD_REFERENCES} references to module zfs`,
      'the kernel lists these ZFS datasets mounted: zfsstep2-account/checkout',
      'the kernel lists these pools imported: zfsstep2-account zfsstep4',
      'a mounted dataset is what holds module zfs',
      'zfs unmount <dataset>',
      `left running: zfs ${OTHER_VERSION}, spl ${OTHER_VERSION}`,
    ],
    status: 'nonzero',
    calls: [
      ...READS,
      `modprobe --remove zfs`,
    ],
    loaded: [
      `zfs ${OTHER_VERSION}`,
      `spl ${OTHER_VERSION}`,
    ],
  },
  {
    scenario: {
      name: 'a held module with no dataset mounted is refused, and the reading says what the counts were',
      built: {
        spl: BUILT_VERSION,
        zfs: BUILT_VERSION,
      },
      loaded: {
        spl: OTHER_VERSION,
        zfs: OTHER_VERSION,
      },
      removals: { zfs: 'refuse', },
      pools: ['zfsstep3',],
    },
    says: [
      REFUSAL_WORDS,
      'the kernel lists these ZFS datasets mounted:\n',
      'the kernel lists these pools imported: zfsstep3',
      'a mounted dataset is what holds module zfs',
      'at 0 with a pool imported and nothing mounted',
    ],
    status: 'nonzero',
    calls: [
      ...READS,
      `modprobe --remove zfs`,
    ],
    loaded: [
      `zfs ${OTHER_VERSION}`,
      `spl ${OTHER_VERSION}`,
    ],
  },
  {
    scenario: {
      name: 'a removal that exits zero and leaves the module loaded is refused, not passed over',
      built: {
        spl: BUILT_VERSION,
        zfs: BUILT_VERSION,
      },
      loaded: {
        spl: OTHER_VERSION,
        zfs: OTHER_VERSION,
      },
      removals: { zfs: 'keep', },
    },
    says: [
      REFUSAL_WORDS,
      'printed nothing, and module zfs is still loaded',
    ],
    status: 'nonzero',
    calls: [
      ...READS,
      `modprobe --remove zfs`,
    ],
    loaded: [
      `zfs ${OTHER_VERSION}`,
      `spl ${OTHER_VERSION}`,
    ],
  },
  {
    scenario: {
      name: 'a removal that fails without a word is refused with words of the step`s own',
      built: {
        spl: BUILT_VERSION,
        zfs: BUILT_VERSION,
      },
      loaded: {
        spl: OTHER_VERSION,
        zfs: OTHER_VERSION,
      },
      removals: { zfs: 'refuse-quietly', },
    },
    says: [
      REFUSAL_WORDS,
      'printed nothing, and module zfs is still loaded',
    ],
    status: 'nonzero',
    calls: [
      ...READS,
      `modprobe --remove zfs`,
    ],
    loaded: [
      `zfs ${OTHER_VERSION}`,
      `spl ${OTHER_VERSION}`,
    ],
  },
  {
    scenario: {
      name: 'a spl module that publishes no version is still the built one when zfs matches',
      built: {
        spl: '',
        zfs: BUILT_VERSION,
      },
      loaded: {
        spl: NO_PUBLISHED_VERSION,
        zfs: BUILT_VERSION,
      },
    },
    says: [
      ALREADY_RUNNING_WORDS,
      'nothing was removed and nothing was inserted',
    ],
    status: 'zero',
    calls: [...READS,],
    loaded: [
      `zfs ${BUILT_VERSION}`,
      'spl unknown',
    ],
  },
];

//endregion The scenarios
