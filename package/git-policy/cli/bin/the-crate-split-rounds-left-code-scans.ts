/**
 The scans of Rust text the round readings stand on: a type declaration, a field, a parameter, one file's text with its
 literals blanked, the modules a file declares with a body of their own, a re-export outside an index file, a re-export
 of such a body's names, and a function declared under one of the byte-test names.

 Each is a scanner of its own and never a regular expression, because this repository asks for those to be rare and
 justified at each use instead of preferred for reading text.
 */
import {
  linesOf,
  wordsOf,
} from './the-crate-split-rounds-left-lines.ts';
import {
  afterBlockComment,
  afterLineComment,
  codeAt,
  DOUBLE_QUOTE,
  LOWERCASE_B,
  LOWERCASE_R,
  nameAt,
  SINGLE_QUOTE,
} from './the-crate-split-loops-source-characters.ts';
import { afterLiteral, } from './the-crate-split-loops-source-literals.ts';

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
 The code point of a solidus, which opens a line comment and a block comment with the asterisk after it.
 */
const SOLIDUS = 47;

/**
 The code point of an asterisk, which closes a block comment with the solidus before it.
 */
const ASTERISK = 42;

/**
 The code point of a line feed, which a literal's blanking keeps so every line of the file keeps its own place.
 */
const LINE_FEED = 10;

/**
 The code points that may begin a string, a raw string or a character literal, which is when the literal reader is
 asked.
 */
const MAY_OPEN_A_LITERAL: ReadonlySet<number> = new Set([
  DOUBLE_QUOTE,
  SINGLE_QUOTE,
  LOWERCASE_R,
  LOWERCASE_B,
]);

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

 @returns the path as the line writes it, and nothing when the line re-exports no name

 @example
 ```ts
 const written = reExportedPathOf('  pub use crate::one_module::thing;');
 ```
 */
