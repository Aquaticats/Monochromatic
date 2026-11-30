/**
 What one line of a branch's text says about the machines behind it: an address a
 machine answered on, a provider's identifier of a machine, image, volume or key,
 a project or account, and key material.

 Every recogniser reads characters alone, in one pass over what it is given and
 with no regular expression: the project bans regex literals (`no-regex`), and a
 branch's text is nobody's to size. A value that reaches nothing answers false,
 so a branch may carry the ranges a person writes when a value must stay a
 placeholder: a private, loopback, link-local, shared or documentation address,
 and the provider's own public hosts.

 What a shape cannot tell is a made-up value from a captured one, which is why the
 scan pairs these shapes with the branch text they stand in and never prints what
 a shape matched: `./branch-scan.ts` holds that rule, and the live listing is the
 one thing no shape here can decide.

 @module
 */

//region Character classes

/**
 Whether a character continues a machine's name, which is what makes a label found
 in a line the whole label rather than the start of a longer one: `zz-live-onex` is
 another machine than `zz-live-one`, while `zz-live-one-guest-build.log` names the
 file of the machine `zz-live-one`.
 
 @param character - one character, or the empty string past either end of a line
 
 @returns whether it is an ASCII letter or digit

 @example
 ```ts
 extendsALabel('x');   // true
 extendsALabel('-');   // false
 extendsALabel('');    // false
 ```
 */
function extendsALabel(character: string,): boolean {
  /**
   The character lowercased, so one test covers both cases and no letter outside
   ASCII counts.
   */
  const lower = character.toLowerCase();
  return ((lower >= 'a') && (lower <= 'z'))
    || ((lower >= '0') && (lower <= '9'));
}

/**
 Whether a character is an ASCII digit.
 
 @param character - one character, or the empty string past either end of a line
 
 @returns whether it is `0` to `9`

 @example
 ```ts
 isAsciiDigit('7'); // true
 isAsciiDigit('a'); // false
 ```
 */
function isAsciiDigit(character: string,): boolean {
  return (character >= '0') && (character <= '9');
}

/**
 Whether a character is a hexadecimal digit of either case.
 
 @param character - one character, or the empty string past either end of a line
 
 @returns whether it is `0` to `9`, `a` to `f`, or `A` to `F`

 @example
 ```ts
 isHexDigit('f'); // true
 isHexDigit('g'); // false
 ```
 */
function isHexDigit(character: string,): boolean {
  /**
   The character lowercased, so `A` to `F` need no second range.
   */
  const lower = character.toLowerCase();
  return isAsciiDigit(lower,)
    || ((lower >= 'a') && (lower <= 'f'));
}

/**
 Punctuation a word of a line may carry, so one token holds a whole address with
 its port, or a path, instead of splitting it into pieces no shape recognises.
 */
const TOKEN_PUNCTUATION: string = '-_:/+@.';

/**
 Whether a character belongs to a word of a line.
 
 @param character - one character
 
 @returns whether it is an ASCII letter, a digit, or {@link TOKEN_PUNCTUATION}

 @example
 ```ts
 isTokenCharacter(':'); // true
 isTokenCharacter(' '); // false
 ```
 */
function isTokenCharacter(character: string,): boolean {
  return extendsALabel(character,)
    || TOKEN_PUNCTUATION.includes(character,);
}

/**
 One word of a line: the characters between two that are not token characters.
 */
export type TokenInLine = {
  /**
   Where in the line the word starts, so a caller compares it with another
   position in that line.
   */
  readonly at: number;
  /**
   The word itself.
   */
  readonly text: string;
};

/**
 Splits a line into the words a shape is recognised in.
 
 @param line - one line of a file, a file name, or a commit message
 
 @returns every word in the order it stands, each with where it starts

 @example
 ```ts
 tokensIn('it answered on 10.0.0.5:22'); // [{ at: 15, text: '10.0.0.5:22' }]
 ```
 */
export function tokensIn(line: string,): readonly TokenInLine[] {
  /* The IIFE keeps the scan cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function collect(): readonly TokenInLine[] {
    /**
     The words found so far, in the order they stand.
     */
    const tokens: TokenInLine[] = [];
    /**
     Scan cursor over `line`, advancing to its end in one pass.
     */
    let index = 0;
    while (index < line.length) {
      if (!isTokenCharacter(line.charAt(index,),)) {
        index += 1;
        continue;
      }
      /**
       Inclusive start of the word the cursor stands in.
       */
      const start = index;
      while ((index < line.length) && isTokenCharacter(line.charAt(index,),)) {
        index += 1;
      }
      tokens.push({
        at: start,
        text: line.slice(
          start,
          index,
        ),
      },);
    }
    return tokens;
  })();
}

