/**
 The scans of Rust text the round readings stand on: a type declaration, a field, a parameter, one file's text with its
 comments and literals blanked, the `mod` declarations a file writes with the level each stands at, a re-export outside
 an index file, a re-export of an inline body's names, and a function declared under one of the byte-test names.

 Each is a scanner of its own and never a regular expression, because this repository asks for those to be rare and
 justified at each use instead of preferred for reading text.
 */
import { nonCodePiecesIn, } from './the-crate-split-rounds-left-comments-of-a-text.ts';
import { wordsOf, } from './the-crate-split-rounds-left-lines.ts';
import {
  afterBlanks,
  codeAt,
  nameAt,
  startsAName,
} from './the-crate-split-loops-source-characters.ts';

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
 The code point of an opening brace, which opens a module's body and every other block a file writes.
 */
const OPENING_BRACE = 123;

/**
 The code point of a closing brace, which closes one.
 */
const CLOSING_BRACE = 125;

/**
 The code point of a semicolon, which ends a `mod` declaration that names another file.
 */
const SEMICOLON = 59;

/**
 The code point of a line feed, which ends a line of the text and starts the next one at the level it stands at.
 */
const LINE_FEED = 10;

/**
 One `mod` declaration a text writes: its name, the level it stands at, and whether it names another file.
 */
export type ModuleDeclaration = {
  /**
   The module's name, which is the first segment a path reaching it writes.
   */
  readonly name: string;
  /**
   Whether the declaration is `mod name;` and so names another file, rather than `mod name { … }` and so holds a body.
   */
  readonly namesAFile: boolean;
  /**
   How many blocks stand open around the declaration: 0 at the file's own level, and one more inside each body or block.
   */
  readonly level: number;
};

/**
 What the `mod` declarations of one text say: each of them, and the level each line of the text starts at.

 A line's level is the level its first character stands at, so a `pub use` read from one line is compared with the
 declarations at the level that line stands at rather than at the level of what follows it.

 A `mod` declaration is read where the code writes the keyword `mod` and then a name and then either a body's `{` or a
 `;`, whatever attribute or visibility stands before the keyword, so the reading does not depend on how the line is
 laid out.
 */
export type ModuleShape = {
  readonly declarations: readonly ModuleDeclaration[];
  readonly levelOfLine: readonly number[];
};

/**
 Read the `mod` declarations of one text and the level each of its lines starts at.

 The text handed here is the code of a file, its comments and literals blanked
 (`textOutsideItsCommentsAndLiterals`), so a declaration written inside a comment or a string is no declaration and a
 brace written inside one opens no block.

 @param text - the code of one file, its comments and literals blanked

 @returns the declarations in the order the text writes them, and the level of each line

 @example
 ```ts
 const shape = moduleShapeOf({ text: 'mod other {\n    mod deeper {}\n}\nmod a_file;\n' });
 ```
 */
export function moduleShapeOf({ text, }: {
  readonly text: string;
},): ModuleShape {
  /**
   The declarations found so far.
   */
  const declarations: ModuleDeclaration[] = [];
  /**
   The level each line starts at, the first line standing at the file's own level.
   */
  const levelOfLine: number[] = [0,];
  /**
   Where the reading stands, and how many blocks stand open around it.
   */
  const walk = {
    at: 0,
    level: 0,
  };
  while (walk.at < text.length) {
    /**
     The code point at this place.
     */
    const code = codeAt({
      text,
      at: walk.at,
    },);
    if (code === OPENING_BRACE) {
      walk.level += 1;
      walk.at += 1;
      continue;
    }
    if (code === CLOSING_BRACE) {
      walk.level = Math.max(
        0,
        walk.level - 1,
      );
      walk.at += 1;
      continue;
    }
    if (code === LINE_FEED) {
      levelOfLine.push(walk.level,);
      walk.at += 1;
      continue;
    }
    if (!startsAName(code,)) {
      walk.at += 1;
      continue;
    }
    /**
     The word that begins here, which is the keyword `mod` or something else.
     */
    const word = nameAt({
      text,
      at: walk.at,
    },);
    if (word.name === undefined) {
      walk.at += 1;
      continue;
    }
    walk.at = word.after;
    if (word.name !== 'mod')
      continue;
    /**
     The name the keyword declares, past the blanks between them.
     */
    const named = nameAt({
      text,
      at: afterBlanks({
        text,
        at: walk.at,
      },),
    },);
    if (named.name === undefined)
      continue;
    /**
     What ends the declaration: a body's opening brace, or the semicolon of one that names another file.
     */
    const terminator = codeAt({
      text,
      at: afterBlanks({
        text,
        at: named.after,
      },),
    },);
    if ((terminator !== OPENING_BRACE) && (terminator !== SEMICOLON))
      continue;
    declarations.push({
      name: named.name,
      namesAFile: terminator === SEMICOLON,
      level: walk.level,
    },);
  }
  return {
    declarations,
    levelOfLine,
  };
}

/**
 Whether one line re-exports the names of a module the same file declares with a body of its own, at the level the line
 stands at.

 Such a statement names no other file: the names it publishes are declared by a body this file holds, which only a build
 for another platform or another system compiles, and no path of the crate's tree can reach a body. It cannot go without
 moving those names into a file the tree reaches, which changes what such a build publishes, so it is no finding of this
 round. The check that bans a re-export outside an index file reads the same rule.

 Two facts of Rust decide where that holds, and each is a rule here rather than an exception:

 - a path is resolved from the level it is written at, so a body excuses a re-export only when the body is declared at
   the same level as the line that names it: a body nested in another module is no module the path reaches, and a
   `pub use` inside a body names that body's own children;
 - a `mod name;` at the same level as the line names another file's module, whatever else declares that name, because
   a platform gate compiles one declaration or the other and a path that reaches the file's module is a re-export of
   another file's name on the platform whose gate holds.

 So the line is excused when a body of the first segment it names is declared at its level and no `mod name;` of that
 name is declared there too, and counted otherwise.

 @param line - the line to read

 @param level - the level the line stands at, which `moduleShapeOf` gives for its line

 @param declarations - every `mod` declaration the file's code writes, with the level each stands at

 @returns true when the path the line re-exports begins with the name of a body declared where the line stands

 @example
 ```ts
 const excused = reExportsANameOfAnInlineModule({
   line: 'pub use other::{Link};',
   level: 0,
   declarations: [{ name: 'other', namesAFile: false, level: 0 }],
 });
 ```
 */
export function reExportsANameOfAnInlineModule({
  line,
  level,
  declarations,
}: {
  readonly line: string;
  readonly level: number;
  readonly declarations: readonly ModuleDeclaration[];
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
  /**
   Whether a body of the name the path begins with is declared where the line stands, which a `mod name;` beside it
   takes back.
   */
  const excused = { standing: false, };
  for (const declaration of declarations) {
    if (declaration.level !== level)
      continue;
    if (!path.startsWith(`${declaration.name}::`,))
      continue;
    if (declaration.namesAFile)
      return false;
    excused.standing = true;
  }
  return excused.standing;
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
