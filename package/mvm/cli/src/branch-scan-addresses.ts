/**
 The addresses a line names: a version-4 or a version-6 address, unless it stands
 in a range that reaches nothing.

 A range that reaches nothing is the whole of what this reader excuses: a private,
 loopback, link-local, shared or documentation address, the benchmarking range, the
 two blocks a protocol assigns to no machine, and everything multicast or reserved.
 Those are the values a person writes when a value must stay a placeholder, so a
 branch may carry them, and an address outside them names a machine somebody can
 reach.

 @module
 */

import {
  isAsciiDigit,
  isHexDigit,
  tokensIn,
  withoutTrailingDots,
} from './branch-scan-characters.ts';

//region Version-4 addresses

/**
 How many dotted groups a version-4 address has.
 */
const IPV4_GROUP_COUNT = 4;

/**
 The largest number one dotted group may hold.
 */
const IPV4_HIGHEST_GROUP = 255;

/**
 The most digits one dotted group may hold.
 */
const IPV4_LONGEST_GROUP = 3;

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
 The first group of `172.16.0.0/12`, a private network.
 */
const PRIVATE_CLASS_B_FIRST_GROUP = 172;

/**
 The second group `172.16.0.0/12` starts at.
 */
const PRIVATE_CLASS_B_FIRST_SECOND_GROUP = 16;

/**
 The second group `172.16.0.0/12` ends at.
 */
const PRIVATE_CLASS_B_LAST_SECOND_GROUP = 31;

/**
 The first group of `192.168.0.0/16`, a private network.
 */
const PRIVATE_CLASS_C_FIRST_GROUP = 192;

/**
 The second group `192.168.0.0/16` carries.
 */
const PRIVATE_CLASS_C_SECOND_GROUP = 168;

/**
 The first group of `169.254.0.0/16`, the link-local range a machine gives itself.
 */
const LINK_LOCAL_FIRST_GROUP = 169;

/**
 The second group `169.254.0.0/16` carries.
 */
const LINK_LOCAL_SECOND_GROUP = 254;

/**
 The first group of `100.64.0.0/10`, the range carriers share.
 */
const SHARED_FIRST_GROUP = 100;

/**
 The second group `100.64.0.0/10` starts at.
 */
const SHARED_FIRST_SECOND_GROUP = 64;

/**
 The second group `100.64.0.0/10` ends at.
 */
const SHARED_LAST_SECOND_GROUP = 127;

/**
 The first group from which every address is multicast or reserved, and so names
 no machine.
 */
const MULTICAST_AND_ABOVE_FIRST_GROUP = 224;

/**
 The starts of every range a placeholder uses: the three documentation ranges, the
 two benchmarking ranges, and the two three-group blocks a protocol assigns.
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
  if (group.length === 0) return false;
  if (group.length > IPV4_LONGEST_GROUP) return false;
  for (const character of group) {
    if (!isAsciiDigit(character,)) return false;
  }
  return Number(group,) <= IPV4_HIGHEST_GROUP;
}

/**
 Whether a character may stand in a run of a version-4 address, which is a digit or
 a period between its groups.
 
 @param character - one character of a line
 
 @returns whether the run the reader stands in continues

 @example
 ```ts
 isAnAddressCharacter('.'); // true
 isAnAddressCharacter(':'); // false
 ```
 */
function isAnAddressCharacter(character: string,): boolean {
  return isAsciiDigit(character,) || (character === '.');
}

/**
 Whether an address's first two groups stand in a private, link-local, shared or
 reserved range.
 
 @param first - the first group as a number

 @param second - the second group as a number
 
 @returns whether the range reaches no machine somewhere

 @example
 ```ts
 isARangeThatReachesNothing({ first: 10, second: 0 });    // true
 isARangeThatReachesNothing({ first: 111, second: 222 }); // false
 ```
 */
