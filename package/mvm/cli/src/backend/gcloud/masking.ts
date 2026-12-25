/**
 Masking what a `gcloud` command prints: provider links, addresses, UUIDs,
 numeric identifiers, account names and tokens out, and the project id reduced
 to its first two characters and an ellipsis, as `bl...`.

 Machine names beginning `mvm-`, zone names and machine type names stay readable
 so a diagnostic names what it is about, and the project id is masked wherever
 it appears, bare or inside a resource path.

 @module
 */

import { excerptOfCommandOutput, } from '../command-output-excerpt.ts';

//region Constants

/**
 How many groups an IPv4 address has.
 */
const IPV4_GROUP_COUNT = 4;

/**
 Longest one decimal group of an IPv4 address, in digits.
 */
const IPV4_GROUP_MAX_DIGITS = 3;

/**
 How many colons a token needs at least to be read as an IPv6 address.
 */
const IPV6_MIN_COLONS = 2;

/**
 How many colons a token without a hexadecimal letter or `::` needs to be read
 as an IPv6 address, which keeps a clock time like `12:30:45` unmasked.
 */
const IPV6_MIN_COLONS_WITHOUT_MARKER = 3;

/**
 Shortest run of hexadecimal digits read as a UUID or digest.
 */
const HEX_IDENTIFIER_LENGTH = 32;

/**
 Length of a hyphenated UUID.
 */
const HYPHENATED_UUID_LENGTH = 36;

/**
 Shortest run of decimal digits read as a provider's numeric identifier.
 */
const NUMERIC_IDENTIFIER_MIN_DIGITS = 10;

/**
 Shortest opaque token read as a provider identifier or token.
 */
const OPAQUE_TOKEN_MIN_LENGTH = 32;

/**
 Prefix of project resource paths maskable as one token's project segment.
 */
const PROJECT_PATH_PREFIX = 'projects/';

/**
 Prefix of mvm's own machine names, which stay unmasked.
 */
const MVM_NAME_PREFIX = 'mvm-';

//endregion Constants

//region Character tests

/**
 Whether `c` is a hexadecimal digit.

 @param c - character to inspect

 @returns whether `c` is `0`-`9`, `a`-`f` or `A`-`F`
 */
function isHexDigit(c: string,): boolean {
  return ((c >= '0') && (c <= '9'))
    || ((c >= 'a') && (c <= 'f'))
    || ((c >= 'A') && (c <= 'F'));
}

/**
 Whether `c` is a decimal digit.

 @param c - character to inspect

 @returns whether `c` is `0`-`9`
 */
function isDecimalDigit(c: string,): boolean {
  return (c >= '0') && (c <= '9');
}

/**
 Whether `c` is an ASCII letter.

 @param c - character to inspect

 @returns whether `c` is `a`-`z` or `A`-`Z`
 */
function isAsciiLetter(c: string,): boolean {
  return ((c >= 'a') && (c <= 'z')) || ((c >= 'A') && (c <= 'Z'));
}

/**
 Whether `c` is a character a provider identifier is made of: an ASCII letter,
 decimal digit, hyphen, underscore or dot.

 @param c - character to inspect

 @returns whether `c` is allowed in an opaque provider token
 */
function isOpaqueIdentifierChar(c: string,): boolean {
  return isAsciiLetter(c,)
    || isDecimalDigit(c,)
    || (c === '-')
    || (c === '_')
    || (c === '.');
}

/**
 Whether `c` separates words in a line of command output.

 @param c - character to inspect

 @returns whether `c` is whitespace or punctuation that ends a token
 */
function isTokenSeparator(c: string,): boolean {
  return (c === ' ')
    || (c === '\t')
    || (c === '\n')
    || (c === '\r')
    || (c === '"')
    || (c === '\'')
    || (c === '(')
    || (c === ')')
    || (c === ',')
    || (c === ';')
    || (c === '<')
    || (c === '>')
    || (c === '[')
    || (c === ']')
    || (c === '{')
    || (c === '}');
}

//endregion Character tests

//region Shapes

