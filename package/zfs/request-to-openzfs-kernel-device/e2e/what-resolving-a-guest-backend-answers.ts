// What resolving a run's own word and environment answers for a guest backend.
//
// What:  holds that a run naming nothing is refused with both ways of naming a backend, that the word wins over the
//        variable, that an empty word or variable falls through, and that a word naming nothing is refused by name.

import {
  GUEST_BACKENDS,
  GUEST_BACKEND_ENV_VAR,
  isGuestBackendKind,
  resolveGuestBackend,
} from './guest-backend.ts';
import { hold, } from './the-claims-the-guest-backend-check-holds.ts';

//region Resolution

/**
 The words a run can give that name nothing this recipe drives: one `mvm` knows and this recipe does not, and one no
 backend has.
 */
const UNKNOWN_WORDS: readonly string[] = [
  'hetzner',
  'kvm',
];

/**
 What resolving one run said, or empty text when it answered a backend instead of refusing.

 @param run - the word a run gave `--backend` and the environment it runs with

 @returns the refusal's own words, or empty text when the resolver answered

 @example
 ```ts
 refusalOf({ env: {} }); // "no backend named: the guest recipe drives ..."
 ```
 */
function refusalOf(run: {
  readonly raw?: string;
  readonly env: Readonly<NodeJS.ProcessEnv>;
},): string {
  try {
    resolveGuestBackend(run,);
  }
  catch (caught) {
    return String(caught,);
  }
  return '';
}

/**
 Hold what resolving a backend from a run's own word and its environment answers.

 @example
 ```ts
 holdWhatResolvingAGuestBackendAnswers();
 ```
 */
export function holdWhatResolvingAGuestBackendAnswers(): void {
  hold({
    claim: 'a run that says nothing is refused, as every mvm command that names no backend is',
    holds: refusalOf({ env: {}, },)
      .includes('no backend named',),
  },);
  hold({
    claim: 'the refusal names both ways of naming a backend',
    holds: refusalOf({ env: {}, },)
      .includes(GUEST_BACKEND_ENV_VAR,)
      && refusalOf({ env: {}, },)
        .includes('--backend',),
  },);
  hold({
    claim: 'the refusal names every backend this recipe drives',
    holds: Object.keys(GUEST_BACKENDS,)
      .every(function isNamedInTheRefusal(kind: string,): boolean {
        return refusalOf({ env: {}, },)
          .includes(kind,);
      },),
  },);
  hold({
    claim: `a run with ${GUEST_BACKEND_ENV_VAR}=ovh gets ovh`,
    holds: resolveGuestBackend({ env: { [GUEST_BACKEND_ENV_VAR]: 'ovh', }, },)
      .kind
      === 'ovh',
  },);
  hold({
    claim: 'a run\'s own --backend word wins over the variable',
    holds: resolveGuestBackend({
      raw: 'libvirt',
      env: { [GUEST_BACKEND_ENV_VAR]: 'ovh', },
    },)
      .kind
      === 'libvirt',
  },);
  hold({
    claim: 'an empty --backend word falls through to the variable',
    holds: resolveGuestBackend({
      raw: '',
      env: { [GUEST_BACKEND_ENV_VAR]: 'ovh', },
    },)
      .kind
      === 'ovh',
  },);
  hold({
    claim: 'an empty variable names no backend either, and is refused',
    holds: refusalOf({ env: { [GUEST_BACKEND_ENV_VAR]: '', }, },)
      .includes('no backend named',),
  },);
  for (const word of UNKNOWN_WORDS) {
    /**
     What the refusal said, so the claim rests on the words a person reads.
     */
    let said = '';
    try {
      resolveGuestBackend({
        raw: word,
        env: {},
      },);
    }
    catch (caught) {
      said = String(caught,);
    }
    hold({
      claim: `'${word}' is refused rather than silently filled in`,
      holds: said.includes(`unknown backend '${word}'`,),
    },);
    hold({
      claim: `the refusal of '${word}' names every backend this recipe drives`,
      holds: Object.keys(GUEST_BACKENDS,)
        .every(function isNamedInTheRefusal(kind: string,): boolean {
          return said.includes(kind,);
        },),
    },);
  }
  hold({
    claim: 'every kind the registry answers for is a kind this recipe drives',
    holds: Object.keys(GUEST_BACKENDS,)
      .every(function isAKindThisRecipeDrives(kind: string,): boolean {
        return isGuestBackendKind(kind,);
      },),
  },);
  hold({
    claim: 'a word that is not a kind is no kind',
    holds: !isGuestBackendKind('libvirt-2',),
  },);
}

//endregion Resolution
