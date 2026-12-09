/**
 The blocks one `.jsonc` configuration file holds, read by the strict JSON reader the runtime carries.

 A configuration of this repository's linter is written in the JSONC dialect: a line comment explains each block, and a
 list or an object may end with a comma. The repository linter's own reader takes both
 (`package/linter/monochromatic-lint/src/configuration.rs`, which parses the file as JSONC), and the runtime's `JSON.parse`
 takes neither, so this module takes exactly those two things out and nothing else.

 What it never touches is a string: a glob, a name and a message are copied through as the file writes them, whether or not
 one of them holds two slashes or a star and a slash. Everything else is left for the strict reader to accept or refuse,
 so a file this module cannot read is a file the linter would refuse too.
 */
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

//region What reading one configuration's text answers

/**
 A configuration file whose text is not an array of blocks.

 Both causes are this class's: text no reader can parse, and text whose value is an object, a string or a number rather
 than the list of blocks every configuration of this repository's linter is.
 */
export class UnreadableConfigurationError extends Error {
  /**
   The name a reader of the failure sees, which tells this refusal apart from another error in a log.
   */
  override readonly name = 'UnreadableConfigurationError';
}

//endregion What reading one configuration's text answers

//region Taking the dialect's comments and trailing commas out

/**
 The one thing that ends a line of a file whose lines may end in a carriage return.
 */
const NEWLINE = '\n';

/**
 The carriage return of a file written on a system whose lines end that way.
 */
const CARRIAGE_RETURN = '\r';

/**
 The tab a configuration is indented with.
 */
const TAB = '\t';

/**
 The space a configuration is indented with.
 */
const SPACE = ' ';

/**
 The character that opens and closes a string.
 */
const QUOTE = '"';

/**
 The character a string escapes its next character with.
 */
const BACKSLASH = '\\';

/**
 The character a comment begins with.
 */
const SLASH = '/';

/**
 The character that makes a slash's pair a line comment.
 */
const SECOND_SLASH = '/';

/**
 The character that makes a slash's pair a block comment.
 */
const STAR = '*';

/**
 The character that closes a block comment.
 */
const BLOCK_COMMENT_END = '/';

/**
 The character that ends one entry of a list.
 */
const COMMA = ',';

/**
 The two characters that close a list and an object.
 */
const CLOSERS: ReadonlySet<string> = new Set([
  ']',
  '}',
]);

/**
 The characters a file may set its text off with.
 */
const WHITESPACE: ReadonlySet<string> = new Set([
  SPACE,
  TAB,
  NEWLINE,
  CARRIAGE_RETURN,
]);

/**
 Whether one character is whitespace a configuration sets its text off with.

 @param character - one character of the file's text

 @returns true when the character is a space, a tab, or the end of a line

 @example
 ```ts
 isWhitespace({ character: ' ' }); // true
 ```
 */
function isWhitespace({ character, }: {
  readonly character: string;
},): boolean {
  return WHITESPACE.has(character,);
}

/**
 One file's text with the dialect's comments taken out and the comma it allows before a closing bracket, so the strict JSON
 reader takes it.

 Only those two things are taken out, and each in one pass over the text: a string is copied through as the file writes
 it, so a `//` or a `*\/` inside a glob or a message neither starts nor ends a comment.

 @param text - the whole text of a `.jsonc` file

 @returns the same text without a comment and without a trailing comma

 @example
 ```ts
 withoutComments({ text: '[ // one block\n { "name": "a", }, ]' }); // [ \n { "name": "a" } ]
 ```
 */
function withoutComments({ text, }: {
  readonly text: string;
},): string {
  /**
   The text as it is written out, one character at a time.
   */
  const written: string[] = [];
  for (let at = 0; at < text.length; at += 1) {
    /**
     The character this step reads.
     */
    const character = text[at] ?? '';
    if (character === QUOTE) {
      // What: the whole of one string, copied through as the file writes it.
      // Why: a string may hold two slashes or a star and a slash, and neither of them starts or ends a comment.
      written.push(character,);
      for (at += 1; at < text.length; at += 1) {
        /**
         One character of the string, which is its closing quote only when no backslash stands before it.
         */
        const inside = text[at] ?? '';
        written.push(inside,);
        if (inside === BACKSLASH) {
          written.push(text[at + 1] ?? '',);
          at += 1;
          continue;
        }
        if (inside === QUOTE) break;
      }
      continue;
    }
    if ((character === SLASH) && (text[at + 1] === SECOND_SLASH)) {
      // What: the rest of the line, dropped as the dialect's line comment.
      // Why: the file writes a sentence above each block it explains.
      while ((at < text.length) && (text[at] !== NEWLINE)) at += 1;
      continue;
    }
    if ((character === SLASH) && (text[at + 1] === STAR)) {
      // What: the block comment, dropped whole.
      // Why: the dialect carries one, and a reader that kept it would refuse the file.
      while ((at < text.length) && (!((text[at] === STAR) && (text[at + 1] === BLOCK_COMMENT_END)))) at += 1;
      at += 1;
      continue;
    }
    if (CLOSERS.has(character,)) {
      // What: the comma the dialect allows before a closing bracket, dropped so the strict reader takes the text.
      // Why: this repository's own configuration ends a list and an object that way, and whitespace may stand between.
      for (let back = written.length - 1; back >= 0; back -= 1) {
        /**
         The character this step looks back at.
         */
        const one = written[back] ?? '';
        if (isWhitespace({ character: one, },)) continue;
        if (one === COMMA) written[back] = '';
        break;
      }
    }
    written.push(character,);
  }
  return written.join('',);
}

//endregion Taking the dialect's comments and trailing commas out

//region The blocks one configuration's text holds

/**
 The blocks one configuration's text holds, in the order the file writes them.

 @param text - the whole text of a `.jsonc` configuration

 @returns the entries of the configuration's array, each read no further than the caller needs

 @throws UnreadableConfigurationError when the text is no array of blocks, naming what the reader answered

 @example
 ```ts
 const blocks = configurationBlocksOf({ text: await readFile(file, 'utf8') });
 ```
 */
export function configurationBlocksOf({ text, }: {
  readonly text: string;
},): readonly unknown[] {
  try {
    /**
     The configuration as the strict reader answers it, with the dialect's comments and trailing commas taken out.
     */
    const parsed: unknown = JSON.parse(withoutComments({ text, },),);
    if (!Array.isArray(parsed)) throw new Error('the configuration is not an array of blocks',);
    return parsed;
  }
  catch (error) {
    throw new UnreadableConfigurationError(
      `The configuration cannot be read as JSON with comments: ${caughtValueText(error,)}`,
      { cause: error, },
    );
  }
}

//endregion The blocks one configuration's text holds
