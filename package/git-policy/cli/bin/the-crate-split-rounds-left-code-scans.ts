/**
 The scans of Rust text the round readings stand on: a type declaration, a field, a parameter, one file's text with its
 comments and literals blanked, a re-export outside an index file, the path such a line writes, and a function declared
 under one of the byte-test names.

 The inline module bodies those re-export lines are resolved against are read in
 `the-crate-split-rounds-left-inline-modules-in-a-text.ts`, which answers whether a path stays inside the file's own
 bodies.

 Each is a scanner of its own and never a regular expression, because this repository asks for those to be rare and
 justified at each use instead of preferred for reading text.
 */
import { nonCodePiecesIn, } from './the-crate-split-rounds-left-comments-of-a-text.ts';
import { wordsOf, } from './the-crate-split-rounds-left-lines.ts';
import { codeAt, } from './the-crate-split-loops-source-characters.ts';

/**
 The code point of a line feed, which a literal's or a comment's blanking keeps so every line keeps its own place.
 */
const LINE_FEED = 10;

/**
 The words that may stand before `struct` or `enum` in a declaration, so a doc comment that mentions a type is not read as
 the declaration of one.
 */
const BEFORE_A_DECLARATION: ReadonlySet<string> = new Set([
  'pub',
  'crate',
  'super',
  'self',
  'in',
  'const',
  'unsafe',
]);

/**
 The eight names the four one-line byte tests are copied under, which debt ledger item 12 counts a hundred definitions
 of.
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
 Whether one line declares a struct or an enum under one of the names a reading asks about.

 @param line - the line to read

 @param names - the type names this reading accepts

 @returns true when the line declares one of them

 @example
 ```ts
 const declared = declaresAType({ line: 'pub struct Finished {', names: ['Finished'] });
 ```
 */
export function declaresAType({
  line,
  names,
}: {
  readonly line: string;
  readonly names: readonly string[];
},): boolean {
  /**
   The names the line spells.
   */
  const words = wordsOf({ line: line.trim(), },);
  for (let index = 0; index < (words.length
    - 1); index += 1) {
    /**
     This word, which is the keyword where the line opens a declaration.
     */
    const keyword = words[index];
    if ((keyword !== 'struct') && (keyword !== 'enum'))
      continue;
    if (!names.includes(words[index + 1] ?? '',))
      continue;
    if (words.slice(
      0,
      index,
    )
      .every(function allowed(word) {
        return BEFORE_A_DECLARATION.has(word,);
      },))
      return true;
  }
  return false;
}

/**
 Whether one line writes a field named one way and typed another, which is how a shape on a struct is read.

 @param line - the line to read

 @param field - the field's name

 @param type - the type the field is declared with

 @returns true when the line declares that field of that type

 @example
 ```ts
 const written = writesField({ line: '    pub step_record: CurrentStepRecord,', field: 'step_record', type: 'CurrentStepRecord' });
 ```
 */
export function writesField({
  line,
  field,
  type,
}: {
  readonly line: string;
  readonly field: string;
  readonly type: string;
},): boolean {
  /**
   The names the line spells, which drop the colon and the commas.
   */
  const words = wordsOf({ line, },);
  for (let index = 0; index < (words.length
    - 1); index += 1) {
    if ((words[index] === field) && (words[index + 1] === type))
      return true;
  }
  return false;
}

/**
 Whether a line writes a parameter followed by a colon, which is how the scope builder's two paths are read.

 @param line - the line to read

 @param name - the parameter's name

 @returns true when the line writes the name and then a colon

 @example
 ```ts
 const written = writesParameter({ line: '    system_attributes: Option<PathBuf>,', name: 'system_attributes' });
 ```
 */
export function writesParameter({
  line,
  name,
}: {
  readonly line: string;
  readonly name: string;
},): boolean {
  /**
   Where the name next stands, and `-1` once it stands nowhere further on.
   */
  const found = { at: line.indexOf(name,), };
  while (found.at !== (-1)) {
    /**
     What follows the name, with the spaces and tabs before it taken off.
     */
    const after = line.slice(found.at + name.length,)
      .trimStart();
    if (after.startsWith(':',))
      return true;
    found.at = line.indexOf(
      name,
      found.at + name.length,
    );
  }
  return false;
}

/**
 The three visibilities a re-export is written with, each with the space before its keyword.

 The plan's sentence is "no `pub use`, `pub(crate) use` or `pub(super) use` outside an index file", so those three
 visibilities are read and `pub(in path) use` is not: a failure has to mean what the plan says.
 */
const RE_EXPORT_VISIBILITIES: readonly string[] = [
  'pub ',
  'pub(crate) ',
  'pub(super) ',
];