/**
 Cuts a word's trailing periods off, which a sentence puts after an address and a
 shape cannot use.
 
 @param text - one word of a line
 
 @returns the word without the periods that end it

 @example
 ```ts
 withoutTrailingDots('1a2b3c4d.vps.ovh.ca.'); // '1a2b3c4d.vps.ovh.ca'
 ```
 */
function withoutTrailingDots(text: string,): string {
  return (function cut(): string {
    /**
     One past the last character that is not a period.
     */
    let end = text.length;
    while ((end > 0) && (text.charAt(end - 1,) === '.')) end -= 1;
    return text.slice(
      0,
      end,
    );
  })();
}

//endregion Character classes

//region Addresses

/**
 How many dotted groups a version-4 address has.
 */
const IPV4_GROUP_COUNT = 4;

/**
 The most digits one dotted group may hold.
 */
const IPV4_LONGEST_GROUP = 3;

/**
 The largest number one dotted group may hold.
 */
const IPV4_HIGHEST_GROUP = 255;

/**
 The first group of `0.0.0.0/8`, this network: a value that reaches nothing.
 */
const THIS_NETWORK_FIRST_GROUP = 0;

/**
 The first group of `127.0.0.0/8`, loopback.
 */
const LOOPBACK_FIRST_GROUP = 127;

/**
 The first group of `10.0.0.0/8`, a private network.
 */
const PRIVATE_CLASS_A_FIRST_GROUP = 10;

/**
 The first group of `172.16.0.0/12`, a private network, and the range its second
 group spans.
 */
const PRIVATE_CLASS_B_FIRST_GROUP = 172;
const PRIVATE_CLASS_B_FIRST_SECOND_GROUP = 16;
const PRIVATE_CLASS_B_LAST_SECOND_GROUP = 31;

/**
 The first two groups of `192.168.0.0/16`, a private network.
 */
const PRIVATE_CLASS_C_FIRST_GROUP = 192;
const PRIVATE_CLASS_C_SECOND_GROUP = 168;

/**
 The first two groups of `169.254.0.0/16`, the link-local range a machine gives
 itself.
 */
const LINK_LOCAL_FIRST_GROUP = 169;
const LINK_LOCAL_SECOND_GROUP = 254;

/**
 The first group of `100.64.0.0/10`, the range carriers share, and the second
 group it spans.
 */
const SHARED_FIRST_GROUP = 100;
const SHARED_FIRST_SECOND_GROUP = 64;
const SHARED_LAST_SECOND_GROUP = 127;

/**
 The first group from which every address is multicast or reserved, and so names
 no machine.
 */
const MULTICAST_AND_ABOVE_FIRST_GROUP = 224;

/**
 The three-group starts of every range that is a placeholder or an assignment this
 host or a test makes: the documentation ranges, the benchmarking ranges, and the
 two blocks a protocol assigns to no machine.
 */
const PLACEHOLDER_ADDRESS_STARTS: readonly string[] = [
  '192.0.0.',
  '192.0.2.',
  '192.88.99.',
  '198.18.',
  '198.19.',
  '198.51.100.',
  '203.0.113.',
];

/**
 Whether one dotted group is a number a version-4 address may carry.
 
 @param group - one group of a dotted word
 
 @returns whether it is one to three digits and at most 255

 @example
 ```ts
 isAnAddressGroup('255'); // true
 isAnAddressGroup('0256'); // false
 ```
 */
function isAnAddressGroup(group: string,): boolean {
  if ((group.length === 0) || (group.length > IPV4_LONGEST_GROUP)) return false;
  for (const character of group) {
    if (!isAsciiDigit(character,)) return false;
  }
  return Number(group,) <= IPV4_HIGHEST_GROUP;
}

/**
 Whether a dotted word is an address outside every range a placeholder uses, which
 is the only kind this scan reports.
 
 @param text - a run of digits and periods from one line
 
 @returns whether it is four valid groups and reaches a machine somewhere

 @example
 ```ts
 isAnAddressToReport({ text: '203.0.113.9' });  // false: documentation
 isAnAddressToReport({ text: '10.0.0.5' });      // false: private
 ```
 */
