/**
 The lines the command `list-rented-machines-by-prefix-against-running-rounds` prints: the listing's own line, the line of a
 listing or a read that failed, the rounds going, the prefixes they name, and the prefixes that stand while no running round
 names them.

 A line carries a count, the two letters of a prefix and a round's own name, and never a machine's name, address, identifier,
 project, account or key.

 @module
 */

import type {
  PrefixCount,
  StandingMachines,
} from './machines-standing-by-prefix.ts';

//region Constants

/**
 What a line says when it counts nothing.
 */
const NO_COUNT_TEXT = 'none';

/**
 What a line says when no prompt names the prefix it is about.
 */
const NO_PROMPT_NAMES_IT = 'no prompt names it';

/**
 What a line says when the program it read printed nothing on its error stream.
 */
const NO_LINE_ON_THE_ERROR_STREAM = 'the program wrote no line on its error stream';


/**
 The part of a provider's path that holds its project identifier, which is what a program's own line is masked by.
 */
const PROJECT_PATH_LEAD = '/project/';

/**
 Text that replaces a provider's project identifier wherever a program's own line carries the path that identifier stands in,
 which is the form `package/mvm/cli/src/backend/ovh/api.ts` masks the path with (`MASKED_PROJECT`).
 */
export const MASKED_PROJECT: string = `${PROJECT_PATH_LEAD}<project>`;

/**
 The characters that end a provider's project identifier in a path.
 */
const IDENTIFIER_ENDS: ReadonlySet<string> = new Set([
  '/',
  ' ',
  '\t',
],);

//endregion Constants

//region Masking a provider's identifier

/**
 Says whether a character ends a provider's project identifier in a path.

 @param character - the character, which is empty at the end of a text

 @returns whether it ends the identifier

 @example
 ```ts
 const endsIt = isAnIdentifierEnd({ character: '/' });
 ```
 */
function isAnIdentifierEnd({ character, }: { readonly character: string },): boolean {
  return IDENTIFIER_ENDS.has(character,);
}

/**
 Reads where a provider's project identifier ends.

 @param shown - the line a program printed

 @param from - where the identifier begins, which is just past the path that introduces it

 @returns where the first character after the identifier stands, which is where it begins when it is empty

 @example
 ```ts
 const end = endOfIdentifier({ shown: '/v1/cloud/project/ab12/instance', from: 17 });
 ```
 */
function endOfIdentifier({
  shown,
  from,
}: {
  readonly shown: string;
  readonly from: number;
},): number {
  /**
   The characters after the one the identifier begins at.
   */
  const rest = Array.from(shown.slice(from,),);
  /**
   Where the first character that ends an identifier stands in those, or nothing when none does.
   */
  const firstEnd = rest.findIndex(function endsTheIdentifier(character,) {
    return isAnIdentifierEnd({ character, },);
  },);
  return (firstEnd === (-1)) ? shown.length : from + firstEnd;
}

/**
 Masks the identifier a part of a line carries after the path that introduces it.

 @param part - one part of a line, split at every path that introduces an identifier

 @returns the part with `<project>` where its identifier stood, or the part itself when it carries no identifier

 @example
 ```ts
 const masked = maskedAfterThePath({ part: 'ab12/instance' });
 ```
 */
function maskedAfterThePath({ part, }: { readonly part: string },): string {
  /**
   Where the identifier ends, which is where the part begins when it carries none.
   */
  const end = endOfIdentifier({
    shown: part,
    from: 0,
  },);
  return (end === 0) ? part : `<project>${part.slice(end,)}`;
}

/**
 Rewrites a program's own line so that the provider's project identifier is masked.

 @param shown - the line a program printed

 @returns the line with `/project/<project>` where the project's identifier stood

 @example
 ```ts
 const masked = maskedProjectIdentifier({ shown: 'GET /v1/cloud/project/ab12/instance' });
 ```
 */
export function maskedProjectIdentifier({ shown, }: { readonly shown: string },): string {
  return shown
    .split(PROJECT_PATH_LEAD,)
    .map(function masked(
      part,
      index,
    ) {
      return (index === 0) ? part : maskedAfterThePath({ part, },);
    },)
    .join(PROJECT_PATH_LEAD,);
}

//endregion Masking a provider's identifier

//region The lines the command prints

/**
 Reads the count of machines by prefix as the words a line carries.

 @param byPrefix - how many machines carry each prefix

 @returns the prefixes with their counts, or the words that there are none

 @example
 ```ts
 const counted = byPrefixTextOf({ byPrefix: [{ prefix: 'yg', count: 2 }] });
 ```
 */
function byPrefixTextOf({ byPrefix, }: { readonly byPrefix: readonly PrefixCount[] },): string {
  if (byPrefix.length === 0) {
    return NO_COUNT_TEXT;
  }
  return byPrefix
    .map(function counted(countOfPrefix,) {
      return `${countOfPrefix.prefix}:${String(countOfPrefix.count,)}`;
    },)
    .join(' ',);
}

/**
 Reads a list of prefixes as the words a line carries.

 @param prefixes - the prefixes, in order

 @returns the prefixes apart, or the words that there are none

 @example
 ```ts
 const listed = prefixListTextOf({ prefixes: ['yg', 'zh'] });
 ```
 */
function prefixListTextOf({ prefixes, }: { readonly prefixes: readonly string[] },): string {
  return (prefixes.length === 0) ? NO_COUNT_TEXT : prefixes.join(' ',);
}

