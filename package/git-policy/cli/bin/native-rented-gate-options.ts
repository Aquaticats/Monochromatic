/**
 What one command line of a rented gate asks for: its step, the machine's name, the round's machine-name prefix, the
 machine's size and the checks' deadline.

 The prefix is a word of the call and no constant of any source file: every round names its own, so no round edits this
 package to run a gate. A machine's name begins with that prefix and no round has used it before: a released branch frees
 its label, and a machine of that name would then be adopted by the next round and destroyed with it. So a call that gives
 no prefix is refused with a sentence saying what to give, a word that is not the round's two lowercase Latin letters
 (with the hyphen after them if the call gives one) is refused, and a name outside the prefix it gave is refused, all
 before anything reaches a provider rather than at a create that would make a machine this round does not own.
 The word's own bound is read by `gatePrefixVerdict`: a longer word bounds no machine, because the destroy of a machine
 ends every machine whose name begins the round's two letters and the hyphen.

 The size is a word OVHcloud's catalogue names (`launcher exec -- mvm --backend ovh sizes` prints them), and `mvm` reads it
 out of `MVM_OVH_FLAVOR` for the create this call makes. A call that names none asks for the size its work needs: the
 catalogue flavor `c3-16-flex` on OVHcloud, `--vcpus 4 --memory 16` on Beam, Google Cloud and the virtual provider, and
 `--vcpus 8 --memory 16` on libvirt. `--flavor` is refused on a backend with no catalogue of named sizes before anything
 reaches a provider (`native-rented-gate-machine-size.ts`).

 The backend is named the way every guest task of this package names it, `--backend <beam|gcloud|libvirt|local-beam-gcloud|ovh>`
 or `MVM_BACKEND`, and through `local-beam-gcloud` the round's listing and destroy sweep every provider of the chain.

 Every answer here is its own shape rather than a nullish value: a flag the line did not give and a name this round may
 not make each say so, because this repository models absence without nullish unions.

 Unapproved and non-final: the owner declares completion.

 @module
 */

import { isALowerCaseLetter, } from './native-rented-machine-machines-of-a-round.ts';
import { RentedMachineError, } from './native-rented-machine-error.ts';

/**
 The steps one command line may name: a whole gate, the checks alone on a machine that stands, or the machine's removal.
 */
export const RENTED_GATE_STEPS: readonly string[] = [
  'gate',
  'checks',
  'destroy',
];

/**
 The step a call takes when it names none, which is the whole gate: a call with the round's prefix and machine is one
 command for one run, and the two shorter steps are named where a round asks for them.
 */
export const DEFAULT_RENTED_GATE_STEP = 'gate';

/**
 The flag that names the backend on this script's own command line, where `mvm` reads it too.
 */
const BACKEND_WORD = '--backend';

/**
 The flag that names the machine's size.
 */
const FLAVOR_WORD = '--flavor';

/**
 The flag that names the round's own machine-name prefix, which every gate call gives.

 The word is `mvm`'s own for a listing's prefix (`launcher exec -- mvm --backend ovh list --prefix <word>`), so a person reads
 one word for one thing on both command lines. It is judged before anything reaches a provider (`gatePrefixVerdict`).
 */
const PREFIX_WORD = '--prefix';

/**
 How many lowercase Latin letters a round's prefix holds, which is the whole of a `--prefix` word besides the hyphen
 `mvm` writes after them.
 */
const PREFIX_LETTER_COUNT = 2;

/**
 The character a round's prefix ends with in a machine's name, which a `--prefix` word may also carry.
 */
const PREFIX_END = '-';

/**
 The flag that names how long one TypeScript check may run, in seconds.
 */
const CHECKS_DEADLINE_WORD = '--checks-deadline-seconds';

/**
 Seconds one check is given when the caller names none, which is `native:ts-checks`'s own default
 (`bin/native-ts-checks.ts`, `defaultCheckDeadlineSeconds`).
 */
export const DEFAULT_CHECKS_DEADLINE_SECONDS = 900;

/**
 The character a decimal digit starts at, which is where every number this reader accepts begins its scan.
 */
const DIGIT_ZERO = '0';

