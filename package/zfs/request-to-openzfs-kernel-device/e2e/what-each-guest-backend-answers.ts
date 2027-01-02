// The four facts every guest step reads, as each backend answers them.
//
// What:  holds that every backend names itself on `mvm`'s command line, answers the guest hostname, starts a root
//        command with the words it needs, pushes a file where its guest reads it, reads a pushed file back at its
//        pushed folder, and says whether it can power-cycle its guest and make its pushed folder.

import {
  GUEST_BACKENDS,
  type GuestBackendKind,
  isGuestBackendKind,
} from './guest-backend.ts';
import { hold, } from './the-claims-the-guest-backend-check-holds.ts';

//region What each backend answers

/**
 The four facts every guest step reads, as one backend answers them.
 */
type ExpectedFacts = {
  /**
   The hostname a guest `mvm` made under `guest-a` answers on.
   */
  readonly hostname: string;
  /**
   The words a guest command that must run as root is started with.
   */
  readonly rootWords: readonly string[];
  /**
   The path `mvm push` is given for the file `a.tar.gz`.
   */
  readonly pushDestination: string;
  /**
   The folder inside the guest every pushed file lands in.
   */
  readonly pushedFolder: string;
  /**
   Whether the backend lets a step reboot its guest or cut its power.
   */
  readonly powerCycles: boolean;
  /**
   Whether a guest step makes the folder its pushes land in.
   */
  readonly makesTheFolder: boolean;
  /**
   The words that ask a run-commit to start again when its machine is taken away.
   */
  readonly againWhenTakenAwayWords: readonly string[];
};

/**
 The four facts every guest step reads, as each backend answers them.
 */
const EXPECTED_FACTS: Readonly<Record<GuestBackendKind, ExpectedFacts>> = {
  beam: {
    hostname: 'mvm-guest-a',
    rootWords: [],
    pushDestination: '/mnt/shared/a.tar.gz',
    pushedFolder: '/mnt/shared',
    powerCycles: false,
    makesTheFolder: true,
    againWhenTakenAwayWords: [
      '--again-when-taken-away',
    ],
  },
  gcloud: {
    hostname: 'mvm-guest-a',
    rootWords: [
      'sudo',
      '--non-interactive',
      '--',
    ],
    pushDestination: '/mnt/shared/a.tar.gz',
    pushedFolder: '/mnt/shared',
    powerCycles: false,
    makesTheFolder: true,
    againWhenTakenAwayWords: [
      '--again-when-taken-away',
    ],
  },
  'auto': {
    hostname: 'mvm-guest-a',
    rootWords: [
      'sudo',
      '--non-interactive',
      '--',
    ],
    pushDestination: '/mnt/shared/a.tar.gz',
    pushedFolder: '/mnt/shared',
    powerCycles: false,
    makesTheFolder: true,
    againWhenTakenAwayWords: [
      '--again-when-taken-away',
    ],
  },
  libvirt: {
    hostname: 'guest-a',
    rootWords: [],
    pushDestination: '/shared/a.tar.gz',
    pushedFolder: '/mnt/shared',
    powerCycles: true,
    makesTheFolder: false,
    againWhenTakenAwayWords: [],
  },
  ovh: {
    hostname: 'mvm-guest-a',
    rootWords: [
      'sudo',
      '--non-interactive',
      '--',
    ],
    pushDestination: '/mnt/shared/a.tar.gz',
    pushedFolder: '/mnt/shared',
    powerCycles: false,
    makesTheFolder: true,
    againWhenTakenAwayWords: [],
  },
};

/**
 Hold that each backend answers the four facts every guest step reads.

 @throws Error naming a kind the expected facts hold that the recipe does not drive

 @example
 ```ts
 holdWhatEachGuestBackendAnswers();
 ```
 */
export function holdWhatEachGuestBackendAnswers(): void {
  for (const [kind, expected,] of Object.entries(EXPECTED_FACTS,)) {
    if (!isGuestBackendKind(kind,))
      throw new Error(`the expected facts name a backend kind this recipe does not drive: ${kind}`,);
    /**
     The backend under test.
     */
    const backend = GUEST_BACKENDS[kind];
    /**
     The words the expected root command starts with, or `nothing` when it has none.
     */
    const rootWordsText = expected.rootWords
      .join(' ',)
      || 'nothing';
    hold({
      claim: `${kind} names itself on mvm's command line`,
      holds: JSON.stringify(backend.mvmArgumentWords,) === JSON.stringify([
        '--backend',
        kind,
      ],),
    },);
    hold({
      claim: `${kind} answers the guest hostname`,
      holds: backend.hostnameOf('guest-a',) === expected.hostname,
    },);
    hold({
      claim: `${kind} starts a root command with ${rootWordsText}`,
      holds: JSON.stringify(backend.rootWords,) === JSON.stringify(expected.rootWords,),
    },);
    hold({
      claim: `${kind} pushes a file to ${expected.pushDestination}`,
      holds: backend.pushDestinationOf('a.tar.gz',) === expected.pushDestination,
    },);
    hold({
      claim: `${kind} reads a pushed file back at ${expected.pushedFolder}`,
      holds: backend.pushedFolder === expected.pushedFolder,
    },);
    hold({
      claim: `${kind} ${expected.powerCycles ? 'can' : 'cannot'} power-cycle its guest`,
      holds: backend.powerCycles === expected.powerCycles,
    },);
    hold({
      claim: `${kind} ${expected.makesTheFolder ? 'makes' : 'does not make'} the folder its pushes land in`,
      holds: (backend.makesThePushedFolder !== undefined) === expected.makesTheFolder,
    },);
    /**
     The words that backend carries for starting again, or `none` when it carries none.
     */
    const againWordsText = backend.againWhenTakenAwayWords
      .join(' ',)
      || 'none';
    hold({
      claim: `${kind} carries the words that start a run-commit again when its machine is taken away: ${againWordsText}`,
      holds: JSON.stringify(backend.againWhenTakenAwayWords,) === JSON.stringify(expected.againWhenTakenAwayWords,),
    },);
  }
}

//endregion What each backend answers