function isAnAddressToReport({
  text,
}: {
  readonly text: string;
},): boolean {
  /**
   The address's dotted groups.
   */
  const groups = text.split('.',);
  if (groups.length !== IPV4_GROUP_COUNT) return false;
  if (!groups.every(function isAGroup(group,) {
    return isAnAddressGroup(group,);
  },)) return false;
  /**
   The first group as a number, which decides every range below.
   */
  const [firstGroup, secondGroup, thirdGroup,] = groups;
  if ((firstGroup === undefined) || (secondGroup === undefined) || (thirdGroup === undefined))
    return false;
  const first = Number(firstGroup,);
  const second = Number(secondGroup,);
  /**
   The address's first three groups with the period that follows them, which is
   how the placeholder ranges are written down.
   */
  const start = `${firstGroup}.${secondGroup}.${thirdGroup}.`;
  if (PLACEHOLDER_ADDRESS_STARTS.some(function startsAPlaceholderRange(candidate,) {
    return start.startsWith(candidate,);
  },)) return false;
  if (first === THIS_NETWORK_FIRST_GROUP) return false;
  if (first === LOOPBACK_FIRST_GROUP) return false;
  if (first === PRIVATE_CLASS_A_FIRST_GROUP) return false;
  if ((first === PRIVATE_CLASS_B_FIRST_GROUP)
    && (second >= PRIVATE_CLASS_B_FIRST_SECOND_GROUP)
    && (second <= PRIVATE_CLASS_B_LAST_SECOND_GROUP)) return false;
  if ((first === PRIVATE_CLASS_C_FIRST_GROUP) && (second === PRIVATE_CLASS_C_SECOND_GROUP))
    return false;
  if ((first === LINK_LOCAL_FIRST_GROUP) && (second === LINK_LOCAL_SECOND_GROUP))
    return false;
  if ((first === SHARED_FIRST_GROUP)
    && (second >= SHARED_FIRST_SECOND_GROUP)
    && (second <= SHARED_LAST_SECOND_GROUP)) return false;
  if (first >= MULTICAST_AND_ABOVE_FIRST_GROUP) return false;
  return true;
}

/**
 Whether a line holds a version-4 address this scan reports.
 
 @param line - one line of the text being scanned
 
 @returns whether a run of digits and periods in it is such an address

 @example
 ```ts
 holdsIpv4Address('it answered on 111.222.33.44'); // true
 holdsIpv4Address('it answered on 203.0.113.9');   // false
 ```
 */
export function holdsIpv4Address(line: string,): boolean {
  /* The IIFE keeps the read cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function scan(): boolean {
    /**
     Read cursor over the line, advancing to its end in one pass.
     */
    let index = 0;
    while (index < line.length) {
      /**
       Character under the cursor, and the one before the run it may start.
       */
      const character = line.charAt(index,);
      const before = (index === 0) ? '' : line.charAt(index - 1,);
      if ((!isAsciiDigit(character,)) || isAsciiDigit(before,) || (before === '.')) {
        index += 1;
        continue;
      }
      /**
       Inclusive start of the run of digits and periods the cursor stands in.
       */
      const start = index;
      while ((index < line.length)
        && (isAsciiDigit(line.charAt(index,),) || (line.charAt(index,) === '.'))) {
        index += 1;
      }
      if (isAnAddressToReport({
        text: withoutTrailingDots(line.slice(
          start,
          index,
        ),),
      },)) return true;
    }
    return false;
  })();
}

/**
 How many groups a version-6 address has with nothing compressed.
 */
const IPV6_GROUP_COUNT = 8;

/**
 The most characters one version-6 group may hold.
 */
const IPV6_LONGEST_GROUP = 4;

/**
 The two colons that stand for the groups a compressed address leaves out.
 */
const IPV6_COMPRESSION = '::';

/**
 The most groups a loopback, unspecified or version-4-mapped address carries
 without compression, which is what makes `::1` a value that reaches nothing.
 */
const IPV6_FEWEST_INTERESTING_GROUPS = 2;

/**
 The documentation range's first two groups, and the unique-local, link-local and
 multicast ranges' first-group prefixes: every version-6 range that names no
 machine somewhere.
 */
