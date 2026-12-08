/**
 The machines of one round: the prefix a machine's own name carries, and the sentences a call prints about the machines of
 that prefix which stand, which a destroy ended, or which a create refuses to stand beside.

 A round names every machine it rents with a prefix of its own, two lowercase Latin letters and a hyphen, and `mvm` writes
 the name after its own `mvm-` prefix (`package/mvm/cli/src/machines-of-round.ts`). One listing therefore holds every round's machines
 side by side, and the first three characters of a machine's own name are what says whether a machine is the round's.
 This package's call reads them from the name its command line gave, so no source file names a round and every command
 line the guide prints keeps working (`doc/how-to-write-this-packages-code-and-tests.md`, "One round's check, clippy and
 tests run on a rented machine").

 Unapproved and non-final: the owner declares completion.
 */
import { deleteRequestOf, } from './native-rented-machine-interrupt-notice.ts';
import { RentedMachineError, } from './native-rented-machine-error.ts';

//region The prefix one machine's name carries

/**
 How many letters a round's prefix holds, which is the characters before its hyphen.
 */
const PREFIX_LETTER_COUNT = 2;

/**
 The character a round's prefix ends with.
 */
const PREFIX_END = '-';

/**
 Whether one character of a machine's name is a lowercase letter of the Latin alphabet, which is the only kind a round's
 prefix holds.

 A round's prefix is the round's own word in `mvm`'s listing, which prints the name it was given, so an uppercase prefix
 would take the machines of a name written in another case on a provider that keeps case in a name and matched nothing on
 one that folds it: a call refuses every case but lowercase rather than guess which of the two a backend does. Text that
 is no character at all, which `String#charAt` answers with where the name is shorter than the place it was read from, is
 no letter.

 @param character - the character to judge, which is empty text where the name holds none at that place

 @returns whether that character is a lowercase ASCII letter

 @example
 ```ts
 isALowerCaseLetter({ character: 'j' }); // true
 isALowerCaseLetter({ character: 'J' }); // false
 ```
 */
function isALowerCaseLetter({ character, }: { readonly character: string; },): boolean {
  if (character.length !== 1)
    return false;
  return (character >= 'a') && (character <= 'z');
}

/**
 The prefix one machine's name carries, which is the first three characters of that name.

 The prefix is read from the machine's own name rather than given as a word of the call, so the command lines the guide
 prints keep working: `native:rented:check -- jl-r1` names one machine, and that machine's own name says the round's
 prefix is `jl-`. Which machines a call may end follows from the same three characters.

 @param name - the machine the call names

 @returns the first three characters of that name: two lowercase Latin letters and the hyphen after them

 @throws RentedMachineError when the name does not begin with two lowercase Latin letters and a hyphen, which is thrown
 before anything reaches a provider

 @example
 ```ts
 prefixOfTheMachinesName({ name: 'jl-r1' }); // 'jl-'
 ```
 */
export function prefixOfTheMachinesName({ name, }: { readonly name: string; },): string {
  /**
   The two characters before the hyphen, which are the round's letters when the name is one of the round's.
   */
  const letters = name.slice(
    0,
    PREFIX_LETTER_COUNT,
  );
  /**
   The character after those letters, which is the hyphen of a round's prefix.
   */
  const end = name.charAt(PREFIX_LETTER_COUNT,);
  /**
   Whether the name's first three characters are a round's prefix: two lowercase letters of the Latin alphabet and a
   hyphen.
   */
  const beginsWithAPrefix = (letters.length === PREFIX_LETTER_COUNT)
    && isALowerCaseLetter({ character: letters.charAt(0,), },)
    && isALowerCaseLetter({ character: letters.charAt(1,), },)
    && (end === PREFIX_END);
  if (!beginsWithAPrefix) {
    throw new RentedMachineError(
      `'${name}' does not begin with two lowercase Latin letters and a hyphen, which is the prefix a round names every machine it rents with, so this call cannot tell which machines are the round's and reached no provider: name the machine as 'zh-r1' does.`,
    );
  }
  return `${letters}${PREFIX_END}`;
}

//endregion The prefix one machine's name carries

//region The sentences a call prints about the round's machines

/**
 Every machine one listing holds of the round's prefix that is not the machine a call names.

 A create asks whether a machine other than its own stands, because that is the machine a second machine of one round
 would bill beside, and its own machine listed is the reuse it does as before.

 @param names - the names the listing holds under the round's prefix

 @param name - the machine this call named

 @returns those names that are no name of this call, in the listing's own order

 @example
 ```ts
 machinesOfThePrefixOtherThan({ names: ['jl-r1', 'jl-r2'], name: 'jl-r1' }); // ['jl-r2']
 ```
 */
