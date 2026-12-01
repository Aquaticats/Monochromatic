/**
 What one command line of a rented gate asks for: its step, the machine's name, the machine's size and the checks'
 deadline.

 A machine's name begins with the round's own prefix and no round has used it before: a released branch frees its label,
 and a machine of that name would then be adopted by the next round and destroyed with it. So a name outside the prefix is
 refused here, before anything reaches a provider, rather than at a create that would make a machine this round does not
 own.

 The size is a word the provider's catalogue names (`mise exec -- mvm --backend ovh sizes` prints them), and `mvm` reads
 it out of `MVM_OVH_FLAVOR` for the create this call makes. A call that names none takes the provider's own order.

 Unapproved and non-final: the owner declares completion.

 @module
 */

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
 The flag that names the backend on this script's own command line, where `mvm` reads it too.
 */
const BACKEND_WORD = '--backend';

/**
 The flag that names the machine's size.
 */
const FLAVOR_WORD = '--flavor';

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
 The first word of every machine a round of this work makes, which the brief that starts the round gives.

 A standing machine is matched to its round by this word: a name outside it belongs to another round, and a round that
 made one would be billed for a machine it may not destroy.
 */
export const RENTED_GATE_NAME_PREFIX = 'xb-';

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
 What is wrong with one machine name, or nothing when it is this round's to make.

 @param name - the name the command line gave

 @param prefix - the round's own prefix, which a name outside it refuses

 @returns the sentence a refusal prints, absent for a name this round may make

 @example
 ```ts
 gateNameProblem({ name: 'xb-r1', prefix: 'xb-' }); // undefined
 ```
 */
export function gateNameProblem({
  name,
  prefix,
}: {
  readonly name: string;
  readonly prefix: string;
}): string | undefined {
  if (name.startsWith(prefix,))
    return undefined;
  return `'${name}' does not begin with this round's prefix '${prefix}', so it is no machine of this round: a standing machine is matched to its round by that prefix, and a name outside it belongs to another round.`;
}

/**
 The value of one flag, taken out of the words it stands in.

 @param words - the words after the step, which the value is removed from

 @param flag - the flag's own word

 @returns the flag's value, absent when the line gave none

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
},): string | undefined {
  /**
   Where the flag stands, which is no place at all when this line gave none.
   */
  const at = words.indexOf(flag,);
  if (at === (-1))
    return undefined;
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
  return value;
}

/**
 Read one command line into the step, the machine's name, its size and the checks' deadline.

 @param argv - the words after the script's path, as `process.argv.slice(2)` gives them

 @param prefix - the round's own prefix, which a name outside it refuses

 @returns the step, the name, the size and the deadline

 @throws RentedMachineError when the step is unknown, a flag has no value, a word follows the machine's name, the name is
   outside the round's prefix, or the deadline is not a whole number of seconds

 @example
 ```ts
 rentedGateOptionsOf({ argv: ['gate', '--backend', 'ovh', '--flavor', 'c3-16-flex', 'xb-r1'], prefix: 'xb-' });
 ```
 */
export function rentedGateOptionsOf({
  argv,
  prefix = RENTED_GATE_NAME_PREFIX,
}: {
  readonly argv: readonly string[];
  readonly prefix?: string;
},): RentedGateOptions {
  /**
   The step the line names first, which is no step at all for an empty command line.
   */
  const step = argv[0] ?? '';
  if (!RENTED_GATE_STEPS.includes(step,)) {
    throw new RentedMachineError(
      `'${step}' is no step: a rented gate runs ${RENTED_GATE_STEPS.join(', ',)}, and the machine's name follows it`,
    );
  }
  /**
   Every word after the step, from which each flag and its value are taken.
   */
  const words = [...argv.slice(1,),];
  // The backend's value stays in the words, because the backend reader takes it from there and a name beginning with `-`
  // is refused below rather than read as the machine.
  const flavor = takeFlagValue({
    words,
    flag: FLAVOR_WORD,
  },);
  const deadlineText = takeFlagValue({
    words,
    flag: CHECKS_DEADLINE_WORD,
  },);
  // The backend's own flag and its value are taken out of the positionals without being read: `bin/mvm-guest-backend.ts`
  // reads them from the whole command line, which includes the step word this reader does not see.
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
   The machine this call names, which is the first positional left.
   */
  const [name = '', ...rest] = words;
  if (name.length === 0)
    throw new RentedMachineError(`no machine named: give the machine after the step, as 'native:rented:gate -- ${step} <machine>' does`);
  if (rest.length > 0)
    throw new RentedMachineError(`${step} takes one machine and no words after it, and this call gave ${rest.map(function quoted(word: string,): string {
      return `'${word}'`;
    },)
      .join(', ',)}`);
  /**
   What is wrong with the name, which a prefix refusal prints rather than reaching a provider.
   */
  const nameProblem = gateNameProblem({
    name,
    prefix,
  },);
  if (nameProblem !== undefined)
    throw new RentedMachineError(nameProblem);
  if ((deadlineText !== undefined) && !/^[1-9][0-9]*$/.test(deadlineText,))
    throw new RentedMachineError(`${CHECKS_DEADLINE_WORD} takes a whole number of seconds, and this call gave '${deadlineText}'`);
  return {
    step,
    name,
    ...(flavor && { flavor }),
    checksDeadlineSeconds: deadlineText === undefined
      ? DEFAULT_CHECKS_DEADLINE_SECONDS
      : Number(deadlineText,),
  };
}
