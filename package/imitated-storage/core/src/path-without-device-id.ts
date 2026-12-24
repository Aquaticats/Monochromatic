/**
 Cuts the block device's long identifier out of a path, so that the counts of two runs can be put side by side.

 This file imports nothing: the guest of the imitated storage run gets this folder alone.

 @packageDocumentation
 */

/**
 Hexadecimal digits in the identifier's first part.
 */
const HEX_DIGITS = 16;

/**
 What stands in place of the identifier.
 */
const PLACEHOLDER = '-<device>';

/**
 Gives where the identifier that begins at a dash ends, as in `-0123456789abcdef-42.1`: the dash, the hexadecimal
 digits, a dash, a digit, and then every digit or point.

 @param path - path to look in

 @param at - where the dash stands

 @returns index after the identifier, or `at` itself when none begins there
 */
function identifierEnd({
  path,
  at,
}: {
  readonly path: string;
  readonly at: number
},): number {
  /**
   Where the second dash has to stand.
   */
  const dash = at + 1
    + HEX_DIGITS;
  /**
   What should be the hexadecimal digits.
   */
  const hex = path.slice(
    at + 1,
    dash,
  );
  if ((hex.length !== HEX_DIGITS) || (!Array.from(hex,)
    .every(function isHex(character,): boolean {
      return '0123456789abcdef'.includes(character,);
    },))
    || (path.charAt(dash,) !== '-'))
    return at;
  for (let end = dash + 1;; end += 1) {
    /**
     Character that may still belong to the identifier.
     */
    const character = path.charAt(end,);
    /**
     Whether it does: the first has to be a digit, the later ones may be points.
     */
    const belongs = (character !== '')
      && (end === (dash
        + 1) ? '0123456789' : '0123456789.').includes(character,);
    if (!belongs)
      return end === (dash
        + 1) ? at : end;
  }
}

/**
 Puts a placeholder where the first device identifier of a path stands.

 @param path - path the program forced to the disk

 @returns the path, unchanged when it holds no identifier

 @example
 ```ts
 withoutDeviceId('/mnt/d/home/levels-0123456789abcdef-1.db',);
 ```
 */
export function withoutDeviceId(path: string,): string {
  for (let at = path.indexOf('-',); at !== (-1); at = path.indexOf(
    '-',
    at + 1,
  )) {
    /**
     Where an identifier beginning here ends; the dash itself when none does.
     */
    const end = identifierEnd({
      path,
      at,
    },);
    if (end !== at)
      return `${path.slice(
        0,
        at,
      )}${PLACEHOLDER}${path.slice(end,)}`;
  }
  return path;
}