export function machinesOfThePrefixOtherThan({
  names,
  name,
}: {
  readonly names: readonly string[];
  readonly name: string;
},): readonly string[] {
  return names.filter(function isAnotherMachine(candidate: string,): boolean {
    return candidate !== name;
  },);
}

/**
 The command that ends each of these machines, spelled as a person types it.

 A sentence that tells a person to end machines gives every one of them its own command, because `mvm destroy` ends one
 name and reaches no other (`package/mvm/cli/src/backend/ovh/destroy-target.ts`): a reader who runs one of two commands
 leaves the other machine billing.

 @param names - the machines a sentence tells a person to end, in the listing's own order

 @param removeWords - the words that select the machine's backend on an `mvm` command

 @returns each machine's own command, separated by commas

 @example
 ```ts
 deleteLinesOf({ names: ['jl-r2', 'jl-r3'], removeWords: ['--backend', 'ovh'] });
 // 'mvm --backend ovh destroy jl-r2, mvm --backend ovh destroy jl-r3'
 ```
 */
function deleteLinesOf({
  names,
  removeWords,
}: {
  readonly names: readonly string[];
  readonly removeWords: readonly string[];
},): string {
  return names.map(function deleteLineOf(name: string,): string {
    return deleteRequestOf({
      name,
      removeWords,
    },);
  },)
    .join(', ',);
}

/**
 The refusal a create reads when a machine of the round's prefix already stands under another name.

 One round keeps one machine at a time, so a second machine beside a standing one is refused before a provider is asked
 for anything. A machine of the prefix is the round's, which is the rule the gate's `--prefix` relies on
 (`package/mvm/cli/src/machines-of-round.ts`), so the sentence names each machine it found and the line that ends it.

 @param names - every machine of the prefix the listing held, in the listing's own order

 @param prefix - the round's prefix, read from this call's machine's name

 @param removeWords - the words that select the machine's backend on an `mvm` command

 @returns the sentence the refusal throws

 @example
 ```ts
 refusalOfAMachineOfThePrefixStanding({ names: ['jl-r3'], prefix: 'jl-', removeWords: ['--backend', 'ovh'] });
 ```
 */
export function refusalOfAMachineOfThePrefixStanding({
  names,
  prefix,
  removeWords,
}: {
  readonly names: readonly string[];
  readonly prefix: string;
  readonly removeWords: readonly string[];
},): string {
  /**
   Every standing machine's name as a person reads it, quoted and separated by commas.
   */
  const standing = names.map(function quoted(name: string,): string {
    return `'${name}'`;
  },)
    .join(', ',);
  /**
   The line that ends each standing machine, which `mvm destroy` gives one per machine name.
   */
  const deleteLines = deleteLinesOf({
    names,
    removeWords,
  },);
  /**
   The pronoun the sentence ends its own instruction with, which follows how many machines stand.
   */
  const pronoun = (names.length === 1) ? 'it' : 'them';
  return `the round's prefix '${prefix}' already holds ${standing}, and one round keeps one machine at a time, so this call made no machine: end ${pronoun} with: ${deleteLines}, and run this call again`;
}

/**
 The line a destroy prints before it ends one machine of the round's prefix.

 @param name - the machine about to be destroyed

 @param prefix - the round's prefix, read from this call's machine's name

 @returns the line a person reads as the destruction starts

 @example
 ```ts
 lineOfEndingAMachine({ name: 'jl-r3', prefix: 'jl-' });
 ```
 */
export function lineOfEndingAMachine({
  name,
  prefix,
}: {
  readonly name: string;
  readonly prefix: string;
},): string {
  return `git-policy rented machine: ending '${name}', which the prefix '${prefix}' holds`;
}

/**
 The line a destroy prints while a machine of the round's prefix still stands after its destroys.

 The sentence is the call's own answer to a listing it read after its destroys: it names the prefix, how many machines are
 left, and the command that ends each of them, one command per machine, and it says nothing of the prefix being gone,
 which only a listing that named none may say.

 @param prefix - the round's prefix, read from this call's machine's name

 @param standing - the names the listing read after the destroys still held, in the listing's own order

 @param ended - how many machines of the prefix this call's own destroy steps ended

 @param removeWords - the words that select the machine's backend on an `mvm` command

 @returns the sentence the call ends with

 @example
 ```ts
 lineOfMachinesStillStanding({ prefix: 'jl-', standing: ['jl-r2'], ended: 2, removeWords: ['--backend', 'ovh'] });
 ```
 */
