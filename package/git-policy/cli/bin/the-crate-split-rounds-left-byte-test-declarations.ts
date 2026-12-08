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
  type NonCodePiece,
  nonCodePiecesIn,
} from './the-crate-split-rounds-left-comments-of-a-text.ts';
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
 The keyword that opens a declaration.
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
 The character a body opens with, and the one it closes with.
 */
const OPENING = '{';

/**
 The character a body closes with.
 */
const CLOSING = '}';

/**
 What one declaration's body is when it is exactly one call: the names of the path the call writes, the last of them the
 function it calls.

 The call hands over the declaration's own parameter and nothing else, so the argument is not a field: a call that hands
 over anything else is no one line of this reading.
 */
export type ByteTestCall = {
  /**
   The names of the path the call writes: `crate::foundation::the_bytes::is_slash` is four names.
   */
  readonly path: readonly string[];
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

//region Reading the code and the braces of one text

/**
 One run of code between the pieces of a text that are not code.
 */
type CodeRegion = {
  /**
   Where the run starts.
   */
  readonly start: number;
  /**
   Where it ends, which is where the next piece begins or the text's own end.
   */
  readonly end: number;
};

/**
 The runs of code one text holds, in order, between its comments and its literals.

 @param text - the text to read

 @param pieces - the text's pieces that are not code, in the order the text writes them

 @returns one run for each stretch of code, the first before the first piece and the last after the last
 */
function codeRegionsIn({
  text,
  pieces,
}: {
  readonly text: string;
  readonly pieces: readonly NonCodePiece[];
},): readonly CodeRegion[] {
  /**
   Where each run starts, the code before the first piece being the first.
   */
  const starts = [
    0,
    ...pieces.map(function after(piece) {
      return piece.after;
    },),
  ];
  /**
   Where each run ends, which is where the piece after it begins.
   */
  const ends = [
    ...pieces.map(function before(piece) {
      return piece.start;
    },),
    text.length,
  ];
  return starts.map(function region(
    start,
    index
  ) {
    return {
      start,
      end: ends[index] ?? text.length,
    };
  },);
}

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
export function codeIn({ text, }: {
  readonly text: string;
},): string {
  /**
   The code read so far, and where the reading goes on.
   */
  const walked = nonCodePiecesIn({ text, },)
    .reduce(
    function between(
      walk: {
        readonly code: string;
        readonly at: number
      },
      piece,
    ) {
      return {
        code: `${walk.code}${text.slice(
          walk.at,
          piece.start,
        )} `,
        at: piece.after,
      };
    },
    {
      code: '',
      at: 0,
    },
    );
  return `${walked.code}${text.slice(walked.at,)}`;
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
   The runs of code this text holds.
   */
  const regions = codeRegionsIn({
    text,
    pieces: nonCodePiecesIn({ text, },),
  },);
  for (const region of regions) {
    if (region.end <= from)
      continue;
    /**
     Where this run's own `{` stands, when it holds one.
     */
    const at = text.indexOf(
      OPENING,
      Math.max(
        from,
        region.start,
      ),
    );
    if ((at !== (-1)) && (at < region.end))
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
   The characters of the code that stands after the body's opening brace, each with its own place in the text.
   */
  const characters = codeRegionsIn({
    text,
    pieces: nonCodePiecesIn({ text, },),
  },)
    .filter(function afterTheBrace(region) {
      return region.end > open;
    },)
    .flatMap(function charactersOf(region) {
      /**
       Where this run's code that stands after the brace begins.
       */
      const start = Math.max(
        open,
        region.start,
      );
      return Array.from(
        text.slice(
          start,
          region.end,
        ),
        function placed(
          character,
          index
        ) {
          return {
            at: start + index,
            character,
          };
        },
      );
    },);
  /**
   How many braces are open and where the body closed, which the walk answers once it read them all.
   */
  const closed = characters.reduce(
    function counted(
      held: {
        readonly depth: number;
        readonly close: number
      },
      one: {
        readonly at: number;
        readonly character: string
      },
    ) {
      if (held.close !== (-1))
        return held;
    /**
     How many braces are open after this character.
     */
      const depth = (held.depth + (one.character === OPENING ? 1 : 0)) - (one.character === CLOSING ? 1 : 0);
      return {
        depth,
        close: (one.character === CLOSING) && (depth === 0) ? one.at : (-1),
      };
    },
    {
      depth: 0,
      close: -1,
    },
  );
  return closed.close;
}

//endregion Reading the code and the braces of one text

//region Reading a declaration's signature, its parameter and its one call

/**
 The names of one path and whether the text is one.

 @param text - the text to read

 @returns the names the path writes, in order, and nothing when the text is no path of names
 */
function pathNamesIn({ text, }: {
  readonly text: string;
},): { readonly names?: readonly string[] } {
  /**
   The names the path writes.
   */
  const names = text.split('::',);
  for (const name of names) {
    if (name === '')
      return {};
    for (let index = 0; index < name.length; index += 1) {
      if (!isNameCharacter({
        line: name,
        index,
      },))
        return {};
    }
  }
  return { names, };
}

/**
 The call one expression holds, when the expression is exactly one call of the declaration's own parameter.

 @param expression - the body's one expression, with the `return` and the semicolon taken off

 @param parameter - the name of the declaration's own first parameter, which the call must hand over

 @returns the call, and nothing when the expression is no such call
 */
function callIn({
  expression,
  parameter,
}: {
  readonly expression: string;
  readonly parameter: string;
},): { readonly call?: ByteTestCall } {
  /**
   The closing of a call that hands over the declaration's parameter and nothing else.
   */
  const argument = `(${parameter})`;
  if ((parameter === '') || (!expression.endsWith(argument,)))
    return {};
  /**
   The names of the path the call writes before that closing.
   */
  const path = pathNamesIn({ text: expression.slice(
    0,
    -argument.length,
  )
    .trim(), },);
  return path.names === undefined ? {} : {
    call: { path: path.names, },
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
},): { readonly call?: ByteTestCall } {
  /**
   The body's code, with its comments and literals blanked.
   */
  const code = codeIn({ text: body, },)
    .trim();
  /**
   The expression the body hands back, with a `return` before it taken off.
   */
  const handed = code.startsWith(`${RETURN} `) ? code.slice(RETURN.length,)
    .trim() : code;
  return callIn({
    expression: handed.endsWith(';',) ? handed.slice(
      0,
      -1,
    )
      .trim() : handed,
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
  return name.startsWith('mut ') ? name.slice('mut '.length,) : name;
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
    .length
    === 1;
}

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