/**
 The character a decimal digit ends at.
 */
const DIGIT_NINE = '9';

/**
 The first digit a whole number of seconds begins at, because a deadline of zero seconds is no deadline.
 */
const FIRST_COUNTING_DIGIT = '1';

/**
 What one command line asks for.
 */
export type RentedGateOptions = {
  /**
   The step: a whole gate, the checks alone, or the removal of the machine.
   */
  readonly step: string;
  /**
   The machine the call names, which every step reaches and no other.
   */
  readonly name: string;
  /**
   The size the machine is made at, absent when the provider's own order picks it.
   */
  readonly flavor?: string;
  /**
   Seconds one TypeScript check may run.
   */
  readonly checksDeadlineSeconds: number;
};

/**
 What a flag's own value came to: the value, or that the line gave none.
 */
type NamedValue = {
  /**
   Marks a flag the line gave, with its value.
   */
  readonly kind: 'named';
  /**
   The value the flag was given.
   */
  readonly value: string;
} | {
  /**
   Marks a flag the line did not give.
   */
  readonly kind: 'absent';
};

/**
 What one word of a call's command line came to: a word this call may use, or the sentence a refusal prints.
 */
type WordVerdict = {

  /**
   Marks a word this call may use.
   */
  readonly kind: 'allowed';
} | {
  /**
   Marks a word this call may not use.
   */
  readonly kind: 'refused';
  /**
   The sentence the refusal prints.
   */
  readonly problem: string;
};

/**
 Whether a word is a whole number of seconds greater than zero, which is what a deadline must be.

 The scan walks the word's own characters rather than matching a pattern: the word is short, has no structure to
 describe, and the digit run is all the answer needs.

 @param word - the candidate deadline

 @returns whether every character is a decimal digit and the first of them is not zero

 @example
 ```ts
 isWholeSeconds({ word: '900' }); // true
 isWholeSeconds({ word: '0' }); // false
 ```
 */
function isWholeSeconds({ word, }: { readonly word: string; },): boolean {
  /**
   The word's first character, which is what says whether the number counts at all.
   */
  const [first,] = word;
  if ((first === undefined) || (first < FIRST_COUNTING_DIGIT))
    return false;
  for (const character of word) {
    if ((character < DIGIT_ZERO) || (character > DIGIT_NINE))
      return false;
  }
  return true;
}

/**
 What is wrong with one machine name, or that it is this round's to make.

 @param name - the name the command line gave

 @param prefix - the round's own prefix, which a name outside it refuses

 @returns the verdict on that name

 @example
 ```ts
 gateNameVerdict({ name: 'sample-r1', prefix: 'sample' }); // { kind: 'allowed' }
 ```
 */
export function gateNameVerdict({
  name,
  prefix,
}: {
  readonly name: string;
  readonly prefix: string;
}): WordVerdict {
  if (name.startsWith(prefix,))
    return { kind: 'allowed', };
  return {
    kind: 'refused',
    problem: `'${name}' does not begin with this round's prefix '${prefix}', so it is no machine of this round: a standing machine is matched to its round by that prefix, and a name outside it belongs to another round.`,
  };
}

/**
 What is wrong with one `--prefix` word, or that it names the round's prefix.

 Every machine of a round begins the round's two lowercase Latin letters and the hyphen after them, and the destroy ends
 every machine of the prefix it reads out of the machine's own name. So a word longer than those two letters and the
 hyphen bounds nothing: `--prefix ab-r` names a bound of four characters, while the call still ends every machine of
 `ab-`, and a caller who believed the longer word left another machine of the round billing. A word that is not two
 lowercase Latin letters, with the hyphen after them if the call gives it, is therefore refused before anything reaches a
 provider.

 @param prefix - the word the command line gave

 @returns the verdict on that word

 @example
 ```ts
 gatePrefixVerdict({ prefix: 'ab' }); // { kind: 'allowed' }
 gatePrefixVerdict({ prefix: 'ab-' }); // { kind: 'allowed' }
 ```
 */
