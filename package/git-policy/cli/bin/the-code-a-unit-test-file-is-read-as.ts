/**
 The code one unit test file's text reads as: its comments blanked, and each string literal's content blanked with its
 quotes kept.

 The reading of a suite's name asks a text for the word `describe` and for the value a `name` property writes, and both
 questions are about the file's code alone. A doc comment that shows a suite written out, or a fixture string holding
 one, writes no suite of the file, so the walk here blanks the two kinds of text that are no code and keeps the code's own
 characters where they stand.

 A literal's quotes are kept because a suite's name is a literal and an empty one is the answer that matters: `''`, `""`
 and an empty template each survive this walk as the two quotes they are, and a literal that writes anything becomes two
 quotes around spaces. A line end inside a literal is kept too, so a line counted from the code stays the line the source
 writes.

 The reading that asks this file is `the-suites-a-unit-test-file-names.ts`.
 */

//region The characters and words the walk asks for

/**
 The characters the walk steps over between two words.
 */
export const SPACES = ' \t\n\r';

/**
 The characters a TypeScript string literal begins with: an apostrophe, a quotation mark and a backtick.
 */
export const LITERAL_QUOTES = '\'"`';

/**
 The character a line ends at.
 */
export const LINE_END = '\n';

/**
 The characters a line comment begins with.
 */
const LINE_COMMENT = '//';

/**
 The characters a block comment begins with.
 */
const BLOCK_COMMENT = '/*';

/**
 The characters a block comment ends with.
 */
const BLOCK_COMMENT_END = '*/';

/**
 The characters a JavaScript identifier is made of, which decide whether a run of text is the name `describe` or a longer
 name that ends with it.
 */
const IDENTIFIER_CHARACTERS = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_$';

//endregion The characters and words the walk asks for

//region What the walk of a text answers

/**
 The code one position of a text contributes, and where the walk of the text goes on after it.
 */
export type AStepOfTheCode = {
  /**
   The code this position contributes, at the length the source takes there.
   */
  readonly code: string;
  /**
   The position the walk goes on at.
   */
  readonly after: number;
};

//endregion What the walk of a text answers

//region The characters a reading asks about

/**
 Whether a character can stand inside a JavaScript identifier.

 @param character - the character to judge, which is the empty string past a text's end

 @returns whether the character is an identifier's own

 @example
 ```ts
 const inside = isIdentifierCharacter({ character: 'a' });
 ```
 */
export function isIdentifierCharacter({
  character,
}: {
  readonly character: string;
},): boolean {
  return (character !== '') && IDENTIFIER_CHARACTERS.includes(character,);
}

/**
 The position of the first character after one position that is no space the walk steps over.

 @param text - the text to walk

 @param from - the position to start at

 @returns the position of the first character that is no such space, or the text's length when none is

 @example
 ```ts
 const after = afterSpaces({ text: '  a', from: 0 });
 ```
 */
export function afterSpaces({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number;
},): number {
  /**
   Where the walk of the spaces stands.
   */
  const walked = { at: from, };
  while ((walked.at < text.length) && SPACES.includes(text.charAt(walked.at,),)) {
    walked.at += 1;
  }
  return walked.at;
}

//endregion The characters a reading asks about

//region The code one text stands as

/**
 The blanked text of one line comment, which runs to the end of its line.

 @param text - the text the comment stands in

 @param at - the position of the comment's first `/`

 @returns the comment's place in the code and the position of its line's end
 */