const DOCUMENTATION_IPV6_FIRST_GROUP = '2001';
const DOCUMENTATION_IPV6_SECOND_GROUP = 'db8';
const UNIQUE_LOCAL_FIRST_GROUP_START = 'f';
const UNIQUE_LOCAL_SECOND_GROUP_NIBBLES: readonly string[] = [
  'c',
  'd',
];
const LINK_LOCAL_FIRST_GROUP_PREFIX = 'fe';
const LINK_LOCAL_SECOND_NIBBLES: readonly string[] = [
  '8',
  '9',
  'a',
  'b',
];
const MULTICAST_FIRST_GROUP_PREFIX = 'ff';

/**
 Whether a version-6 address's groups name no machine somewhere.
 
 @param firstGroup - the address's first group, lowercased
 @param secondGroup - the address's second group, lowercased
 
 @returns whether the address stands in a range that reaches nothing

 @example
 ```ts
 isAVersionSixPlaceholder({ firstGroup: '2001', secondGroup: 'db8' }); // true
 isAVersionSixPlaceholder({ firstGroup: '2a03', secondGroup: 'f00d' }); // false
 ```
 */
function isAVersionSixPlaceholder({
  firstGroup,
  secondGroup,
}: {
  readonly firstGroup: string;
  readonly secondGroup: string;
},): boolean {
  if ((firstGroup === DOCUMENTATION_IPV6_FIRST_GROUP)
    && (secondGroup === DOCUMENTATION_IPV6_SECOND_GROUP)) return true;
  if (firstGroup.startsWith(LINK_LOCAL_FIRST_GROUP_PREFIX,)
    && LINK_LOCAL_SECOND_NIBBLES.includes(firstGroup.charAt(2,),)) return true;
  if (firstGroup.startsWith(MULTICAST_FIRST_GROUP_PREFIX,)) return true;
  return (firstGroup.charAt(0,) === UNIQUE_LOCAL_FIRST_GROUP_START)
    && UNIQUE_LOCAL_SECOND_GROUP_NIBBLES.includes(firstGroup.charAt(1,),);
}

/**
 Whether a word is a version-6 address this scan reports.
 
 @param text - one word of a line, without the periods that end it
 
 @returns whether it is a version-6 address outside every range that reaches
 nothing

 @example
 ```ts
 looksLikeAGlobalVersionSixAddress({ text: '2a03:f00d:1bad:c0de::1' }); // true
 looksLikeAGlobalVersionSixAddress({ text: 'fe80::1' });                // false
 ```
 */
function looksLikeAGlobalVersionSixAddress({
  text,
}: {
  readonly text: string;
},): boolean {
  /**
   The word's last colon, past which a version-4 address may stand in a mapped
   form, whose own groups are read by {@link holdsIpv4Address}.
   */
  const lastColon = text.lastIndexOf(':',);
  /**
   The part of the word the version-6 groups stand in, which is the whole word
   unless a version-4 address ends it.
   */
  const head = (text.includes('.',) && (lastColon >= 0))
    ? text.slice(
      0,
      lastColon + 1,
    )
    : text;
  if (!head.includes(':',)) return false;
  /**
   The address's groups, one of which is empty per compression.
   */
  const groups = head.split(':',);
  /**
   The groups that hold characters, which are the address's own.
   */
  const written = groups.filter(function isWritten(group,) {
    return group.length > 0;
  },);
  for (const group of written) {
    if (group.length > IPV6_LONGEST_GROUP) return false;
    for (const character of group) {
      if (!isHexDigit(character,)) return false;
    }
  }
  /**
   Whether the word compresses the groups it leaves out.
   */
  const compressed = head.includes(IPV6_COMPRESSION,);
  if ((!compressed) && (groups.length !== IPV6_GROUP_COUNT)) return false;
  if (compressed && (groups.length > IPV6_GROUP_COUNT)) return false;
  if (head.startsWith(IPV6_COMPRESSION,)
    && (written.length <= IPV6_FEWEST_INTERESTING_GROUPS)) return false;
  const [firstGroup, secondGroup,] = written;
  if (firstGroup === undefined) return false;
  return !isAVersionSixPlaceholder({
    firstGroup: firstGroup.toLowerCase(),
    secondGroup: (secondGroup ?? '').toLowerCase(),
  },);
}

