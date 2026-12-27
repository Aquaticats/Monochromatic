/**
 Reads a PowerShell variable or subexpression starting at a dollar sign.
 
 The caller learns the source spelling and whether a later character is part of
 the variable name, while a bare dollar stays literal text.
 
 @module
 */

import { readBalancedPowerShellGroup, } from './powershell-balanced-reading.ts';

//region Character classes

/**
 Characters a variable name continues with after its sigil.
 */
const VARIABLE_NAME_CHARACTERS: ReadonlySet<string> = new Set(
  'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_?^$:'.split('',),
);


//endregion Character classes

//region Variable reads

/**
 Reads a variable or subexpression starting at a dollar sign.
 
 @param source - whole source text
 
 @param dollarOffset - offset of the dollar sign
 
 @returns source spelling and end offset, or undefined when the dollar is literal text
 
 @example
 ```ts
 readVariableSource({ source: '$env:PATH', dollarOffset: 0 });
 ```
 */
export function readVariableSource({
  source,
  dollarOffset,
}: {
  readonly source: string;
  readonly dollarOffset: number;
},): { readonly source: string; readonly endOffset: number; } | undefined {
  /**
   Character after the dollar sign.
   */
  const next = source[dollarOffset + 1];
  if (next === undefined)
    return undefined;
  if (next === '(') {
    /**
     Balanced subexpression after the dollar sign.
     */
    const group = readBalancedPowerShellGroup({
      source,
      openOffset: dollarOffset + 1,
      openCharacter: '(',
      closeCharacter: ')',
    },);
    if (!group.ok)
      return undefined;
    return {
      source: source.slice(
        dollarOffset,
        group.endOffset,
      ),
      endOffset: group.endOffset,
    };
  }
  if (next === '{') {
    /**
     Offset of the closing brace of the braced variable name.
     */
    const closeOffset = source.indexOf('}', dollarOffset + 2,);
    if (closeOffset === (-1))
      return undefined;
    return {
      source: source.slice(
        dollarOffset,
        closeOffset + 1,
      ),
      endOffset: closeOffset + 1,
    };
  }
  if (!VARIABLE_NAME_CHARACTERS.has(next,))
    return undefined;
  /**
   Offset after the variable name.
   */
  let endOffset = dollarOffset + 2;
  while ((endOffset < source.length)
    && VARIABLE_NAME_CHARACTERS.has(source[endOffset] ?? '',)) {
    endOffset += 1;
  }
  return {
    source: source.slice(
      dollarOffset,
      endOffset,
    ),
    endOffset,
  };
}

//endregion Variable reads
