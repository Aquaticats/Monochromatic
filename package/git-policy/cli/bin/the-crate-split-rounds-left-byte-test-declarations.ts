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
import { nonCodePiecesIn, } from './the-crate-split-rounds-left-comments-of-a-text.ts';
import {
  isNameCharacter,
  linesOf,
  wordsOf,
} from './the-crate-split-rounds-left-lines.ts';

//region The eight names, and the four bodies they answer

/**
 The eight names the four one-line byte tests are copied under, which debt ledger item 12 counts a hundred definitions of.
 */
export const BYTE_TEST_NAMES: readonly string[] = [
  'is_nul_byte',
  'is_nul',
  'is_line_feed_byte',
  'is_newline',
  'is_line_feed',
  'is_slash',
  'is_space_byte',
  'is_space',
];

/**
 The word a body's one expression is written after when it hands the answer back rather than standing as the body's tail
 expression.
 */
const RETURN = 'return';

/**
 The keyword that opens a declaration, and the characters a signature of one declaration never holds.
 */
const DECLARES = 'fn';

/**
 The characters a signature of one declaration never holds, each of which ends a declaration rather than writing one.
 */
const ENDS_A_SIGNATURE: readonly string[] = [
  ';',
  '}',
];

/**
 What one declaration's body is when it is exactly one call: the names of the path the call writes and the text it hands
 over.
 */
export type ByteTestCall = {
  /**
   The names of the path the call writes, the last of them the function it calls: `crate::foundation::the_bytes::is_slash`
   is four names.
   */
  readonly path: readonly string[];
  /**
   The text the call hands the function, which is the declaration's own parameter for the one shape this reading excuses.
   */
  readonly argument: string;
};

/**
 One declaration of one of the eight names, with the call its body holds when the body is one call.
 */
export type ByteTestDeclaration = {
  /**
   The name the declaration spells, one of `BYTE_TEST_NAMES`.
   */
  readonly name: string;
  /**
   The name of the first parameter the declaration takes, and the empty text for one that takes none.
   */
  readonly parameter: string;
  /**
   The call the body holds, absent when the body is anything else: a comparison of its own, several statements, or a body
   this reading cannot find.
   */
  readonly call?: ByteTestCall;
};

//endregion The eight names, and the four bodies they answer

//region Reading one text's declarations

/**
 One text with every piece of it that is not code replaced by a space, which is how a signature or a body is read as the
 code it holds.

 @param text - the text to read

 @returns the text with its comments and its literals blanked, one space for each piece

 @example
 ```ts
 const code = codeIn({ text: 'return *byte == b" "; // the space' });
 ```
 */
function codeIn({ text, }: {
  readonly text: string;
},): string {
  /**
   The code found so far.
   */
  let code = '';
  /**
   Where the reading goes on.
   */
  let at = 0;
  for (const piece of nonCodePiecesIn({ text, },)) {
    code += text.slice(
      at,
      piece.start,
    );
    code += ' ';
    at = piece.after;
  }
  return code + text.slice(at,);
}

/**
 Where the `{` that opens a declaration's body stands, or `-1` when the text holds none in code after that place.

 @param text - the whole source text

 @param from - the place the search starts at

 @returns the place of the first opening `{` that stands in code, and `-1` when the text holds none
 */
function bodyOpensAt({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number;
},): number {
  /**
   The pieces of this text that are not code, in the order the text writes them.
   */
  const pieces = nonCodePiecesIn({ text, },);
  /**
   Which piece the search is inside.
   */
  let piece = 0;
  for (let at = from; at < text.length; at += 1) {
    while ((piece < pieces.length) && (((pieces[piece]?.after) ?? 0) <= at))
      piece += 1;
    /**
     The piece standing at this place, when one begins here.
     */
    const here = pieces[piece];
    if ((here !== undefined) && (here.start <= at) && (at < here.after)) {
      at = here.after - 1;
      continue;
    }
    if (text.charAt(at,) === '{')
      return at;
  }
  return -1;
}

/**
 Where the `}` that closes a declaration's body stands, counting only the braces that stand in code.

 @param text - the whole source text

 @param open - the place of the body's opening `{`

 @returns the place of the closing `}`, and `-1` when the body is never closed
 */
function bodyClosesAt({
  text,
  open,
}: {
  readonly text: string;
  readonly open: number;
},): number {
  /**
   The pieces of this text that are not code, in the order the text writes them.
   */
  const pieces = nonCodePiecesIn({ text, },);
  /**
   Which piece the walk is inside.
   */
  let piece = 0;
  /**
   How many braces are open.
   */
  let held = 0;
  for (let at = open; at < text.length; at += 1) {
    while ((piece < pieces.length) && (((pieces[piece]?.after) ?? 0) <= at))
      piece += 1;
    /**
     The piece standing at this place, when one begins here.
     */
    const here = pieces[piece];
    if ((here !== undefined) && (here.start <= at) && (at < here.after)) {
      at = here.after - 1;
      continue;
    }
    /**
     The character at this place of the text.
     */
    const character = text.charAt(at,);
    if (character === '{')
      held += 1;
    if (character !== '}')
      continue;
    held -= 1;
    if (held === 0)
      return at;
  }
  return -1;
}

/**
 The names of one path, and nothing when the text is no path of names.

 @param text - the text to read

 @returns the names the path writes, in order, and `undefined` for text that is no such path
 */
function pathNamesIn({ text, }: {
  readonly text: string;
},): readonly string[] | undefined {
  /**
   The names the path writes.
   */
  const names = text.split('::',);
  for (const name of names) {
    if (name === '')
      return undefined;
    for (let index = 0; index < name.length; index += 1) {
      if (!isNameCharacter({
        line: name,
        index,
      },))
        return undefined;
    }
  }
  return names;
}