export function gatePrefixVerdict({ prefix, }: { readonly prefix: string; },): WordVerdict {
  /**
   The two characters before the hyphen, which are the round's letters when the word names a round's prefix.
   */
  const letters = prefix.slice(
    0,
    PREFIX_LETTER_COUNT,
  );
  /**
   The character after those letters, which is the hyphen of a round's prefix when the word carries it.
   */
  const afterLetters = prefix.charAt(PREFIX_LETTER_COUNT,);
  /**
   Whether the word is those two letters and nothing else.
   */
  const isTheLetters = prefix.length === PREFIX_LETTER_COUNT;
  /**
   Whether the word is those two letters and the hyphen after them and nothing else.
   */
  const isTheLettersAndTheHyphen = (prefix.length === (PREFIX_LETTER_COUNT + 1))
    && (afterLetters === PREFIX_END);
  /**
   Whether the word names a round's prefix: two lowercase Latin letters of the Latin alphabet, and the hyphen after them
   if the word gives one.
   */
  const namesARoundsPrefix = (isTheLetters || isTheLettersAndTheHyphen)
    && isALowerCaseLetter({ character: letters.charAt(0,), },)
    && isALowerCaseLetter({ character: letters.charAt(1,), },);
  if (namesARoundsPrefix)
    return { kind: 'allowed', };
  return {
    kind: 'refused',
    problem: `'${prefix}' is not two lowercase Latin letters, which is the whole of the prefix every machine of a round begins, with the hyphen after them if the call gives one; a longer word bounds nothing, because the destroy of a machine ends every machine whose name begins those two letters and the hyphen, so this call reached no provider: give the round's own two letters`,
  };
}

/**
 The value of one flag, taken out of the words it stands in.

 @param words - the words after the step, which the value is removed from

 @param flag - the flag's own word

 @returns the value the line gave, or that it gave none

 @throws RentedMachineError when the flag stands at the end of the line with no value after it

 @example
 ```ts
 const flavor = takeFlagValue({ words, flag: '--flavor' });
 ```
 */
function takeFlagValue({
  words,
  flag,
}: {
  readonly words: string[];
  readonly flag: string;
},): NamedValue {
  /**
   Where the flag stands, which is no place at all when this line gave none.
   */
  const at = words.indexOf(flag,);
  if (at === (-1))
    return { kind: 'absent', };
  /**
   The word after the flag, which is its value.
   */
  const value = words[at + 1];
  if (value === undefined)
    throw new RentedMachineError(`${flag} needs a value after it`);
  words.splice(
    at,
    2,
  );
  return {
    kind: 'named',
    value,
  };
}

/**
 Read one command line into the step, the machine's name, the prefix the call gave, its size and the checks' deadline.

 @param argv - the words after the script's path, as `process.argv.slice(2)` gives them

 @returns the step, the name, the size and the deadline

 @throws RentedMachineError when the step is unknown, a flag has no value, no prefix was given, the prefix is not the
   round's two lowercase Latin letters with the hyphen after them if it gives one, a word follows the machine's name, the
   name is outside the prefix the call gave, or the deadline is not a whole number of seconds

 @example
 ```ts
 // The sample names and the sample prefix word are refused on purpose (`native-rented-machine.unit.test.ts` reads every
 // page of this package), so a pasted example reaches no provider.
 rentedGateOptionsOf({ argv: ['gate', '--backend', 'ovh', '--prefix', 'sample', '--flavor', 'c3-16-flex', 'sample-r1'] });
 ```
 */
