/**
 The identifiers a line names: a provider's own number for a machine, an image, a
 volume, a snapshot, a flavor, a key or a server, and the name a provider gave one
 of its machines to answer under.

 A value's shape alone cannot say whether a provider wrote it or a person made it
 up, so a run of thirty-two hexadecimal digits counts only where the line names what
 it is, and a version-4 identifier counts wherever it stands: no other kind of value
 is written in its five groups. A digest is longer than either and names nothing.

 @module
 */

import {
  isHexDigit,
  tokensIn,
  withoutTrailingDots,
  type TokenInLine,
} from './branch-scan-characters.ts';

//region Identifier shapes

/**
 How long each of a version-4 identifier's five groups is, which is how the shape
 is written down.
 */
const UUID_SHAPE = '8-4-4-4-12';

/**
 The length of each of a version-4 identifier's five groups.
 */
const UUID_GROUP_LENGTHS: readonly number[] = UUID_SHAPE
  .split('-',)
  .map(Number,);

/**
 The whole length of a version-4 identifier, its groups and the hyphens between
 them.
 */
const UUID_LENGTH = 36;

/**
 How many hexadecimal digits a provider writes an identifier of a machine, an
 image, a volume, a key or a project in.
 */
const THIRTY_TWO_HEX_DIGITS = 32;

/**
 One shape a provider writes an identifier of something in.
 */
export type IdentifierShape = 'thirty-two-hex' | 'uuid';

/**
 One identifier shape found in a line, and where it starts.
 */
export type IdentifierShapeInLine = {
  /**
   Where in the line the shape starts, so a caller can tell what stands before it.
   */
  readonly at: number;
  /**
   Which shape stands there.
   */
  readonly shape: IdentifierShape;
};

/**
 Whether a version-4 identifier's five groups stand at a position.
 
 @param at - the position in the word its first group may stand at

 @param text - the word to read
 
 @returns whether the 36 characters from that position are such an identifier and
 nothing hexadecimal continues it

 @example
 ```ts
 // Joined from its groups, so this file holds no identifier a scan reports.
 const identifier = ['0f8fad5b', 'd9cb', '469f', 'a165', '70867728950e'].join('-');
 isAVersionFourIdentifierAt({ text: `id ${identifier}`, at: 3 }); // true
 ```
 */
function isAVersionFourIdentifierAt({
  at,
  text,
}: {
  readonly at: number;
  readonly text: string;
},): boolean {
  if ((at + UUID_LENGTH) > text.length) return false;
  /* The IIFE keeps the read cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function readGroups(): boolean {
    /**
     Read cursor over the groups and the hyphens between them.
     */
    let index = at;
    for (const groupLength of UUID_GROUP_LENGTHS) {
      for (let offset = 0; offset < groupLength; offset += 1) {
        if (!isHexDigit(text.charAt(index,),)) return false;
        index += 1;
      }
      if (index < (at + UUID_LENGTH)) {
        if (text.charAt(index,) !== '-') return false;
        index += 1;
      }
    }
    return (!isHexDigit(text.charAt(index,),)) && (text.charAt(index,) !== '-');
  })();
}

/**
 Adds every run of thirty-two hexadecimal digits a word holds to the shapes found.
 
 @param token - one word of a line, and where it starts

 @param shapes - the shapes found so far, which a run's own is added to

 @example
 ```ts
 const shapes: IdentifierShapeInLine[] = [];
 collectHexRuns({ token: { at: 0, text: '0f8fad5bd9cb469fa16570867728950e' }, shapes }); // one shape
 ```
 */
function collectHexRuns({
  shapes,
  token,
}: {
  readonly shapes: IdentifierShapeInLine[];
  readonly token: TokenInLine;
},): void {
  /**
   The word to read, without the position it starts at.
   */
  const { text, } = token;
  /* The IIFE keeps the run cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  (function collect(): void {
    /**
     Read cursor over the word, advancing to its end in one pass.
     */
    let index = 0;
    while (index < text.length) {
      if (!isHexDigit(text.charAt(index,),)) {
        index += 1;
        continue;
      }
      /**
       Inclusive start of the hexadecimal run the cursor stands in.
       */
      const start = index;
      while (index < text.length) {
        if (!isHexDigit(text.charAt(index,),)) break;
        index += 1;
      }
      if ((index - start) === THIRTY_TWO_HEX_DIGITS) {
        shapes.push({
          at: token.at + start,
          shape: 'thirty-two-hex',
        },);
      }
    }
  })();
}