function isARangeThatReachesNothing({
  first,
  second,
}: {
  readonly first: number;
  readonly second: number;
},): boolean {
  if (first === THIS_NETWORK_FIRST_GROUP) return true;
  if (first === LOOPBACK_FIRST_GROUP) return true;
  if (first === PRIVATE_CLASS_A_FIRST_GROUP) return true;
  if (first >= MULTICAST_AND_ABOVE_FIRST_GROUP) return true;
  if (first === PRIVATE_CLASS_B_FIRST_GROUP) {
    return (second >= PRIVATE_CLASS_B_FIRST_SECOND_GROUP)
      && (second <= PRIVATE_CLASS_B_LAST_SECOND_GROUP);
  }
  if (first === PRIVATE_CLASS_C_FIRST_GROUP) return second === PRIVATE_CLASS_C_SECOND_GROUP;
  if (first === LINK_LOCAL_FIRST_GROUP) return second === LINK_LOCAL_SECOND_GROUP;
  if (first === SHARED_FIRST_GROUP) {
    return (second >= SHARED_FIRST_SECOND_GROUP)
      && (second <= SHARED_LAST_SECOND_GROUP);
  }
  return false;
}

/**
 Whether a dotted word is an address outside every range a placeholder uses, which
 is the only kind this scan reports.
 
 @param text - a run of digits and periods from one line
 
 @returns whether it is four valid groups and reaches a machine somewhere

 @example
 ```ts
 isAnAddressToReport({ text: '203.0.113.9' }); // false: documentation
 isAnAddressToReport({ text: '10.0.0.5' });     // false: private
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
  /**
   The three groups whose numbers decide every range below.
   */
  const [firstGroup, secondGroup, thirdGroup,] = groups;
  if (firstGroup === undefined) return false;
  if (secondGroup === undefined) return false;
  if (thirdGroup === undefined) return false;
  /**
   Whether every group is a number a version-4 address may carry.
   */
  const isEveryGroupAnAddressGroup = groups.every(function isAGroup(group,) {
    return isAnAddressGroup(group,);
  },);
  if (!isEveryGroupAnAddressGroup) return false;
  /**
   The address's first three groups with the period that follows them, which is
   how the placeholder ranges are written down.
   */
  const start = `${firstGroup}.${secondGroup}.${thirdGroup}.`;
  /**
   Whether the address opens one of the ranges a placeholder uses.
   */
  const startsAPlaceholderRange = PLACEHOLDER_ADDRESS_STARTS.some(function startsARange(
    candidate,
  ) {
    return start.startsWith(candidate,);
  },);
  if (startsAPlaceholderRange) return false;
  /**
   The first group as a number.
   */
  const first = Number(firstGroup,);
  /**
   The second group as a number.
   */
  const second = Number(secondGroup,);
  return !isARangeThatReachesNothing({
    first,
    second,
  },);
}

/**
 Whether a line holds a version-4 address this scan reports.
 
 @param line - one line of the text being scanned
 
 @returns whether a run of digits and periods in it is such an address

 @example
 ```ts
 // Joined from its groups, so this file holds no address a scan reports.
 const answered = ['111', '222', '33', '44'].join('.');
 holdsIpv4Address(`it answered on ${answered}`); // true
 holdsIpv4Address('it answered on 203.0.113.9');  // false: a documentation range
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
       Character under the cursor.
       */
      const character = line.charAt(index,);
      /**
       The character before the run the cursor may start.
       */
      const before = (index === 0) ? '' : line.charAt(index - 1,);
      /**
       Whether the cursor stands where a run of a version-4 address may start.
       */
      const startsARun = isAsciiDigit(character,)
        && (!isAsciiDigit(before,))
        && (before !== '.');
      if (!startsARun) {
        index += 1;
        continue;
      }
      /**
       Inclusive start of the run of digits and periods the cursor stands in.
       */
      const start = index;
      while (index < line.length) {
        if (!isAnAddressCharacter(line.charAt(index,),)) break;
        index += 1;
      }
      /**
       The run the address stands in, without the periods a sentence ends it with.
       */
      const run = withoutTrailingDots(line.slice(
        start,
        index,
      ),);
      if (isAnAddressToReport({ text: run, },)) return true;
    }
    return false;
  })();
}

//endregion Version-4 addresses

//region Version-6 addresses

/**
 How many groups a version-6 address has with nothing compressed.
 */
const IPV6_GROUP_COUNT = 8;

