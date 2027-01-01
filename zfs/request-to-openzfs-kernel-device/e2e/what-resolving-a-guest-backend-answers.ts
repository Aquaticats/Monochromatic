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
async function refusalOf(run: {
  readonly raw?: string;
  readonly env: Readonly<NodeJS.ProcessEnv>;
},): Promise<string> {
  try {
    await resolveGuestBackend(run,);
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
export async function holdWhatResolvingAGuestBackendAnswers(): Promise<void> {
  hold({
    claim: 'a run that says nothing is refused, as every mvm command that names no backend is',
    holds: (await refusalOf({ env: {}, },))
      .includes('no backend named',),
  },);
  hold({
    claim: 'the refusal names both ways of naming a backend',
    holds: (await refusalOf({ env: {}, },))
      .includes(GUEST_BACKEND_ENV_VAR,)
      && (await refusalOf({ env: {}, },))
        .includes('--backend',),
  },);
  /**
   The refusal text for an empty environment, read once for the claim that it names every backend.
   */
  const emptyRefusal = await refusalOf({ env: {}, },);
  hold({
    claim: 'the refusal names every backend this recipe drives',
    holds: Object.keys(GUEST_BACKENDS,)
      .every(function isNamedInTheRefusal(kind: string,): boolean {
        return emptyRefusal.includes(kind,);
      },),
  },);
  hold({
    claim: `a run with ${GUEST_BACKEND_ENV_VAR}=ovh gets ovh`,
    holds: (await resolveGuestBackend({ env: { [GUEST_BACKEND_ENV_VAR]: 'ovh', }, },))
      .kind
      === 'ovh',
  },);
  hold({
    claim: 'a run\'s own --backend word wins over the variable',
    holds: (await resolveGuestBackend({
      raw: 'libvirt',
      env: { [GUEST_BACKEND_ENV_VAR]: 'ovh', },
    },))
      .kind
      === 'libvirt',
  },);
  hold({
    claim: 'an empty --backend word falls through to the variable',
    holds: (await resolveGuestBackend({
      raw: '',
      env: { [GUEST_BACKEND_ENV_VAR]: 'ovh', },
    },))
      .kind
      === 'ovh',
  },);
  hold({
    claim: 'an empty variable names no backend either, and is refused',
    holds: (await refusalOf({ env: { [GUEST_BACKEND_ENV_VAR]: '', }, },))
      .includes('no backend named',),
  },);
  /**
   Each unknown word’s refusal, collected before the claims so no await sits inside a loop.
   */
  const unknownRefusals = await Promise.all(UNKNOWN_WORDS.map(async function refusalFor(word: string,): Promise<{
    readonly word: string;
    readonly said: string
  }> {
    try {
      await resolveGuestBackend({
        raw: word,
        env: {},
      },);
      return {
        word,
        said: '',
      };
    }
    catch (caught) {
      return {
        word,
        said: String(caught,),
      };
    }
  },));
  for (const {
    word,
    said,
  } of unknownRefusals) {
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
}

//endregion Resolution