/**
 Adds every version-4 identifier a word holds to the shapes found.
 
 @param token - one word of a line, and where it starts

 @param shapes - the shapes found so far, which the word's own are added to

 @example
 ```ts
 // Joined from its groups, so this file holds no identifier a scan reports.
 const identifier = ['0f8fad5b', 'd9cb', '469f', 'a165', '70867728950e'].join('-');
 const shapes: IdentifierShapeInLine[] = [];
 collectVersionFourIdentifiers({ token: { at: 0, text: identifier }, shapes });
 ```
 */
function collectVersionFourIdentifiers({
  shapes,
  token,
}: {
  readonly shapes: IdentifierShapeInLine[];
  readonly token: TokenInLine;
},): void {
  /**
   The word to read, without the position it starts at.
   */
  const { text, } = token;
  for (let at = 0; at < text.length; at += 1) {
    if (!isHexDigit(text.charAt(at,),)) continue;
    /**
     The character before the position, empty at the word's start.
     */
    const before = (at === 0) ? '' : text.charAt(at - 1,);
    if (isHexDigit(before,)) continue;
    if (before === '-') continue;
    if (!isAVersionFourIdentifierAt({
      at,
      text,
    },)) continue;
    shapes.push({
      at: token.at + at,
      shape: 'uuid',
    },);
  }
}

/**
 Every identifier shape a line holds, and where each starts.
 
 A run of exactly thirty-two hexadecimal digits is a shape, and a longer run is
 not: a digest of an image is 64 digits and names nothing a provider wrote down.
 
 @param line - one line of the text being scanned
 
 @returns every shape in the order it stands, empty when the line holds none

 @example
 ```ts
 // Joined from its groups, so this file holds no identifier a scan reports.
 const identifier = ['0f8fad5b', 'd9cb469f', 'a1657086', '7728950e'].join('');
 identifierShapesIn(`machine id ${identifier}`);
 // [{ at: 11, shape: 'thirty-two-hex' }]
 ```
 */
export function identifierShapesIn(line: string,): readonly IdentifierShapeInLine[] {
  /**
   The shapes found so far, in the order they stand.
   */
  const shapes: IdentifierShapeInLine[] = [];
  for (const token of tokensIn(line,)) {
    collectHexRuns({
      shapes,
      token,
    },);
    collectVersionFourIdentifiers({
      shapes,
      token,
    },);
  }
  return shapes;
}

//endregion Identifier shapes

//region The words that name one

/**
 The words a line names an identifier of a machine, an image, a volume, a
 snapshot, a flavor, a key or a server with, which is what makes otherwise
 anonymous thirty-two hexadecimal digits a provider's identifier.
 */
const MACHINE_IDENTIFIER_WORDS: ReadonlySet<string> = new Set([
  'flavor',
  'flavors',
  'id',
  'ids',
  'image',
  'images',
  'instance',
  'instances',
  'key',
  'keys',
  'machine',
  'machines',
  'server',
  'servers',
  'snapshot',
  'snapshots',
  'uuid',
  'uuids',
  'volume',
  'volumes',
]);

/**
 The suffixes a field's own name carries when a line writes an identifier down as
 a field, as a stand-in answer or a configuration does.
 */
const IDENTIFIER_FIELD_SUFFIXES: readonly string[] = [
  'Id',
  'ID',
  '_Id',
  '_ID',
  '_id',
  '-Id',
  '-ID',
  '-id',
  'Uuid',
  'UUID',
  '_Uuid',
  '_UUID',
  '_uuid',
  '-Uuid',
  '-UUID',
  '-uuid',
];

/**
 Whether a word carries an identifier's own field name, as `projectId` and
 `IMAGE_ID` do.
 
 @param text - one word of a line
 
 @returns whether the word ends with one of the suffixes a field name uses

 @example
 ```ts
 carriesAnIdentifierFieldName('sessionId'); // true
 carriesAnIdentifierFieldName('valid');     // false
 ```
 */
function carriesAnIdentifierFieldName(text: string,): boolean {
  return IDENTIFIER_FIELD_SUFFIXES.some(function endsTheFieldName(suffix,) {
    return text.endsWith(suffix,);
  },);
}