/**
 The most characters one version-6 group may hold.
 */
const IPV6_LONGEST_GROUP = 4;

/**
 The place in a group where its second nibble stands.
 */
const SECOND_NIBBLE_INDEX = 1;

/**
 The place in a group where its third nibble stands.
 */
const THIRD_NIBBLE_INDEX = 2;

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
 The documentation range's first group.
 */
const DOCUMENTATION_IPV6_FIRST_GROUP = '2001';

/**
 The documentation range's second group.
 */
const DOCUMENTATION_IPV6_SECOND_GROUP = 'db8';

/**
 The opening of the unique-local range's first group, which spans `fc00::/7`.
 */
const UNIQUE_LOCAL_FIRST_GROUP_PREFIX = 'f';

/**
 The nibbles that may follow that opening in the unique-local range.
 */
const UNIQUE_LOCAL_SECOND_NIBBLES: ReadonlySet<string> = new Set([
  'c',
  'd',
]);

/**
 The opening of the link-local range's first group, which spans `fe80::/10`.
 */
const LINK_LOCAL_FIRST_GROUP_PREFIX = 'fe';

/**
 The nibbles that may follow that opening in the link-local range.
 */
const LINK_LOCAL_SECOND_NIBBLES: ReadonlySet<string> = new Set([
  '8',
  '9',
  'a',
  'b',
]);

/**
 The opening of the multicast range's first group.
 */
const MULTICAST_FIRST_GROUP_PREFIX = 'ff';

/**
 Whether a version-6 address's first two groups stand in a range that reaches
 nothing somewhere.
 
 @param firstGroup - the address's first group, lowercased

 @param secondGroup - the address's second group, lowercased
 
 @returns whether the address is loopback, unique-local, link-local,
 documentation or multicast

 @example
 ```ts
 isAVersionSixPlaceholder({ firstGroup: '2001', secondGroup: 'db8' });  // true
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
  if (firstGroup === DOCUMENTATION_IPV6_FIRST_GROUP) {
    return secondGroup === DOCUMENTATION_IPV6_SECOND_GROUP;
  }
  if (firstGroup.startsWith(LINK_LOCAL_FIRST_GROUP_PREFIX,)) {
    return LINK_LOCAL_SECOND_NIBBLES.has(firstGroup.charAt(THIRD_NIBBLE_INDEX,),);
  }
  if (firstGroup.startsWith(MULTICAST_FIRST_GROUP_PREFIX,)) return true;
  if (!firstGroup.startsWith(UNIQUE_LOCAL_FIRST_GROUP_PREFIX,)) return false;
  return UNIQUE_LOCAL_SECOND_NIBBLES.has(firstGroup.charAt(SECOND_NIBBLE_INDEX,),);
}

/**
 The part of a word the version-6 groups stand in, which is the whole word unless a
 mapped version-4 address ends it.
 
 @param lastColon - where the word's last colon stands, or -1 when it holds none

 @param text - one word of a line
 
 @returns the word up to and including its last colon, or the whole word

 @example
 ```ts
 // The mapped address is joined from its groups, so this file holds none.
 const mapped = ['f00d', ['111', '222', '33', '44'].join('.')].join(':');
 headOfAVersionSixAddress({ lastColon: 4, text: mapped }); // the mapped address's first group
 ```
 */
function headOfAVersionSixAddress({
  lastColon,
  text,
}: {
  readonly lastColon: number;
  readonly text: string;
},): string {
  if (lastColon === (-1)) return text;
  if (!text.includes('.',)) return text;
  return text.slice(
    0,
    lastColon + 1,
  );
}

/**
 Whether a version-6 address's written groups make the count an address needs.
 
 @param compressed - whether the word leaves groups out behind two colons

 @param groupCount - how many groups the word spells out, empty ones included
 
 @returns whether the count an address needs is the count the word has

 @example
 ```ts
 holdsTheGroupsAnAddressNeeds({ compressed: false, groupCount: 8 }); // true
 holdsTheGroupsAnAddressNeeds({ compressed: false, groupCount: 6 }); // false
 ```
 */