function afterBlankedLineComment({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): AStepOfTheCode {
  /**
   Where the line the comment stands on ends, or the text's own end when no line break follows it.
   */
  const end = text.indexOf(
    LINE_END,
    at,
  );
  /**
   Where the comment's blanked text ends.
   */
  const lineEnd = end === (-1) ? text.length : end;
  return {
    code: ' '.repeat(lineEnd - at,),
    after: lineEnd,
  };
}

/**
 The blanked text of one block comment, whose line ends are kept and whose every other character becomes a space.

 TypeScript lets a block comment hold no other block comment, so the first characters that close one end it.

 @param text - the text the comment stands in

 @param at - the position of the comment's opening characters

 @returns the comment's place in the code and the position after its closing characters, or the text's length when it is
 never closed
 */
function afterBlankedBlockComment({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): AStepOfTheCode {
  /**
   The comment's place in the code, one character for each of its own.
   */
  const blanked: string[] = [];
  /**
   Where the walk of the comment stands.
   */
  const walked = { at, };
  while (walked.at < text.length) {
    if (text.startsWith(
      BLOCK_COMMENT_END,
      walked.at,
    )) {
      blanked.push(
        ' ',
        ' ',
      );
      return {
        code: blanked.join('',),
        after: walked.at + BLOCK_COMMENT_END.length,
      };
    }
    /**
     The character the comment writes at this position.
     */
    const character = text.charAt(walked.at,);
    blanked.push(character === LINE_END ? LINE_END : ' ',);
    walked.at += 1;
  }
  return {
    code: blanked.join('',),
    after: walked.at,
  };
}

/**
 One string literal with its content blanked and its quotes kept, and the position after its closing quote.

 A backslash keeps the character after it inside the literal, so a quote it escapes closes nothing. A template literal is
 read as any other literal, and the walk stops at its first backtick that no backslash keeps in.

 @param text - the text the literal stands in

 @param at - the position of the literal's opening quote

 @returns the literal's place in the code and the position after its closing quote, or the text's length when it is never
 closed
 */
function afterBlankedLiteral({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): AStepOfTheCode {
  /**
   The quote that closes the literal.
   */
  const quote = text.charAt(at,);
  /**
   Where the walk of the literal stands, and whether it met the quote that closes it.
   */
  const walked = {
    at: at + 1,
    closed: false,
  };
  while (walked.at < text.length) {
    /**
     The character the walk stands on.
     */
    const character = text.charAt(walked.at,);
    if (character === '\\') {
      walked.at += 2;
      continue;
    }
    if (character === quote) {
      walked.closed = true;
      break;
    }
    walked.at += 1;
  }
  /**
   The literal's content, one space for each character of it, with its line ends kept.
   */
  const content: string[] = [];
  for (let position = at + 1; position < walked.at; position += 1) {
    /**
     The character the literal writes at this position.
     */
    const character = text.charAt(position,);
    content.push(character === LINE_END ? LINE_END : ' ',);
  }
  /**
   The literal's place in the code, up to the quote that closes it: the opening quote and the blanked content.
   */
  const opened = quote + content.join('',);
  /**
   The quote that closes the literal, which the text writes no character for when the literal never closes.
   */
  const closed = walked.closed ? quote : '';
  return {
    code: opened + closed,
    after: walked.closed ? walked.at + 1 : walked.at,
  };
}

/**
 The code one position of a text contributes: the character itself, a line comment blanked to the end of its line, a
 block comment blanked to its closing characters, or a string literal with its content blanked.

 @param text - the text to read

 @param at - the position to read

 @returns the code this position contributes and the position the walk goes on at
 */
function stepOf({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): AStepOfTheCode {
  if (text.startsWith(
    LINE_COMMENT,
    at,
  ))
    return afterBlankedLineComment({
      text,
      at,
    },);
  if (text.startsWith(
    BLOCK_COMMENT,
    at,
  ))
    return afterBlankedBlockComment({
      text,
      at,
    },);
  /**
   The character this position writes.
   */
  const character = text.charAt(at,);
  if (LITERAL_QUOTES.includes(character,))
    return afterBlankedLiteral({
      text,
      at,
    },);
  return {
    code: character,
    after: at + 1,
  };
}

/**
 One source text's code, at the same length as the source: its comments blanked, and each string literal with its content
 blanked and its quotes kept.

 @param text - the source text to read

 @returns the text's code

 @example
 ```ts
 const code = codeOf({ text: "await describe({ name: '', children: [] });" });
 ```
 */
export function codeOf({ text }: { readonly text: string; },): string {
  /**
   The code found so far.
   */
  const code: string[] = [];
  /**
   Where the walk of the text stands.
   */
  const walked = { at: 0, };
  while (walked.at < text.length) {
    /**
     The code this position contributes, and where the walk goes on.
     */
    const step = stepOf({
      text,
      at: walked.at,
    },);
    code.push(step.code,);
    walked.at = step.after;
  }
  return code.join('',);
}

//endregion The code one text stands as