/**
 The call one expression holds, when the expression is exactly one call.

 @param expression - the body's one expression, with the `return` and the semicolon taken off

 @param parameter - the name of the declaration's own first parameter, which the call must hand over

 @returns the path the call writes and the text it hands over, and nothing when the expression is no such call
 */
function callIn({
  expression,
  parameter,
}: {
  readonly expression: string;
  readonly parameter: string;
},): ByteTestCall | undefined {
  if (!expression.endsWith(')',))
    return undefined;
  /**
   The place of the `(` that opens the call's argument list, which is the last `(` the argument's own parentheses are
   inside of.
   */
  let open = -1;
  /**
   How many parentheses the walk has closed without opening them.
   */
  let nested = 0;
  for (let at = expression.length - 2; at >= 0; at -= 1) {
    /**
     The character at this place of the expression.
     */
    const character = expression.charAt(at,);
    if (character === ')')
      nested += 1;
    else if (character === '(') {
      if (nested === 0) {
        open = at;
        break;
      }
      nested -= 1;
    }
  }
  if (open <= 0)
    return undefined;
  /**
   The text the call hands over, which is the declaration's own parameter and nothing else.
   */
  const argument = expression.slice(
    open + 1,
    -1,
  )
    .trim();
  if ((parameter === '') || (argument !== parameter))
    return undefined;
  /**
   The path the call writes.
   */
  const path = pathNamesIn({ text: expression.slice(
    0,
    open,
  )
    .trim(), },);
  if (path === undefined)
    return undefined;
  return {
    path,
    argument,
  };
}

/**
 The one call a declaration's body holds, when the body is exactly one expression and that expression is one call.

 A body of one expression is the shape the round that wrote the calls leaves: `return <call>;` or the call alone as the
 body's tail expression. A body that holds any other statement, a `let`, or a second expression, is no one call.

 @param body - the body's own text, between its braces

 @param parameter - the name of the declaration's own first parameter

 @returns the call, and nothing when the body is no one call
 */
function callOfBody({
  body,
  parameter,
}: {
  readonly body: string;
  readonly parameter: string;
},): ByteTestCall | undefined {
  /**
   The body's code, with its comments and literals blanked.
   */
  let expression = codeIn({ text: body, },)
    .trim();
  if (expression.startsWith(`${RETURN} `))
    expression = expression.slice(RETURN.length,)
      .trim();
  if (expression.endsWith(';'))
    expression = expression.slice(
      0,
      -1,
    )
      .trim();
  return callIn({
    expression,
    parameter,
  },);
}

/**
 The parameter name a declaration writes, read out of the code that stands between its `fn` and its body.

 @param signature - the code that stands before the body's opening `{`

 @returns the first parameter's name, and the empty text for a declaration that takes none
 */
function parameterIn({ signature, }: {
  readonly signature: string;
},): string {
  /**
   Where the parameter list opens.
   */
  const open = signature.indexOf('(',);
  /**
   Where that list closes.
   */
  const close = open === (-1) ? (-1) : signature.indexOf(
    ')',
    open,
  );
  if ((open === (-1)) || (close === (-1)))
    return '';
  /**
   Where the first parameter ends, which is its comma or the list's own closing parent.
   */
  const comma = signature.indexOf(
    ',',
    open,
  );
  /**
   The first parameter's text.
   */
  const first = signature.slice(
    open + 1,
    (comma === (-1)) || (comma > close) ? close : comma,
  )
    .trim();
  /**
   Where the parameter's own name ends, which is the colon that names its type.
   */
  const colon = first.indexOf(':',);
  if (colon <= 0)
    return '';
  /**
   The name, with the `mut` a binding may write before it taken off.
   */
  const name = first.slice(
    0,
    colon,
  )
    .trim();
  return name.startsWith('mut ')
    ? name.slice('mut '.length,)
    : name;
}

/**
 Whether one signature between a declaration's line and the `{` a body search found is that one declaration's.

 A signature of one declaration holds one `fn` and neither a `;` nor a `}`: the two characters end a declaration rather
 than write one, so text that holds either, or a second `fn`, between a declaration and the `{` found after it is no
 signature of that declaration, and the declaration reads no body.

 @param signature - the code of the text between the declaration's line and the `{`

 @returns true when the text is one declaration's signature
 */
function isOneSignature({ signature, }: {
  readonly signature: string;
},): boolean {
  for (const character of ENDS_A_SIGNATURE) {
    if (signature.includes(character,))
      return false;
  }
  return wordsOf({ line: signature, },)
    .filter(function isTheKeyword(word) {
      return word === DECLARES;
    },)
    .length === 1;
}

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
   The declarations found so far.
   */
  const declarations: ByteTestDeclaration[] = [];
  /**
   The place in the text where the line being read begins.
   */
  let lineStart = 0;
  for (const line of linesOf({ text, },)) {
    /**
     The names this line spells.
     */
    const words = wordsOf({ line, },);
    for (let index = 0; index < (words.length
      - 1); index += 1) {
      if ((words[index] !== DECLARES) || !BYTE_TEST_NAMES.includes(words[index + 1] ?? '',))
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
      const close = (open === (-1)) || !isOneSignature({ signature, },)
        ? (-1)
        : bodyClosesAt({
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
      const call = close === (-1) ? undefined : callOfBody({
        body: text.slice(
          open + 1,
          close,
        ),
        parameter,
      },);
      declarations.push(call === undefined
        ? {
          name: words[index + 1] ?? '',
          parameter,
        }
        : {
          name: words[index + 1] ?? '',
          parameter,
          call,
        },);
    }
    lineStart += line.length + 1;
  }
  return declarations;
}

//endregion Reading one text's declarations