/**
 Whether a line holds a version-6 address this scan reports.
 
 @param line - one line of the text being scanned
 
 @returns whether one of its words is such an address

 @example
 ```ts
 holdsIpv6Address('it answered on [2a03:f00d:1bad:c0de::1]'); // true
 holdsIpv6Address('the step ended at 12:30:45');               // false
 ```
 */
export function holdsIpv6Address(line: string,): boolean {
  return tokensIn(line,).some(function isAnAddress(token,) {
    return looksLikeAGlobalVersionSixAddress({
      text: withoutTrailingDots(token.text,),
    },);
  },);
}

//endregion Addresses

//region A provider's identifiers

/**
 How many hexadecimal digits a provider writes an identifier of a machine, an
 image, a volume, a key or a project in.
 */
const THIRTY_TWO_HEX_DIGITS = 32;

/**
 The lengths of a version-4 identifier's five groups, and the whole of it with the
 four hyphens between them.
 */
const UUID_GROUP_LENGTHS: readonly number[] = [
  8,
  4,
  4,
  4,
  12,
];
const UUID_LENGTH = 36;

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
 
 @param args - the word to read, and the position its first group may stand at
 
 @returns whether the 36 characters from that position are such an identifier and
 nothing hexadecimal continues it

 @example
 ```ts
 isAVersionFourIdentifierAt({ text: 'id 0f8fad5b-d9cb-469f-a165-70867728950e', at: 3 }); // true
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
 Every identifier shape a line holds, and where each starts.
 
 A run of exactly thirty-two hexadecimal digits is a shape, and a longer run is
 not: a digest of an image is 64 digits and names nothing a provider wrote down.
 
 @param line - one line of the text being scanned
 
 @returns every shape in the order it stands, empty when the line holds none

 @example
 ```ts
 identifierShapesIn('machine id 0f8fad5bd9cb469fa16570867728950e');
 // [{ at: 11, shape: 'thirty-two-hex' }]
 ```
 */
export function identifierShapesIn(line: string,): readonly IdentifierShapeInLine[] {
  /**
   The shapes found so far, in the order they stand.
   */
  const shapes: IdentifierShapeInLine[] = [];
  for (const token of tokensIn(line,)) {
    /* The IIFE keeps the hex-run cursor out of this function's own scope: a `let`
       at a function's root is what `no-function-root-let` refuses. */
    (function collectRuns(): void {
      /**
       Read cursor over the word, advancing to its end in one pass.
       */
      let index = 0;
      while (index < token.text.length) {
        if (!isHexDigit(token.text.charAt(index,),)) {
          index += 1;
          continue;
        }
        /**
         Inclusive start of the hexadecimal run the cursor stands in.
         */
        const start = index;
        while ((index < token.text.length) && isHexDigit(token.text.charAt(index,),)) {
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
    /**
     Whether the word's previous character leaves a version-4 identifier free to
     start where the cursor stands, which no hexadecimal digit or hyphen does.
     */
    for (let at = 0; at < token.text.length; at += 1) {
      const before = (at === 0) ? '' : token.text.charAt(at - 1,);
      if (isHexDigit(token.text.charAt(at,),)
        && (!isHexDigit(before,))
        && (before !== '-')
        && isAVersionFourIdentifierAt({
          at,
          text: token.text,
        },)) {
        shapes.push({
          at: token.at + at,
          shape: 'uuid',
        },);
      }
    }
  }
  return shapes;
}

/**
 The words a line names an identifier of a machine, an image, a volume, a
 snapshot, a flavor, a key or a server with, which is what makes an otherwise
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
  return tokensIn(line,).some(function isAnIdentifierName(token,) {
    return MACHINE_IDENTIFIER_WORDS.has(token.text.toLowerCase(),)
      || carriesAnIdentifierFieldName(token.text,);
  },);
}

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
 Whether a word is a name a provider gave one of its machines, as the reverse name
 of a rented machine is.
 
 @param text - one word of a line, without the periods that end it
 
 @returns whether it is a provider domain whose first label carries a machine's
 number

 @example
 ```ts
 looksLikeAProviderMachineHost({ text: 'vps-1a2b3c4d.vps.ovh.ca' }); // true
 looksLikeAProviderMachineHost({ text: 'ca.api.ovh.com' });          // false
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
  /* The IIFE keeps the run cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function holdsAMachineNumber(): boolean {
    /**
     Read cursor over the label, advancing to its end in one pass.
     */
    let index = 0;
    while (index < firstLabel.length) {
      if (!isHexDigit(firstLabel.charAt(index,),)) {
        index += 1;
        continue;
      }
      /**
       Inclusive start of the hexadecimal run the cursor stands in.
       */
      const start = index;
      while ((index < firstLabel.length) && isHexDigit(firstLabel.charAt(index,),)) {
        index += 1;
      }
      if ((index - start) >= MACHINE_NUMBER_RUN) return true;
    }
    return false;
  })();
}