function holdsTheGroupsAnAddressNeeds({
  compressed,
  groupCount,
}: {
  readonly compressed: boolean;
  readonly groupCount: number;
},): boolean {
  if (compressed) return groupCount <= IPV6_GROUP_COUNT;
  return groupCount === IPV6_GROUP_COUNT;
}

/**
 Whether a word is a version-6 address this scan reports.
 
 @param text - one word of a line, without the periods that end it
 
 @returns whether it is a version-6 address outside every range that reaches
 nothing

 @example
 ```ts
 // Joined from its groups, so this file holds no address a scan reports.
 const answer = ['2a03', 'f00d', '1bad', 'c0de', '', '1'].join(':');
 looksLikeAGlobalVersionSixAddress({ text: answer });  // true
 looksLikeAGlobalVersionSixAddress({ text: 'fe80::1' }); // false
 ```
 */
function looksLikeAGlobalVersionSixAddress({
  text,
}: {
  readonly text: string;
},): boolean {
  /**
   The word's last colon, past which a version-4 address may stand in a mapped
   form whose own groups {@link holdsIpv4Address} reads.
   */
  const lastColon = text.lastIndexOf(':',);
  /**
   The part of the word the version-6 groups stand in.
   */
  const head = headOfAVersionSixAddress({
    lastColon,
    text,
  },);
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
  if (!holdsTheGroupsAnAddressNeeds({
    compressed,
    groupCount: groups.length,
  },)) return false;
  /**
   Whether the word leaves out every group before its own, which is how a
   loopback, unspecified or mapped address is written.
   */
  const startsWithTheCompression = head.startsWith(IPV6_COMPRESSION,);
  /**
   Whether the address spells out so few groups that it cannot name a machine.
   */
  const spellsFewGroups = written.length <= IPV6_FEWEST_INTERESTING_GROUPS;
  if (startsWithTheCompression && spellsFewGroups) return false;
  if (everyGroupIsZero(groups,)) return false;
  /**
   The address's first group, which decides the range it stands in.
   */
  const [firstGroup, secondGroup,] = written;
  if (firstGroup === undefined) return false;
  return !isAVersionSixPlaceholder({
    firstGroup: firstGroup.toLowerCase(),
    secondGroup: (secondGroup ?? '').toLowerCase(),
  },);
}

/**
 Whether every group a word spells out is zero, which is the unspecified address
 however it is written: `::` and `0::` name the same one, and neither reaches a
 machine.
 
 A control-group path's own line begins `0::`, so a file that reads one carries
 this shape without naming any address.

 @param groups - the word's groups, empty ones included
 
 @returns whether the word spells at least one group and every one of them is zero

 @example
 ```ts
 everyGroupIsZero(['0', '', '']);                  // true
 everyGroupIsZero(['0', '', '1']);                 // false
 everyGroupIsZero(['2a03', 'f00d', '', '1']);      // false
 ```
 */
function everyGroupIsZero(groups: readonly string[],): boolean {
  /**
   The groups the word spells out, which are the ones holding characters.
   */
  const written = groups.filter(function isWritten(group,) {
    return group.length > 0;
  },);
  return (written.length > 0)
    && written.every(function isZero(group,) {
      return Array
        .from(group,)
        .every(function isZeroDigit(character,) {
          return character === '0';
        },);
    },);
}

/**
 Whether a line holds a version-6 address this scan reports.
 
 @param line - one line of the text being scanned
 
 @returns whether one of its words is such an address

 @example
 ```ts
 // Joined from its groups, so this file holds no address a scan reports.
 const answer = ['2a03', 'f00d', '1bad', 'c0de', '', '1'].join(':');
 holdsIpv6Address(`it answered on [${answer}]`); // true
 holdsIpv6Address('the step ended at 12:30:45');  // false
 ```
 */
export function holdsIpv6Address(line: string,): boolean {
  return tokensIn(line,)
    .some(function isAnAddress(token,) {
      /**
       The word without the periods a sentence ends it with.
       */
      const text = withoutTrailingDots(token.text,);
      return looksLikeAGlobalVersionSixAddress({ text, },);
    },);
}

//endregion Version-6 addresses