/**
 The path one line's re-export writes, with its visibility and its keyword taken off.

 @param line - the line to read

 @returns the path as the line writes it and the place in the line it begins at, and nothing when the line re-exports
 no name

 @example
 ```ts
 const written = reExportedPathOf('  pub use crate::one_module::thing;');
 ```
 */
export function reExportedPathOf(line: string,): {
  readonly path?: string;
  readonly at?: number
} {
  /**
   The line without the spaces before its first character.
   */
  const unindented = line.trimStart();
  /**
   How much of the line stands before its first character that is not a space.
   */
  const indent = line.length - unindented.length;
  /**
   The line without the spaces around it.
   */
  const trimmed = line.trim();
  for (const visibility of RE_EXPORT_VISIBILITIES) {
    /**
     The visibility and the keyword, which the path follows.
     */
    const keyword = `${visibility}use `;
    if (!trimmed.startsWith(keyword,))
      continue;
    /**
     What the line writes after the keyword.
     */
    const rest = trimmed.slice(keyword.length,);
    /**
     The same without the spaces before it, which is where the path begins.
     */
    const pathStart = rest.trimStart();
    return {
      path: rest.trim(),
      at: (indent + keyword.length) + (rest.length - pathStart.length),
    };
  }
  return {};
}

/**
 Whether one line publishes a name from outside an index file, which round 6 deletes the last of.

 The plan's sentence is "no `pub use`, `pub(crate) use` or `pub(super) use` outside an index file", so those three
 visibilities are read and `pub(in path) use` is not: a failure has to mean what the plan says.

 @param line - the line to read

 @returns true when the line is one of those three re-exports

 @example
 ```ts
 const publishes = reExportsAName('pub use crate::one_module::thing;');
 ```
 */
export function reExportsAName(line: string,): boolean {
  /**
   The path the line re-exports, which a line that re-exports no name does not hold.
   */
  const written = reExportedPathOf(line,);
  return written.path !== undefined;
}

/**
 One file's text with every string, raw string, character literal and comment blanked, so a line that stands inside one
 is read as the blank line it is and never as a statement.

 Every character of such a piece but a line feed becomes a space, so no line of the file moves and the text holds as many
 lines as the file does. The pieces are the ones `nonCodePiecesIn` finds, which takes the literal reader and the comment
 reader in turns, so a quote inside a comment opens no literal and a comment marker inside a literal opens no comment.

 The reading is one linear pass over the text (`AGENTS.md`, rule `RG2`): the place it stands at never moves backwards.

 @param text - one source file's whole text

 @returns that text with its literals and its comments blanked

 @example
 ```ts
 const code = textOutsideItsCommentsAndLiterals({
   text: '/* mod other { } *\/\nlet tree = "pub use crate::one::thing;";\npub use crate::two::other;',
 });
 ```
 */
export function textOutsideItsCommentsAndLiterals({ text, }: {
  readonly text: string;
},): string {
  /**
   The pieces of the text that are not code, each with the place it stands at and the place the text goes on after it.
   */
  const pieces = nonCodePiecesIn({ text, },);
  /**
   The text as it reads: the code as it stands, and a space for every character of a piece that is not code.
   */
  const read: string[] = [];
  /**
   Where the reading stands, which is the place the next piece of code begins.
   */
  const cursor = { at: 0, };
  for (const piece of pieces) {
    read.push(text.slice(
      cursor.at,
      piece.start,
    ),);
    /**
     The blank that stands in the piece's place, one character wide but for the line feeds it keeps.
     */
    const blanks = { text: '', };
    for (let at = piece.start; at < piece.after; at += 1) {
      blanks.text += codeAt({
        text,
        at,
      },) === LINE_FEED
        ? '\n'
        : ' ';
    }
    read.push(blanks.text,);
    cursor.at = piece.after;
  }
  read.push(text.slice(cursor.at,),);
  return read.join('',);
}

/**
 How many functions one file declares under the eight byte-test names.

 A declaration is read where a line spells `fn` and the name after it is one of the eight, which is how both a plain and a
 `pub fn` are written.

 @param text - one source file's text

 @returns how many declarations of a byte-test name the file holds

 @example
 ```ts
 const held = byteTestDeclarations({ text: 'pub fn is_space(byte: &u8) -> bool { *byte == b\\' \\' }' });
 ```
 */
export function byteTestDeclarations({ text, }: {
  readonly text: string;
},): number {
  /**
   How many declarations stand so far.
   */
  const declared = { count: 0, };
  for (const line of text.split('\n',)) {
    /**
     The names this line spells.
     */
    const words = wordsOf({ line, },);
    for (let index = 0; index < (words.length
      - 1); index += 1) {
      if ((words[index] === 'fn') && BYTE_TEST_NAMES.includes(words[index + 1] ?? '',))
        declared.count += 1;
    }
  }
  return declared.count;
}