export function lineOfMachinesStillStanding({
  prefix,
  standing,
  ended,
  removeWords,
}: {
  readonly prefix: string;
  readonly standing: readonly string[];
  readonly ended: number;
  readonly removeWords: readonly string[];
},): string {
  /**
   How many machines the listing read after the destroys still held.
   */
  const count = standing.length;
  /**
   How the sentence names what is left, which follows how many machines stand.
   */
  const standingWord = (count === 1) ? 'machine' : 'machines';
  /**
   The pronoun the sentence ends its own instruction with, which follows how many machines stand.
   */
  const pronoun = (count === 1) ? 'it' : 'them';
  return `git-policy rented machine: the round's prefix '${prefix}' still holds ${String(count,)} ${standingWord} after ${String(ended,)} ended, and each one bills by the second: end ${pronoun} with: ${deleteLinesOf({
    names: standing,
    removeWords,
  },)}`;
}

/**
 The line a destroy prints when one machine's own destroy step failed.

 The call goes on to the names after the one that failed, because a name later in the listing stands as much as the one
 that failed and a stop would leave both, so the failure is said where it happened and the call's end status says the
 call did not do what it was asked. The reason is whatever the step's own error said, which names the recipe or the
 provider and never a value a person has to look up.

 @param name - the machine whose destroy step failed

 @param prefix - the round's prefix, read from this call's machine's name

 @param reason - what the failed step said, as its own error carried it

 @param removeWords - the words that select the machine's backend on an `mvm` command

 @returns the line a person reads about one machine that did not end

 @example
 ```ts
 lineOfAMachineThatFailedToEnd({ name: 'jl-r2', prefix: 'jl-', reason: "the guest recipe's destroy step exited 1", removeWords: ['--backend', 'ovh'] });
 ```
 */
export function lineOfAMachineThatFailedToEnd({
  name,
  prefix,
  reason,
  removeWords,
}: {
  readonly name: string;
  readonly prefix: string;
  readonly reason: string;
  readonly removeWords: readonly string[];
},): string {
  return `git-policy rented machine: ending '${name}', which the prefix '${prefix}' holds, failed and said: ${reason}; this call goes on to the names after it and ends nonzero, so end it with: ${deleteLinesOf({
    names: [name,],
    removeWords,
  },)}`;
}

/**
 The line a destroy prints when one or more of its own destroy steps failed.

 The call ends nonzero because a step it ran did not do what it was asked, and a machine such a step failed on may still
 stand, so the line names every machine whose step failed and the command that ends it. Each failed step's own line, said
 where it failed, carries the reason that step gave.

 @param prefix - the round's prefix, read from this call's machine's name

 @param names - the machines whose destroy steps failed, in the listing's own order

 @param removeWords - the words that select the machine's backend on an `mvm` command

 @returns the line that names the machines a failed step left

 @example
 ```ts
 lineOfStepsThatFailed({ prefix: 'jl-', names: ['jl-r2'], removeWords: ['--backend', 'ovh'] });
 ```
 */
export function lineOfStepsThatFailed({
  prefix,
  names,
  removeWords,
}: {
  readonly prefix: string;
  readonly names: readonly string[];
  readonly removeWords: readonly string[];
},): string {
  /**
   How many destroy steps failed.
   */
  const count = names.length;
  /**
   How the line names the steps that failed, which follows how many there were.
   */
  const stepWord = (count === 1) ? 'destroy step' : 'destroy steps';
  /**
   The pronoun the line ends its own instruction with, which follows how many machines it names.
   */
  const pronoun = (count === 1) ? 'it' : 'them';
  return `git-policy rented machine: ${String(count,)} ${stepWord} of the prefix '${prefix}' failed, so this call ends nonzero: end ${pronoun} with: ${deleteLinesOf({
    names,
    removeWords,
  },)}`;
}

/**
 The last line a destroy prints, which it may print only after a listing named no machine of the round's prefix.

 @param prefix - the round's prefix, read from this call's machine's name

 @param ended - how many machines of the prefix this call's own destroys ended

 @returns the line that ends a destroy whose second listing named none

 @example
 ```ts
 lineOfNothingOfThePrefixLeft({ prefix: 'jl-', ended: 1 });
 ```
 */
export function lineOfNothingOfThePrefixLeft({
  prefix,
  ended,
}: {
  readonly prefix: string;
  readonly ended: number;
},): string {
  return `git-policy rented machine: nothing of the prefix '${prefix}' is left standing: ${String(ended,)} ended, and the listing read again named none`;
}

//endregion The sentences a call prints about the round's machines
