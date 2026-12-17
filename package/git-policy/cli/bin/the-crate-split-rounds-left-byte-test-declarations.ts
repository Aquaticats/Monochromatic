/**
 The declarations of the crate's one-line byte tests, read out of one source text: the name each declares, the parameter
 it takes, and the one call its body holds when the body is exactly one call.

 Debt ledger item 12 counts the eight names below: four one-line tests (`*byte == 0`, `b'\n'`, `b'/'`, `b' '`) copied
 under eight names, one hundred and four times in eighty-one files on 2026-12-08.

 A name is a declaration where a line spells `fn` and the name after it is one of the eight, which is how both a plain and
 a `pub fn` are written. A declaration inside a comment or a text literal is a declaration to this reading, which is what
 the reading has always counted and what keeps such text from hiding a copy: no body of code follows it, so it answers no
 call and counts against the round's done.

 A declaration's body is the `{` its own signature opens and the `}` that closes it, and only where the signature between
 them is one declaration's: a signature that holds a `;`, a `}` or a second `fn` belongs to no single declaration, and
 such a declaration reads no body at all. A call is read only where the body is one expression of the shape
 `crate::<module>::<name>(<the declaration's own parameter>)`, which is the shape the round that wrote the calls leaves and
 the one a reader of the crate can check without following an import.
 */

import {
  linesOf,
  wordsOf,
} from './the-crate-split-rounds-left-lines.ts';
import {
  type ByteTestDeclaration,
  BYTE_TEST_NAMES,
  DECLARES,
  codeIn,
  bodyOpensAt,
  bodyClosesAt,
  callOfBody,
  parameterIn,
  isOneSignature,
} from './the-crate-split-rounds-left-byte-test-declarations-the-code-regions.ts';

export {
  type ByteTestCall,
  type ByteTestDeclaration,
  BYTE_TEST_NAMES,
  codeIn,
} from './the-crate-split-rounds-left-byte-test-declarations-the-code-regions.ts';

//endregion Reading a declaration's signature, its parameter and its one call

//region Reading one text's declarations

/**
 Every declaration of one of the eight names one source text holds, in the order the text writes them.

 @param text - one source file's whole text

 @returns one declaration for each `fn` the text spells under one of the eight names

 @example
 ```ts
 const held = byteTestDeclarationsIn({ text: 'pub fn is_space(byte: &u8) -> bool {\n    return *byte == b\' \';\n}\n' });
 ```
 */
export function byteTestDeclarationsIn({ text, }: {
  readonly text: string;
},): readonly ByteTestDeclaration[] {
  /**
   The text's lines.
   */
  const lines = linesOf({ text, },);
  /**
   Where each line begins in the text, the first at its own start.
   */
  const starts: number[] = [0,];
  for (const line of lines)
    starts.push((starts.at(-1) ?? 0) + line.length
      + 1);
  /**
   The declarations found so far.
   */
  const declarations: ByteTestDeclaration[] = [];
  for (const [lineIndex, line] of lines.entries()) {
    /**
     Where this line begins in the text.
     */
    const lineStart = starts[lineIndex] ?? 0;
    /**
     The names this line spells.
     */
    const words = wordsOf({ line, },);
    for (let index = 0; index < (words.length
      - 1); index += 1) {
      if ((words[index] !== DECLARES) || (!BYTE_TEST_NAMES.includes(words[index + 1] ?? '',)))
        continue;
      /**
       Where a body opens after this declaration's line, and `-1` when no `{` stands in code after it.
       */
      const open = bodyOpensAt({
        text,
        from: lineStart,
      },);
      /**
       The code between this declaration's line and that `{`.
       */
      const signature = open === (-1) ? '' : codeIn({ text: text.slice(
        lineStart,
        open,
      ), },);
      /**
       Where that body closes, when the text between them is one declaration's signature.
       */
      const close = (open === (-1)) || (!isOneSignature({ signature, },)) ? (-1) : bodyClosesAt({
        text,
        open,
      },);
      /**
       The name of the parameter the declaration takes, which a call must hand over.
       */
      const parameter = close === (-1) ? '' : parameterIn({ signature, },);
      /**
       The one call the declaration's body holds, when the body is one call.
       */
      const call = close === (-1) ? {} : callOfBody({
        body: text.slice(
          open + 1,
          close,
        ),
        parameter,
      },);
      declarations.push(call.call === undefined ? {
        name: words[index + 1] ?? '',
        parameter,
      } : {
        name: words[index + 1] ?? '',
        parameter,
        call: call.call,
      },);
    }
  }
  return declarations;
}

//endregion Reading one text's declarations