/**
 Whether a line holds a name a provider gave one of its machines.
 
 @param line - one line of the text being scanned
 
 @returns whether one of its words is such a name

 @example
 ```ts
 holdsAProviderMachineHostName('it answered as vps-1a2b3c4d.vps.ovh.ca'); // true
 holdsAProviderMachineHostName('the key came from ca.api.ovh.com');      // false
 ```
 */
export function holdsAProviderMachineHostName(line: string,): boolean {
  return tokensIn(line,).some(function isAMachineHost(token,) {
    return looksLikeAProviderMachineHost({
      text: withoutTrailingDots(token.text,),
    },);
  },);
}

//endregion A provider's identifiers

//region A project or an account

/**
 The words a line names a project, an account or a tenant with.
 */
const PROJECT_OR_ACCOUNT_WORDS: ReadonlySet<string> = new Set([
  'account',
  'accounts',
  'nic',
  'organisation',
  'organization',
  'project',
  'projects',
  'tenant',
  'tenants',
]);

/**
 The shortest number a provider gives a project or an account.
 */
const SHORTEST_ACCOUNT_NUMBER = 5;

/**
 Whether a line names a project, an account or a tenant in words.
 
 @param line - one line of the text being scanned
 
 @returns whether one of its words is such a name

 @example
 ```ts
 holdsAProjectOrAccountWord('the account number 7654321 billed it'); // true
 holdsAProjectOrAccountWord('the machine stood in BHS5');            // false
 ```
 */
export function holdsAProjectOrAccountWord(line: string,): boolean {
  return tokensIn(line,).some(function isAProjectWord(token,) {
    return PROJECT_OR_ACCOUNT_WORDS.has(token.text.toLowerCase(),);
  },);
}

/**
 The letters and the provider's own name an account handle carries, and how many
 digits stand between them.
 */
const ACCOUNT_HANDLE_LETTERS = 2;
const ACCOUNT_HANDLE_SHORTEST_NUMBER = 4;
const ACCOUNT_HANDLE_LONGEST_NUMBER = 6;
const ACCOUNT_HANDLE_END = 'ovh';

/**
 Whether a word is an account handle of the provider's own shape, as `zz12345-ovh`
 written with a hyphen is.
 
 @param text - one word of a line
 
 @returns whether it is two letters, four to six digits, and the provider's name

 @example
 ```ts
 looksLikeAnAccountHandle({ text: 'zz-12345-ovh' }); // true
 looksLikeAnAccountHandle({ text: 'zz-1234-ovh' });  // true
 ```
 */
function looksLikeAnAccountHandle({
  text,
}: {
  readonly text: string;
},): boolean {
  /**
   The handle's three parts, split at its two hyphens.
   */
  const parts = text.split('-',);
  if (parts.length !== 3) return false;
  const [lettersPart, numberPart, endPart,] = parts;
  if ((lettersPart === undefined) || (numberPart === undefined) || (endPart === undefined))
    return false;
  if (lettersPart.length !== ACCOUNT_HANDLE_LETTERS) return false;
  for (const character of lettersPart) {
    /**
     The character lowercased, so `ZZ-` is no handle.
     */
    const lower = character.toLowerCase();
    if ((lower !== character) || (lower < 'a') || (lower > 'z')) return false;
  }
  if ((numberPart.length < ACCOUNT_HANDLE_SHORTEST_NUMBER)
    || (numberPart.length > ACCOUNT_HANDLE_LONGEST_NUMBER)) return false;
  for (const character of numberPart) {
    if (!isAsciiDigit(character,)) return false;
  }
  return endPart === ACCOUNT_HANDLE_END;
}

/**
 Whether a word is a number long enough to be a project's or an account's.
 
 @param text - one word of a line
 
 @returns whether it is digits only and at least five of them

 @example
 ```ts
 looksLikeAnAccountNumber({ text: '7654321' }); // true
 looksLikeAnAccountNumber({ text: '22' });      // false
 ```
 */
