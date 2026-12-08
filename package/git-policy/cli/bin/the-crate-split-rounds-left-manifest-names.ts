/**
 The names a manifest writes a table, a key and a field with, read by the rounds that ask what a manifest's dependency
 lines are (`the-crate-split-rounds-left-manifest-dependency-lines.ts`).

 A `Cargo.toml` is no general TOML document to these readings: a table's header and a key are read name by name, a name
 may be quoted so that it holds a character a bare name may not, and a value is read only for the two fields a dependency
 entry writes about the crate it names, `package` and `workspace`. So this file holds the names and the fields, and the
 file that knows which of them stand in a dependency table is the reading of the lines itself.

 A quoted name is written with either quote, and a name that holds a `.` inside its quotes stays one name:
 `target.'cfg(unix)'.dependencies` is three names, and `"sysinfo"` is one.
 */
import { isNameCharacter, } from './the-crate-split-rounds-left-lines.ts';

//region The names a manifest writes

/**
 The characters that open and close a quoted name in a table's path or a key, which `Cargo.toml` writes around a name that
 holds a character a bare name may not.
 */
const QUOTES: ReadonlySet<string> = new Set([
  '"',
  '\'',
]);

/**
 The separator between the names of a table's path and between the fields of a dotted key.
 */
export const SEGMENT_SEPARATOR = '.';

/**
 The character that stands between the fields of one inline table.
 */
export const ENTRY_SEPARATOR = ',';

/**
 The character that opens one inline table.
 */
const TABLE_OPEN = '{';

/**
 The character that closes one inline table.
 */
const TABLE_CLOSE = '}';

/**
 The character that opens and closes an array, whose commas separate no fields of a table.
 */
const ARRAY_CHARACTERS: ReadonlySet<string> = new Set([
  '[',
  ']',
]);

/**
 Whether the character at one place in a line may stand in a crate's name.

 A crate's name is a Rust identifier with hyphens in it (`monochromatic-safe-file-saving`), which is why `isNameCharacter`
 alone drops every line of this repository's own packages.

 @param line - the line to read a character of

 @param index - the character's place in the line

 @returns true when a crate's name may hold that character

 @example
 ```ts
 const part = isKeyCharacter({ line: 'monochromatic-safe-file-saving = "=0.1.0"', index: 13 });
 ```
 */
function isKeyCharacter({
  line,
  index,
}: {
  readonly line: string;
  readonly index: number;
},): boolean {
  return (line.at(index,) === '-') || isNameCharacter({
    line,
    index,
  },);
}

/**
 Where the name at the start of a line ends: the first character that may not stand in a crate's name.

 @param line - the line to read, with its indentation already taken off

 @returns how many characters of the line the name holds

 @example
 ```ts
 const length = nameLengthOf({ line: 'monochromatic-safe-file-saving = "=0.1.0"' });
 ```
 */
export function nameLengthOf({ line, }: {
  readonly line: string;
},): number {
  /**
   Where the name ends so far.
   */
  let end = 0;
  while ((end < line.length) && isKeyCharacter({
    line,
    index: end,
  },))
    end += 1;
  return end;
}

/**
 The names one path is written with, split where a `.` stands outside a quoted name.

 @param name - the path a table header or a key writes

 @returns its names, in the order the text writes them, each still quoted where it was quoted

 @example
 ```ts
 const names = namesOfPath({ name: "target.'cfg(unix)'.dependencies" });
 ```
 */
export function namesOfPath({ name, }: {
  readonly name: string;
},): readonly string[] {
  /**
   The names found so far.
   */
  const names: string[] = [];
  /**
   Where the name being read begins.
   */
  let start = 0;
  /**
   The quote the walk is inside, and the empty text outside one.
   */
  let quote = '';
  for (let index = 0; index < name.length; index += 1) {
    /**
     The character at this place in the path.
     */
    const at = name.charAt(index,);
    if (quote !== '') {
      if (at === quote)
        quote = '';
      continue;
    }
    if (QUOTES.has(at,)) {
      quote = at;
      continue;
    }
    if (at !== SEGMENT_SEPARATOR)
      continue;
    names.push(name.slice(
      start,
      index,
    ),);
    start = index + 1;
  }
  names.push(name.slice(start,),);
  return names;
}

/**
 Whether one name of a path is written with quotes around it.

 @param name - the name to ask about, as the text writes it

 @returns true when a quote opens and the same quote closes it

 @example
 ```ts
 const quoted = isQuoted({ name: "'cfg(unix)'" });
 ```
 */
export function isQuoted({ name, }: {
  readonly name: string;
},): boolean {
  /**
   The name without the spaces around it.
   */
  const trimmed = name.trim();
  /**
   The quote it opens with, and the one it closes with.
   */
  const first = trimmed.charAt(0,);
  return (trimmed.length >= 2) && QUOTES.has(first,)
    && (trimmed.at(-1,) === first);
}

/**
 The name one quoted path name or key is written with, with its quotes taken off.

 @param name - the name to read, as the text writes it

 @returns the name without its quotes, and the name itself when it is not quoted

 @example
 ```ts
 const crate = unquoted({ name: '"sysinfo"' });
 ```
 */