export function rentedGateOptionsOf({ argv }: { readonly argv: readonly string[]; },): RentedGateOptions {
  /**
   Every word of the line, from which each flag and its value are taken first: a flag may stand before or after the step,
   because a person typing one command writes the size where they think of it.
   */
  const words = [...argv,];
  /**
   The prefix this call gives, absent when it gives none.
   */
  const prefix = takeFlagValue({
    words,
    flag: PREFIX_WORD,
  },);
  /**
   The size this call names, absent when it names none.
   */
  const flavor = takeFlagValue({
    words,
    flag: FLAVOR_WORD,
  },);
  /**
   The checks' deadline as the line spelled it, absent when the call named none.
   */
  const deadline = takeFlagValue({
    words,
    flag: CHECKS_DEADLINE_WORD,
  },);
  // A second prefix is refused rather than left as a word after the machine's name: which of two prefixes decides the
  // machine a call may make is not something this reader guesses.
  if (words.includes(PREFIX_WORD,))
    throw new RentedMachineError(`${PREFIX_WORD} was given twice, and one call names one prefix`);
  // The backend's own flag and its value are taken out of the positionals without being read: `bin/mvm-guest-backend.ts`
  // reads them from the whole command line, which includes the step word this reader does not see.
  /**
   Where the backend flag stands in the words left, which is no place at all when the call named none.
   */
  const backendAt = words.indexOf(BACKEND_WORD,);
  if (backendAt !== (-1)) {
    if (words[backendAt + 1] === undefined)
      throw new RentedMachineError(`${BACKEND_WORD} needs a value after it`);
    words.splice(
      backendAt,
      2,
    );
  }
  /**
   The first word left, which names a step when it is one and otherwise names the machine of a whole gate.
   */
  const [firstWord = '', ...afterFirst] = words;
  /**
   Whether that word names a step rather than a machine.
   */
  const namesAStep = RENTED_GATE_STEPS.includes(firstWord,);
  /**
   The step this call runs.
   */
  const step = namesAStep ? firstWord : DEFAULT_RENTED_GATE_STEP;
  /**
   The machine this call names, which is the first word left after the step when the line named one.
   */
  const [name = '', ...rest] = namesAStep ? afterFirst : words;
  /**
   What every refusal of a call that gives no usable prefix says, which is the one word the call owes and what happens
   without it.
   */
  const prefixAdvice = `give the round's own prefix with '${PREFIX_WORD} <the round's two letters>', as 'native:rented:gate -- ${PREFIX_WORD} <the round's two letters> [${RENTED_GATE_STEPS.join('|')}] <machine>' does, because a standing machine is matched to its round by the two lowercase Latin letters its name begins and the hyphen after them, and a name outside it belongs to another round`;
  // A call that names no prefix is answered before the machine is read, so no name is judged against a prefix this call
  // never gave.
  if (prefix.kind === 'absent')
    throw new RentedMachineError(`no machine-name prefix given: ${prefixAdvice}`);
  /**
   The prefix this call gave, which is empty text when the call wrote `--prefix ''`.
   */
  const givenPrefix = prefix.value;
  if (givenPrefix.length === 0)
    throw new RentedMachineError(`the machine-name prefix this call gave is empty text: ${prefixAdvice}`);
  /**
   The verdict on the prefix word, which a refusal prints rather than reaching a provider: a word longer than the round's
   two letters and the hyphen bounds no machine, because the destroy ends every machine whose name begins those three
   characters.
   */
  const prefixVerdict = gatePrefixVerdict({ prefix: givenPrefix, },);
  if (prefixVerdict.kind === 'refused')
    throw new RentedMachineError(prefixVerdict.problem,);
  if (name.length === 0)
    throw new RentedMachineError(`no machine named: give the machine after the step, as 'native:rented:gate -- ${PREFIX_WORD} <the round's two letters> [${RENTED_GATE_STEPS.join('|')}] <machine>' does`);
  if (rest.length > 0)
    throw new RentedMachineError(`${step} takes one machine and no words after it, and this call gave ${rest.map(function quoted(word: string,): string {
      return `'${word}'`;
    },)
      .join(', ',)}`);
  /**
   The verdict on the name, which a refusal prints rather than reaching a provider.
   */
  const verdict = gateNameVerdict({
    name,
    prefix: givenPrefix,
  },);
  if (verdict.kind === 'refused')
    throw new RentedMachineError(verdict.problem,);
  if ((deadline.kind === 'named') && (!isWholeSeconds({ word: deadline.value, })))
    throw new RentedMachineError(`${CHECKS_DEADLINE_WORD} takes a whole number of seconds, and this call gave '${deadline.value}'`);
  return {
    step,
    name,
    ...(flavor.kind === 'named' ? { flavor: flavor.value, } : {}),
    checksDeadlineSeconds: deadline.kind === 'named'
      ? Number(deadline.value,)
      : DEFAULT_CHECKS_DEADLINE_SECONDS,
  };
}
