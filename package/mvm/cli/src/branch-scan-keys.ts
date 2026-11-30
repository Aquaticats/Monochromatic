/**
 The keys a line names: a key's own digest, the material of a public key, the
 header of a private one, and the name a run gave the key it made for one machine.

 A key is alive as long as the machine it reaches, and the provider holds its name,
 so a name in a branch is as much of a finding as the material itself.

 @module
 */

import {
  isBase64,
  isHexDigit,
  tokensIn,
  withoutTrailingDots,
} from './branch-scan-characters.ts';

//region The marks a key carries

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

/**
 The second half of a private key's own header, which no other line carries.
 */
const PRIVATE_KEY_HEADER_END = 'PRIVATE KEY-----';

/**
 The prefix and the number of characters after it of the name a run gives the key
 it makes for one machine.
 */
const EPHEMERAL_KEY_PREFIX = 'ephemeral-';

/**
 How many hexadecimal digits follow that prefix.
 */
const EPHEMERAL_SUFFIX_LENGTH = 8;

//endregion The marks a key carries

//region Reading them

/**
 How many characters of a digest or of key material start at a position.
 
 @param from - the position the material may start at

 @param line - the line to read
 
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
 // Joined from its parts, so this file holds no key's name.
 const name = ['ephemeral', '0a1b2c3d'].join('-');
 looksLikeAnEphemeralKeyName({ text: name });              // true
 looksLikeAnEphemeralKeyName({ text: 'ephemeral-0a1b' });  // false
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
   The characters the name's number stands in.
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
 // Joined from its parts, so this file holds no key's name.
 const name = ['ephemeral', '0a1b2c3d'].join('-');
 holdsKeyMaterial(`the key was ${name}`);                   // true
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
    if (at === (-1)) continue;
    /**
     How many characters of the digest follow its name.
     */
    const material = lengthOfMaterialRunAt({
      from: at + digestName.length,
      line,
    },);
    if (material >= SHORTEST_KEY_MATERIAL) return true;
  }
  for (const typePrefix of PUBLIC_KEY_TYPE_PREFIXES) {
    /**
     Where the key type stands, or -1 when the line names no such type.
     */
    const at = line.indexOf(typePrefix,);
    if (at === (-1)) continue;
    /**
     How many characters of the key's material follow its type.
     */
    const material = lengthOfMaterialRunAt({
      from: at + typePrefix.length,
      line,
    },);
    if (material >= SHORTEST_KEY_MATERIAL) return true;
  }
  return tokensIn(line,)
    .some(function isAKeyName(token,) {
      return looksLikeAnEphemeralKeyName({
        text: withoutTrailingDots(token.text,),
      },);
    },);
}

//endregion Reading them