/**
 Whether a token has the four decimal groups of an IPv4 address.

 @param token - one token of output

 @returns whether the token is an IPv4 address

 @example
 ```ts
 looksLikeAnIpv4('203.0.113.7'); // true
 looksLikeAnIpv4('18.2'); // false
 ```
 */
function looksLikeAnIpv4(token: string,): boolean {
  /**
   Dot-separated groups of the token.
   */
  const groups = token.split('.',);
  if (groups.length !== IPV4_GROUP_COUNT)
    return false;
  return groups.every(function validGroup(group,) {
    return (group.length > 0)
      && (group.length <= IPV4_GROUP_MAX_DIGITS)
      && group.split('',)
        .every(isDecimalDigit,);
  },);
}

/**
 Whether a token has the hexadecimal letters, `::` or colon count of an IPv6
 address.

 @param token - one token of output

 @returns whether the token is an IPv6 address

 @example
 ```ts
 looksLikeIpv6('2001:db8::1'); // true
 looksLikeIpv6('12:30:45'); // false
 ```
 */
function looksLikeIpv6(token: string,): boolean {
  /**
   Characters of the token.
   */
  const chars = token.split('',);
  if (!chars.every(function addressChar(c,) {
    return isHexDigit(c,) || (c === ':')
      || (c === '.');
  },)) {
    return false;
  }
  /**
   How many colons the token carries.
   */
  const colons = token.split(':',)
    .length
    - 1;
  if (colons < IPV6_MIN_COLONS)
    return false;
  /**
   Whether the token carries a hexadecimal letter.
   */
  const hasHexLetter = chars.some(function lowerHexLetter(c,) {
    return (c >= 'a') && (c <= 'f');
  },);
  return token.includes('::',) || hasHexLetter
    || (colons >= IPV6_MIN_COLONS_WITHOUT_MARKER);
}

/**
 Whether a token is a UUID, a 32-digit hexadecimal identifier or a digest.

 @param token - one token of output

 @returns whether the token is a hexadecimal identifier

 @example
 ```ts
 looksLikeUuid('123e4567-e89b-12d3-a456-426614174000'); // true
 looksLikeUuid('running'); // false
 ```
 */
function looksLikeUuid(token: string,): boolean {
  if ((token.length !== HEX_IDENTIFIER_LENGTH) && (token.length !== HYPHENATED_UUID_LENGTH))
    return false;
  return token.split('',)
    .every(function uuidChar(c,) {
      return isHexDigit(c,) || (c === '-');
    },);
}

/**
 Whether a token is a run of decimal digits long enough to be a provider's
 numeric identifier.

 @param token - one token of output

 @returns whether the token is a numeric identifier

 @example
 ```ts
 looksLikeNumericIdentifier('1234567890123456789'); // true
 looksLikeNumericIdentifier('2026'); // false
 ```
 */
function looksLikeNumericIdentifier(token: string,): boolean {
  if (token.length < NUMERIC_IDENTIFIER_MIN_DIGITS)
    return false;
  return token.split('',)
    .every(isDecimalDigit,);
}

/**
 Whether a token is a long opaque provider token: at least 32 characters of the
 identifier alphabet with both a letter and a digit, and not an mvm machine name.

 @param token - one token of output

 @returns whether the token is a long opaque identifier

 @example
 ```ts
 looksLikeOpaqueToken('ya29.a0AfH6SMBexampleLongTokenValue012345');
 ```
 */
function looksLikeOpaqueToken(token: string,): boolean {
  if (token.length < OPAQUE_TOKEN_MIN_LENGTH)
    return false;
  if (token.startsWith(MVM_NAME_PREFIX,))
    return false;
  /**
   Characters of the token.
   */
  const chars = token.split('',);
  if (!chars.every(isOpaqueIdentifierChar,))
    return false;
  return chars.some(isAsciiLetter,) && chars.some(isDecimalDigit,);
}

/**
 Reduces a project id to its masked form: its first two characters and an
 ellipsis, as `bl...`.

 @param project - project id to mask

 @returns the masked form

 @example
 ```ts
 shortProjectForm('blue-example-project'); // 'bl...'
 ```
 */