function looksLikeAnAccountNumber({
  text,
}: {
  readonly text: string;
},): boolean {
  if (text.length < SHORTEST_ACCOUNT_NUMBER) return false;
  for (const character of text) {
    if (!isAsciiDigit(character,)) return false;
  }
  return true;
}

/**
 Whether a line holds a project's or an account's own identifier, in either of the
 two shapes a provider writes one in: its handle, or a number the line names.
 
 @param line - one line of the text being scanned
 
 @returns whether one of its words is such an identifier

 @example
 ```ts
 holdsAProjectOrAccountShape('the account zz-12345-ovh billed it'); // true
 holdsAProjectOrAccountShape('the machine stood in BHS5');          // false
 ```
 */
export function holdsAProjectOrAccountShape(line: string,): boolean {
  /**
   Whether the line names a project or an account, which a bare number needs
   before it can be one.
   */
  const named = holdsAProjectOrAccountWord(line,);
  return tokensIn(line,).some(function isAProjectIdentifier(token,) {
    if (looksLikeAnAccountHandle({ text: token.text, },)) return true;
    return named && looksLikeAnAccountNumber({ text: token.text, },);
  },);
}

//endregion A project or an account

//region Key material

/**
 The names a key's own digest is written under, which is followed by the digest.
 */
const FINGERPRINT_DIGEST_NAMES: readonly string[] = [
  'SHA256:',
  'MD5:',
];

/**
 The key types whose public material is written after the type and one space.
 */
const PUBLIC_KEY_TYPE_PREFIXES: readonly string[] = [
  'ecdsa-sha2-',
  'sk-ecdsa-sha2-',
  'sk-ssh-ed25519@',
  'ssh-dss ',
  'ssh-ed25519 ',
  'ssh-rsa ',
];

/**
 The fewest characters of a digest or of key material a line must carry, which
 separates a key from the word a key is named by.
 */
const SHORTEST_KEY_MATERIAL = 20;

/**
 The two halves of the line a private key's own file starts and ends its header
 with, which only a private key writes down.
 */
const PRIVATE_KEY_HEADER_START = '-----BEGIN ';
const PRIVATE_KEY_HEADER_END = 'PRIVATE KEY-----';

/**
 The prefix and the suffix length of the name a run gives the key it makes for one
 machine, which a branch may not carry because the key is alive with the machine.
 */
const EPHEMERAL_KEY_PREFIX = 'ephemeral-';
const EPHEMERAL_SUFFIX_LENGTH = 8;

/**
 Whether a character is base64, which a digest and key material are written in.
 
 @param character - one character
 
 @returns whether it is a letter, a digit, `+`, `/`, `=` or `:`

 @example
 ```ts
 isBase64('A'); // true
 isBase64(' '); // false
 ```
 */
function isBase64(character: string,): boolean {
  return extendsALabel(character,)
    || ('+/=:'.includes(character,));
}

/**
 How many characters of a digest or of key material start at a position.
 
 @param args - the line to read, and where the material may start
 
 @returns the length of the run of base64 characters from that position

 @example
 ```ts
 lengthOfMaterialRunAt({ line: 'SHA256:AbCd', from: 7 }); // 4
 ```
 */
function lengthOfMaterialRunAt({
  from,
  line,
}: {
  readonly from: number;
  readonly line: string;
},): number {
  /* The IIFE keeps the read cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function count(): number {
    /**
     Read cursor over the material, advancing to the line's end at most.
     */
    let index = from;
    while ((index < line.length) && isBase64(line.charAt(index,),)) index += 1;
    return index - from;
  })();
}

/**
 Whether a word carries the name of a key a run made for one machine.
 
 @param text - one word of a line, without the periods that end it
 
 @returns whether it is the prefix and eight hexadecimal digits

 @example
 ```ts
 looksLikeAnEphemeralKeyName({ text: 'ephemeral-0a1b2c3d' }); // true
 looksLikeAnEphemeralKeyName({ text: 'ephemeral-0a1b' });     // false
 ```
 */