export function unquoted({ name, }: {
  readonly name: string;
},): string {
  /**
   The name without the spaces around it.
   */
  const trimmed = name.trim();
  return isQuoted({ name: trimmed, },) ? trimmed.slice(
    1,
    -1,
  ) : trimmed;
}

//endregion The names a manifest writes

//region The fields one value writes

/**
 One field an entry writes about the crate it names: the field's own name and the text it stands for, as the line writes
 it, so a reader takes the quotes off a package's name itself.

 A dependency entry writes two fields this reading needs: `package`, which renames the crate, and `workspace`, which
 hands the version and the path to the manifest's own `[workspace.dependencies]` table.
 */
export type ManifestField = {
  /**
   The field's own name, with its quotes taken off.
   */
  readonly field: string;
  /**
   The text the field stands for, with the spaces around it taken off and its quotes left on.
   */
  readonly text: string;
};

/**
 Where the `=` of one field ends: the first `=` outside a quoted name.

 @param text - the field to read, with the spaces around it already taken off

 @returns the place the field's name ends at, and `-1` when the field writes no `=`

 @example
 ```ts
 const place = equalsIn({ text: 'package = "monochromatic-safe-file-saving"' });
 ```
 */
function equalsIn({ text, }: {
  readonly text: string;
},): number {
  return (function firstEqualsOutsideQuotes(): number {
    /**
     The quote the walk is inside, and the empty text outside one.
     */
    let quote = '';
    for (let index = 0; index < text.length; index += 1) {
      /**
       The character at this place in the field.
       */
      const at = text.charAt(index,);
      if (quote !== '') {
        if (at === quote)
          quote = '';
        continue;
      }
      if (QUOTES.has(at,)) {
        quote = at;
        continue;
      }
      if (at === '=')
        return index;
    }
    return (-1);
  })();
}

/**
 The field one piece of an inline table writes, and nothing when the piece is no `key = value`.

 @param piece - one field of the table, between two commas

 @returns the field's name and its text, and nothing when the piece writes no field

 @example
 ```ts
 const field = fieldOf({ piece: 'package = "monochromatic-safe-file-saving"' });
 ```
 */
function fieldOf({ piece, }: {
  readonly piece: string;
},): { readonly field?: ManifestField } {
  /**
   Where the field's name ends.
   */
  const ends = equalsIn({ text: piece, },);
  if (ends < 1)
    return {};
  /**
   The field's name, with the quotes and spaces taken off.
   */
  const name = unquoted({ name: piece.slice(
    0,
    ends,
  ), },);
  if (name === '')
    return {};
  return { field: {
    field: name,
    text: piece.slice(ends + 1,)
      .trim(),
  }, };
}

/**
 The fields one entry's value writes, read from the inline table it holds.

 `sysinfo = { workspace = true, features = ["serde"] }` writes two fields, and `program = { package =
 "monochromatic-git-policy-cli", path = "../.." }` writes the package a file reaches the program by. A value that is a
 version, a path or a git address writes no field, and a brace inside the table opens a table of its own whose commas
 separate no fields of the one being read.

 @param value - one entry's value, as the line writes it

 @returns each field of the inline table the value writes, in the order the line writes them

 @example
 ```ts
 const fields = fieldsOfValue({ value: '{ workspace = true, features = ["serde"] }' });
 ```
 */
export function fieldsOfValue({ value, }: {
  readonly value: string;
},): readonly ManifestField[] {
  /**
   The value without the spaces around it.
   */
  const trimmed = value.trim();
  if ((!trimmed.startsWith(TABLE_OPEN,)) || (!trimmed.endsWith(TABLE_CLOSE,)))
    return [];
  /**
   The fields found so far.
   */
  const fields: ManifestField[] = [];
  /**
   The text between the braces.
   */
  const body = trimmed.slice(
    1,
    -1,
  );
  /**
   Where the field being read begins.
   */
  let start = 0;
  /**
   The quote the walk is inside, and the empty text outside one.
   */
  let quote = '';
  /**
   How many tables and arrays stand open inside this one, whose commas separate their own fields.
   */
  let nested = 0;
  /**
   Read one piece between two commas as a field, when it writes one.

   @param piece - the piece to read
   */
  function record({ piece, }: {
    readonly piece: string;
  },): void {
    /**
     The field the piece writes.
     */
    const { field, } = fieldOf({ piece: piece.trim(), },);
    if (field !== undefined)
      fields.push(field,);
  }
  for (let index = 0; index < body.length; index += 1) {
    /**
     The character at this place in the table.
     */
    const at = body.charAt(index,);
    if (quote !== '') {
      if (at === quote)
        quote = '';
      continue;
    }
    if (QUOTES.has(at,)) {
      quote = at;
      continue;
    }
    if (at === TABLE_OPEN) {
      nested += 1;
      continue;
    }
    if (at === TABLE_CLOSE) {
      nested -= 1;
      continue;
    }
    if (ARRAY_CHARACTERS.has(at,)) {
      nested += at === '[' ? 1 : (-1);
      continue;
    }
    if ((at !== ENTRY_SEPARATOR) || (nested !== 0))
      continue;
    record({ piece: body.slice(
      start,
      index,
    ), },);
    start = index + 1;
  }
  record({ piece: body.slice(start,), },);
  return fields;
}

//endregion The fields one value writes