/**
 Says what a listing program printed, as the line a reader sees first: its exit status, how many machines stand, how many rows
 carry each two-letter prefix, how many rows are of another shape, and how many lines it wrote on its error stream.

 @param status - the status the listing program exited with

 @param standing - the machines the listing holds

 @param errorStreamLines - how many lines the program wrote on its error stream

 @returns the line

 @example
 ```ts
 const line = listingLineOf({ status: 0, standing, errorStreamLines: 0 });
 ```
 */
export function listingLineOf({
  status,
  standing,
  errorStreamLines,
}: {
  readonly status: number;
  readonly standing: StandingMachines;
  readonly errorStreamLines: number;
},): string {
  return `listing exit ${String(status,)} | machines standing: ${String(standing.machines,)} | by two-letter prefix: ${
    byPrefixTextOf({ byPrefix: standing.byPrefix, },)
  } | lines of another shape: ${String(standing.otherShapes,)} | lines on its error stream: ${String(errorStreamLines,)}`;
}

/**
 Says a failed listing as the line that carries no count of machines and the program's own words.

 @param status - the status the listing program exited with, which was not zero

 @param complaint - what the program said, which is masked of the provider's project identifier

 @returns the line

 @example
 ```ts
 const line = failedListingLineOf({ status: 1, complaint: 'mvm: no answer' });
 ```
 */
export function failedListingLineOf({
  status,
  complaint,
}: {
  readonly status: number;
  readonly complaint: string;
},): string {
  /**
   The program's own words, with the one line that says so when it printed none.
   */
  const said = maskedProjectIdentifier({ shown: complaint, },);
  return `LISTING FAILED, NO COUNT | listing exit ${String(status,)} | ${
    (said === '') ? NO_LINE_ON_THE_ERROR_STREAM : said
  }`;
}

/**
 Says a service manager that did not answer as the line that carries no count of rounds.

 @param complaint - what the read of the units failed with

 @returns the line

 @example
 ```ts
 const line = roundsFailedLineOf({ complaint: 'systemctl could not list the Pi units: Failed to connect to bus' });
 ```
 */
export function roundsFailedLineOf({ complaint, }: { readonly complaint: string },): string {
  return `ROUNDS FAILED, NO COUNT | ${maskedProjectIdentifier({ shown: complaint, },)}`;
}

/**
 Says a prompt that could not be read as the line that carries no count of prefixes.

 @param complaint - what the read of the prompt failed with

 @returns the line

 @example
 ```ts
 const line = promptsFailedLineOf({ complaint: '/runs/a-prompt.md is not an ordinary file' });
 ```
 */
export function promptsFailedLineOf({ complaint, }: { readonly complaint: string },): string {
  return `PROMPTS FAILED, NO COUNT | ${maskedProjectIdentifier({ shown: complaint, },)}`;
}

/**
 Says how many rounds are going now.

 @param rounds - how many rounds are going

 @returns the line

 @example
 ```ts
 const line = roundsLineOf({ rounds: 4 });
 ```
 */
export function roundsLineOf({ rounds, }: { readonly rounds: number },): string {
  return `rounds running: ${String(rounds,)}`;
}

/**
 Says which prefixes the rounds going now name in their prompts.

 @param prefixes - the prefixes a running round names, in order

 @returns the line

 @example
 ```ts
 const line = runningPrefixesLineOf({ prefixes: ['yg'] });
 ```
 */
export function runningPrefixesLineOf({ prefixes, }: { readonly prefixes: readonly string[] },): string {
  return `prefixes of running rounds: ${prefixListTextOf({ prefixes, },)}`;
}

/**
 Says which prefixes stand while no round going now names them.

 @param prefixes - those prefixes, in order

 @returns the line

 @example
 ```ts
 const line = standingPrefixesNobodyNamesLineOf({ prefixes: ['zh'] });
 ```
 */
export function standingPrefixesNobodyNamesLineOf({ prefixes, }: { readonly prefixes: readonly string[] },): string {
  return `machines whose prefix no running round names: ${prefixListTextOf({ prefixes, },)}`;
}

/**
 Says whose prompt names one standing prefix.

 @param prefix - the prefix that stands

 @param rounds - the rounds whose prompt names it, which is empty when no prompt does

 @returns the line, indented under the count it belongs to

 @example
 ```ts
 const line = belongsToLineOf({ prefix: 'yg', rounds: ['yg-hopper'] });
 ```
 */
export function belongsToLineOf({
  prefix,
  rounds,
}: {
  readonly prefix: string;
  readonly rounds: readonly string[];
},): string {
  return `  ${prefix} belongs to: ${(rounds.length === 0) ? NO_PROMPT_NAMES_IT : rounds.join('; ',)}`;
}

/**
 Says how many rounds' prompts name no machine prefix.

 @param rounds - those rounds, in order

 @returns the line

 @example
 ```ts
 const line = roundsNamingNoPrefixLineOf({ rounds: ['a-read-only-round'] });
 ```
 */
export function roundsNamingNoPrefixLineOf({ rounds, }: { readonly rounds: readonly string[] },): string {
  return `rounds whose prompt names no machine prefix: ${String(rounds.length,)}`;
}

/**
 Says one round that rents no machine, so that a round counted as naming no prefix is named too.

 @param round - the round's name

 @returns the line, indented under the count it belongs to

 @example
 ```ts
 const line = rentsNoMachineLineOf({ round: 'a-read-only-round' });
 ```
 */
export function rentsNoMachineLineOf({ round, }: { readonly round: string },): string {
  return `  ${round} rents no machine: its prompt names no prefix`;
}

//endregion The lines the command prints