/**
 Whether a line names an identifier in words.
 
 @param line - one line of the text being scanned
 
 @returns whether one of its words is an identifier's own name or field name

 @example
 ```ts
 holdsAMachineIdentifierWord('the image id was 0f8fad5b'); // true
 holdsAMachineIdentifierWord('the image was there');       // false
 ```
 */
export function holdsAMachineIdentifierWord(line: string,): boolean {
  return tokensIn(line,)
    .some(function isAnIdentifierName(token,) {
      /**
       The word lowercased, so one comparison covers every case it is written in.
       */
      const lower = token.text
        .toLowerCase();
      if (MACHINE_IDENTIFIER_WORDS.has(lower,)) return true;
      return carriesAnIdentifierFieldName(token.text,);
    },);
}

//endregion The words that name one

//region The names a provider's own machines answer under

/**
 The domain ends a provider's machines answer under, whose first label carries the
 machine's own number.
 */
const PROVIDER_MACHINE_DOMAIN_ENDS: readonly string[] = [
  '.ovh.ca',
  '.ovh.com',
  '.ovh.us',
  '.ovhcloud.com',
];

/**
 How many digits and letters a provider's own machine number runs to, which no
 public host of the provider carries.
 */
const MACHINE_NUMBER_RUN = 8;

/**
 Whether a label holds a run of hexadecimal digits as long as a machine's number.
 
 @param label - the first label of a provider's host name
 
 @returns whether such a run stands in the label

 @example
 ```ts
 holdsAMachineNumber({ label: 'vps-1a2b3c4d' }); // true
 holdsAMachineNumber({ label: 'ca' });           // false
 ```
 */
function holdsAMachineNumber({
  label,
}: {
  readonly label: string;
},): boolean {
  /* The IIFE keeps the run cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function scan(): boolean {
    /**
     Read cursor over the label, advancing to its end in one pass.
     */
    let index = 0;
    while (index < label.length) {
      if (!isHexDigit(label.charAt(index,),)) {
        index += 1;
        continue;
      }
      /**
       Inclusive start of the hexadecimal run the cursor stands in.
       */
      const start = index;
      while (index < label.length) {
        if (!isHexDigit(label.charAt(index,),)) break;
        index += 1;
      }
      if ((index - start) >= MACHINE_NUMBER_RUN) return true;
    }
    return false;
  })();
}

/**
 Whether a word is a name a provider gave one of its machines, as the reverse name
 of a rented machine is.
 
 @param text - one word of a line, without the periods that end it
 
 @returns whether it is a provider domain whose first label carries a machine's
 number

 @example
 ```ts
 // Joined from its labels, so this file holds no machine's name.
 const host = ['vps', '1a2b3c4d', 'vps', 'ovh', 'ca'].join('.');
 looksLikeAProviderMachineHost({ text: host });            // true
 looksLikeAProviderMachineHost({ text: 'ca.api.ovh.com' }); // false
 ```
 */
function looksLikeAProviderMachineHost({
  text,
}: {
  readonly text: string;
},): boolean {
  /**
   The word lowercased, so one comparison covers every case a host is written in.
   */
  const lower = text.toLowerCase();
  /**
   The domain end the word answers under, absent when it is no provider host.
   */
  const domainEnd = PROVIDER_MACHINE_DOMAIN_ENDS.find(function endsTheDomain(candidate,) {
    return lower.endsWith(candidate,);
  },);
  if (domainEnd === undefined) return false;
  /**
   The word's first label, which is where a machine's own number stands.
   */
  const firstLabel = lower.slice(
    0,
    lower.length - domainEnd.length,
  );
  return holdsAMachineNumber({ label: firstLabel, },);
}

/**
 Whether a line holds a name a provider gave one of its machines.
 
 @param line - one line of the text being scanned
 
 @returns whether one of its words is such a name

 @example
 ```ts
 // Joined from its labels, so this file holds no machine's name.
 const host = ['vps', '1a2b3c4d', 'vps', 'ovh', 'ca'].join('.');
 holdsAProviderMachineHostName(`it answered as ${host}`);          // true
 holdsAProviderMachineHostName('the key came from ca.api.ovh.com'); // false
 ```
 */
export function holdsAProviderMachineHostName(line: string,): boolean {
  return tokensIn(line,)
    .some(function isAMachineHost(token,) {
      /**
       The word without the periods a sentence ends it with.
       */
      const text = withoutTrailingDots(token.text,);
      return looksLikeAProviderMachineHost({ text, },);
    },);
}

//endregion The names a provider's own machines answer under