export function shortProjectForm(project: string,): string {
  if (project === '')
    return '';
  return `${project.slice(
    0,
    2,
  )}...`;
}

/**
 Whether one token has a shape masked whole: an address, a UUID or digest, a
 numeric provider identifier, an email or a long opaque token.

 @param token - one token of output

 @returns whether the token is masked whole

 @example
 ```ts
 looksMaskedWhole('203.0.113.7'); // true
 looksMaskedWhole('running'); // false
 ```
 */
function looksMaskedWhole(token: string,): boolean {
  return looksLikeAnIpv4(token,)
    || looksLikeIpv6(token,)
    || looksLikeUuid(token,)
    || looksLikeNumericIdentifier(token,)
    || looksLikeOpaqueToken(token,)
    || (token.includes('@',) && token.includes('.',));
}

//endregion Shapes

//region Masking

/**
 Replaces what looks like a provider's link, address, identifier or account in
 one line of the command's output with `<masked>`, and every occurrence of the
 project id with its masked form.

 The scanner makes one linear pass over the text: URLs are masked whole, every
 other token is masked when it has an address, UUID, email, numeric identifier
 or long opaque token shape, and the project id is reduced to its first two
 characters and an ellipsis wherever it appears.

 Every message that quotes the command takes its words from here, so a long text
 is also cut to its two ends here ({@link excerptOfCommandOutput}), after masking.
 What matches words in a command's output reads the streams themselves.

 @param project - project id to mask, or empty text when none is known

 @param text - text the command printed

 @returns the same text with such tokens masked, a long one cut to its ends

 @example
 ```ts
 maskGcloudText({ project: 'blue-example', text: 'error near 203.0.113.7 in blue-example' });
 // 'error near <masked> in bl...'
 ```
 */
export function maskGcloudText({
  project,
  text,
}: {
  readonly project?: string;
  readonly text: string;
},): string {
  /**
   Project id as the local value, empty when the caller knew none.
   */
  const projectId = project ?? '';
  /**
   Masked form of the project id.
   */
  const shortProject = shortProjectForm(projectId,);
  return excerptOfCommandOutput((function scan(): string {
    /**
     Text being accumulated.
     */
    const out: string[] = [];
    /**
     Scan cursor over `text`.
     */
    let index = 0;
    while (index < text.length) {
      /**
       Tail of the text from the cursor, tested for the two URL schemes.
       */
      const rest = text.slice(index,);
      if (rest.startsWith('https://',) || rest.startsWith('http://',)) {
        index += rest.startsWith('https://',) ? 'https://'.length : 'http://'.length;
        while ((index < text.length) && (!isTokenSeparator(text.charAt(index,),)))
          index += 1;
        out.push('<masked>',);
        continue;
      }
      /**
       Character at the cursor.
       */
      const c = text.charAt(index,);
      if (isTokenSeparator(c,)) {
        out.push(c,);
        index += 1;
        continue;
      }
      /**
       Start of the token at the cursor.
       */
      const start = index;
      while ((index < text.length) && (!isTokenSeparator(text.charAt(index,),)))
        index += 1;
      /**
       Token itself.
       */
      const token = text.slice(
        start,
        index,
      );
      if (token.startsWith(PROJECT_PATH_PREFIX,)) {
        /**
         Project id the path names, for a caller that knew none, and the rest of the path.
         */
        const [
          named = '',
          ...segments
        ] = token.slice(PROJECT_PATH_PREFIX.length,)
          .split('/',);
        out.push((projectId === '')
          ? [
            `${PROJECT_PATH_PREFIX}${shortProjectForm(named,)}`,
            ...segments,
          ].join('/',)
          : token.split(projectId,)
            .join(shortProject,),);
        continue;
      }
      if (looksMaskedWhole(token,)) {
        out.push('<masked>',);
        continue;
      }
      out.push((projectId === '') ? token : token.split(projectId,)
        .join(shortProject,),);
    }
    return out.join('',);
  })(),);
}

//endregion Masking