function reExportedPathOf(line: string,): { readonly path?: string } {
  /**
   The line without its leading indentation.
   */
  const trimmed = line.trim();
  for (const visibility of RE_EXPORT_VISIBILITIES) {
    if (trimmed.startsWith(`${visibility}use `,))
      return { path: trimmed.slice(`${visibility}use `.length,)
        .trim(), };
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
 The name of every module one text declares with a body of its own, which is the module a re-export of it reaches.

 The names are read at any indentation, because a body may stand inside another one, and a line whose first characters
 are `//` is no declaration. A `mod name;` declares no body here: it names another file, and a re-export of that file's
 names is what round 6 counts.

 @param text - one source file's text, its literals blanked so a body written inside a string is no declaration

 @returns the name of each inline module the text declares

 @example
 ```ts
 const names = inlineModuleNamesOf({ text: 'mod other {\n    pub struct Link;\n}\n' });
 ```
 */
export function inlineModuleNamesOf({ text, }: {
  readonly text: string;
},): ReadonlySet<string> {
  /**
   The names found so far.
   */
  const names = new Set<string>();
  for (const line of linesOf({ text, },)) {
    /**
     This line without the spaces around it.
     */
    const trimmed = line.trim();
    if ((trimmed === '') || trimmed.startsWith('//',))
      continue;
    /**
     The declaration with its visibility taken off.
     */
    const declaration = withoutItsVisibility({ declaration: trimmed, },);
    if (!declaration.startsWith('mod ',))
      continue;
    /**
     What stands after the keyword, which is the module's name and its body's opening brace.
     */
    const after = declaration.slice('mod '.length,)
      .trimStart();
    /**
     The name this line declares.
     */
    const named = nameAt({
      text: after,
      at: 0,
    },);
    if (named.name === undefined)
      continue;
    if (after.slice(named.after,)
      .trimStart()
      .startsWith('{',))
      names.add(named.name,);
  }
  return names;
}

/**
 One declaration with the visibility before its keyword taken off.

 @param declaration - one line of a source file, trimmed

 @returns the declaration from its keyword on

 @example
 ```ts
 const rest = withoutItsVisibility({ declaration: 'pub(crate) mod other {' });
 ```
 */
function withoutItsVisibility({ declaration, }: {
  readonly declaration: string;
},): string {
  if (declaration.startsWith('pub(',)) {
    /**
     Where the visibility's own parentheses close.
     */
    const closes = declaration.indexOf(')',);
    return closes === (-1) ? '' : declaration.slice(closes + 1,)
      .trimStart();
  }
  return declaration.startsWith('pub ',) ? declaration.slice('pub '.length,) : declaration;
}

/**
 Whether one line re-exports the names of a module the same file declares with a body of its own.

 Such a statement names no other file: the names it publishes are declared by the body standing above it, which only a
 build for another platform or another system compiles, and no path of the crate's tree can reach a body. It cannot go
 without moving those names into a file the tree reaches, which changes what such a build publishes, so it is no finding
 of this round. The check that bans a re-export outside an index file reads the same rule
 (`src/native/source_guard/no_file_outside_an_index_re_exports_a_name_tests.rs`).

 @param line - the line to read

 @param inlineModules - the names of the modules this file declares with a body of their own

 @returns true when the path the line re-exports begins with one of those names

 @example
 ```ts
 const excused = reExportsANameOfAnInlineModule({ line: 'pub use other::{Link};', inlineModules: new Set(['other']) });
 ```
 */
export function reExportsANameOfAnInlineModule({
  line,
  inlineModules,
}: {
  readonly line: string;
  readonly inlineModules: ReadonlySet<string>;
},): boolean {
  /**
   The path the line re-exports, which a line re-exporting nothing does not hold.
   */
  const written = reExportedPathOf(line,);
  if (written.path === undefined)
    return false;
  /**
   The path the line writes as it writes it.
   */
  const writtenPath = written.path;
  /**
   The same path from the name that follows `self::`, because a body is reached from inside itself that way.
   */
  const path = writtenPath.startsWith('self::',) ? writtenPath.slice('self::'.length,) : writtenPath;
  for (const name of inlineModules) {
    if (path.startsWith(`${name}::`,))
      return true;
  }
  return false;
}

/**
 One file's text with every string, raw string and character literal blanked, so a line that stands inside a literal is
 read as the blank line it is and never as a statement.

 Every character of a literal but a line feed becomes a space, so no line of the file moves and the text holds as many
 lines as the file does. A comment is copied as it stands: it is no literal, and the walk here steps over one only so a
 quote inside a note about a string is not read as the opening of one.

 The reading is one linear pass over the text (`AGENTS.md`, rule `RG2`): the place it stands at never moves backwards.

 @param text - one source file's whole text

 @returns that text with its literals blanked

 @example
 ```ts
 const code = textOutsideItsLiterals({ text: 'let tree = "pub use crate::one::thing;";\npub use crate::two::other;' });
 ```
 */
export function textOutsideItsLiterals({ text, }: {
  readonly text: string;
},): string {
  /**
   The pieces read so far: the code as it stands, and a space for every character of a literal.
   */
  const pieces: string[] = [];
  /**
   Where the reader stands.
   */
  const cursor = { at: 0, };
  while (cursor.at < text.length) {
    /**
     The code point at this place.
     */
    const code = codeAt({
      text,
      at: cursor.at,
    },);
    if (code === SOLIDUS) {
      /**
       The code point after the solidus, which says which kind of comment opens here.
       */
      const next = codeAt({
        text,
        at: cursor.at + 1,
      },);
      if (next === SOLIDUS) {
        /**
         The place after the line comment.
         */
        const after = afterLineComment({
          text,
          at: cursor.at,
        },);
        pieces.push(text.slice(
          cursor.at,
          after,
        ),);
        cursor.at = after;
        continue;
      }
      if (next === ASTERISK) {
        /**
         The place after the block comment, whose own comments nest.
         */
        const after = afterBlockComment({
          text,
          at: cursor.at,
        },);
        pieces.push(text.slice(
          cursor.at,
          after,
        ),);
        cursor.at = after;
        continue;
      }
    }
    if (MAY_OPEN_A_LITERAL.has(code,)) {
      /**
       The literal that begins here, when one does.
       */
      const literal = afterLiteral({
        text,
        at: cursor.at,
      },);
      if (literal.after !== undefined) {
        /**
         The blank that stands in the literal's place, one character wide but for the line feeds it keeps.
         */
        let blanks = '';
        for (let index = cursor.at; index < literal.after; index += 1) {
          blanks += codeAt({
            text,
            at: index,
          },) === LINE_FEED
            ? '\n'
            : ' ';
        }
        pieces.push(blanks,);
        cursor.at = literal.after;
        continue;
      }
    }
    pieces.push(text.charAt(cursor.at,),);
    cursor.at += 1;
  }
  return pieces.join('',);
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
