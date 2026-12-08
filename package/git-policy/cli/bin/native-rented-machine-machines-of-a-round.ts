/**
 The machines of one round: the prefix a machine's own name carries, and the sentences a call prints about the machines of
 that prefix which stand, which a destroy ended, or which a create refuses to stand beside.

 A round names every machine it rents with a prefix of its own, two letters and a hyphen, and `mvm` writes the name after
 its own `mvm-` prefix (`package/mvm/cli/src/machines-of-round.ts`). One listing therefore holds every round's machines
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
 Whether one character of a machine's name is a letter, which is the only kind a round's prefix holds.

 The letters of the Latin alphabet are taken in both cases, because a person may name a machine `ZH-r1` and the rule the
 guide states is about letters, not about case. Text that is no character at all, which `String#charAt` answers with
 where the name is shorter than the place it was read from, is no letter.

 @param character - the character to judge, which is empty text where the name holds none at that place

 @returns whether that character is an ASCII letter

 @example
 ```ts
 isALetter({ character: 'j' }); // true
 isALetter({ character: '1' }); // false
 ```
 */
function isALetter({ character, }: { readonly character: string; },): boolean {
  if (character.length !== 1)
    return false;
  /**
   Whether the character stands in the lower-case range of the Latin alphabet.
   */
  const isLowerCaseLetter = (character >= 'a') && (character <= 'z');
  /**
   Whether the character stands in the upper-case range of the Latin alphabet.
   */
  const isUpperCaseLetter = (character >= 'A') && (character <= 'Z');
  return isLowerCaseLetter || isUpperCaseLetter;
}

/**
 The prefix one machine's name carries, which is the first three characters of that name.

 The prefix is read from the machine's own name rather than given as a word of the call, so the command lines the guide
 prints keep working: `native:rented:check -- jl-r1` names one machine, and that machine's own name says the round's
 prefix is `jl-`. Which machines a call may end follows from the same three characters.

 @param name - the machine the call names

 @returns the first three characters of that name: two letters and the hyphen after them

 @throws RentedMachineError when the name does not begin with two letters and a hyphen, which is thrown before anything
 reaches a provider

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
   Whether the name's first three characters are a round's prefix: two letters of the Latin alphabet and a hyphen.
   */
  const beginsWithAPrefix = (letters.length === PREFIX_LETTER_COUNT)
    && isALetter({ character: letters.charAt(0,), },)
    && isALetter({ character: letters.charAt(1,), },)
    && (end === PREFIX_END);
  if (!beginsWithAPrefix) {
    throw new RentedMachineError(
      `'${name}' does not begin with two letters and a hyphen, which is the prefix a round names every machine it rents with, so this call cannot tell which machines are the round's and reached no provider: name the machine as 'zh-r1' does.`,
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
  const deleteLines = names.map(function deleteLineOf(name: string,): string {
    return deleteRequestOf({
      name,
      removeWords,
    },);
  },)
    .join(', ',);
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
 The line a destroy ends with while a machine of the round's prefix still stands after its destroys.

 The sentence is the call's own answer to a listing it read after its destroys: it names the prefix, the count that is
 left, and the line that ends them, and it says nothing of the prefix being gone, which only a later listing may say.

 @param name - the machine this call was given, whose own destroy ends every machine of the prefix again

 @param prefix - the round's prefix, read from that machine's name

 @param standing - how many machines of the prefix the listing read after the destroys still held

 @param ended - how many machines of the prefix this call's own destroys ended

 @param removeWords - the words that select the machine's backend on an `mvm` command

 @returns the sentence the call ends with

 @example
 ```ts
 lineOfMachinesStillStanding({ name: 'jl-r1', prefix: 'jl-', standing: 1, ended: 2, removeWords: ['--backend', 'ovh'] });
 ```
 */
export function lineOfMachinesStillStanding({
  name,
  prefix,
  standing,
  ended,
  removeWords,
}: {
  readonly name: string;
  readonly prefix: string;
  readonly standing: number;
  readonly ended: number;
  readonly removeWords: readonly string[];
},): string {
  /**
   How the sentence names what is left, which follows how many machines stand.
   */
  const standingWord = (standing === 1) ? 'machine' : 'machines';
  /**
   The pronoun the sentence ends its own instruction with, which follows how many machines stand.
   */
  const pronoun = (standing === 1) ? 'it' : 'them';
  return `git-policy rented machine: the round's prefix '${prefix}' still holds ${String(standing,)} ${standingWord} after ${String(ended,)} ended, and each one bills by the second: end ${pronoun} with: ${deleteRequestOf({
    name,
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