function looksLikeAnEphemeralKeyName({
  text,
}: {
  readonly text: string;
},): boolean {
  /**
   The word lowercased, so one comparison covers the case a name is written in.
   */
  const lower = text.toLowerCase();
  if (!lower.startsWith(EPHEMERAL_KEY_PREFIX,)) return false;
  /**
   The eight characters the name's number stands in.
   */
  const suffix = lower.slice(EPHEMERAL_KEY_PREFIX.length,);
  if (suffix.length !== EPHEMERAL_SUFFIX_LENGTH) return false;
  for (const character of suffix) {
    if (!isHexDigit(character,)) return false;
  }
  return true;
}

/**
 Whether a line holds a key: its material, its fingerprint, a private key's own
 header, or the name of the key a run made for one machine.
 
 @param line - one line of the text being scanned
 
 @returns whether the line carries a key or a key's name

 @example
 ```ts
 holdsKeyMaterial('the key was ephemeral-0a1b2c3d'); // true
 holdsKeyMaterial('the guest only takes ssh-ed25519 keys'); // false
 ```
 */
export function holdsKeyMaterial(line: string,): boolean {
  if (line.includes(PRIVATE_KEY_HEADER_START,)
    && line.includes(PRIVATE_KEY_HEADER_END,)) return true;
  for (const digestName of FINGERPRINT_DIGEST_NAMES) {
    /**
     Where the digest's name stands, or -1 when the line names no such digest.
     */
    const at = line.indexOf(digestName,);
    if ((at >= 0)
      && (lengthOfMaterialRunAt({
        from: at + digestName.length,
        line,
      },) >= SHORTEST_KEY_MATERIAL)) return true;
  }
  for (const typePrefix of PUBLIC_KEY_TYPE_PREFIXES) {
    /**
     Where the key type stands, or -1 when the line names no such type.
     */
    const at = line.indexOf(typePrefix,);
    if ((at >= 0)
      && (lengthOfMaterialRunAt({
        from: at + typePrefix.length,
        line,
      },) >= SHORTEST_KEY_MATERIAL)) return true;
  }
  return tokensIn(line,).some(function isAKeyName(token,) {
    return looksLikeAnEphemeralKeyName({
      text: withoutTrailingDots(token.text,),
    },);
  },);
}

//endregion Key material

//region The labels of a listing

/**
 Whether a line names one of the machines a listing holds.
 
 A name counts when it stands unbroken: the characters at either end of it may be
 punctuation, a path separator or a hyphen, but never a letter or a digit, so
 `zz-live-one-guest-build.log` names the machine `zz-live-one` while `zz-live-onex`
 and `zz-live-one2` name another.
 
 @param args - the line to read, and every name the live listing holds
 
 @returns whether one of those names stands in the line

 @example
 ```ts
 holdsALiveName({ line: 'it answered', names: ['zz-live-one'] });            // false
 holdsALiveName({ line: 'zz-live-one-guest-build.log', names: ['zz-live-one'] }); // true
 ```
 */
export function holdsALiveName({
  line,
  names,
}: {
  readonly line: string;
  readonly names: readonly string[];
},): boolean {
  return names.some(function standsInTheLine(name,) {
    return holdsAnUnbrokenOccurrence({
      line,
      name,
    },);
  },);
}

/**
 Whether one name stands unbroken somewhere in a line.
 
 @param args - the line to read, and the name to look for
 
 @returns whether an occurrence of the name has neither a letter nor a digit
 beside it

 @example
 ```ts
 holdsAnUnbrokenOccurrence({ line: 'zz-live-onex', name: 'zz-live-one' }); // false
 ```
 */
function holdsAnUnbrokenOccurrence({
  line,
  name,
}: {
  readonly line: string;
  readonly name: string;
},): boolean {
  if (name.length === 0) return false;
  /* The IIFE keeps the search cursor out of this function's own scope: a `let` at
     a function's root is what `no-function-root-let` refuses. */
  return (function search(): boolean {
    /**
     Where the next search starts, which advances past every occurrence that a
     letter or a digit continues.
     */
    let from = 0;
    while (from <= (line.length - name.length)) {
      /**
       Where the name stands next, or -1 when it stands nowhere else.
       */
      const at = line.indexOf(
        name,
        from,
      );
      if (at < 0) return false;
      /**
       The characters at either end of the occurrence, empty at either end of the
       line.
       */
      const before = (at === 0) ? '' : line.charAt(at - 1,);
      const after = line.charAt(at + name.length,);
      if ((!extendsALabel(before,)) && (!extendsALabel(after,))) return true;
      from = at + 1;
    }
    return false;
  })();
}

//endregion The labels of a listing
