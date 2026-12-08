/**
 The scans of Rust text the round readings stand on: a type declaration, a field, a parameter, a re-export outside an
 index file, and a function declared under one of the byte-test names.

 Each is a scanner of its own and never a regular expression, because this repository asks for those to be rare and
 justified at each use instead of preferred for reading text.
 */
import { wordsOf, } from './the-crate-split-rounds-left-lines.ts';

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
   The line without its leading indentation.
   */
  const trimmed = line.trim();
  return trimmed.startsWith('pub use ',)
    || trimmed.startsWith('pub(crate) use ',)
    || trimmed.startsWith('pub(super) use ',);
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
