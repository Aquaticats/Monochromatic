/**
 The items and fields a move widens to `pub(crate)`, and the fields whose visibility a value's type carries.
 */



/**
 One item a file declares `pub(super)` or `pub(in <path>)`, with the line it stands on.

 Only an item whose name a path can reach is read: a function, a constant, a static, a type, a struct, an enum, a trait, a
 union, a module or a `macro_rules!` body. A `use` item declares no item of its own and is left out.

 @param options - the file's text, as the tree holds it before the move

 @returns each narrow item, in the order the text declares them

 @example
 ```ts
 narrowItemsOf({ text: 'pub(super) fn read_text() {}' }); // [{ line: 1, item: 'read_text' }]
 ```
 */
export function narrowItemsOf({ text, }: {
  readonly text: string;
},): readonly {
  readonly line: number;
  readonly item: string
}[] {
  /**
   The words a declaration writes between its visibility and the name it declares.
   */
  const between: RegExp = /^(?:(?:async|unsafe|const|extern(?:\s+"[^"]*")?)\s+)*(?:fn|const|static|type|struct|enum|trait|union|mod)\s+(?<name>[A-Za-z_][A-Za-z0-9_]*)/u;
  /**
   The shape a `macro_rules!` body declares its name with.
   */
  const macro: RegExp = /^macro_rules!\s+(?<name>[A-Za-z_][A-Za-z0-9_]*)/u;
  /**
   The visibility a widened item must not carry any more.
   */
  const narrow: RegExp = /^pub\(\s*(?:super|crate|in\s+[^)]*)\)\s+/u;
  /**
   Each narrow item, in the text's line order.
   */
  const items: {
    readonly line: number;
    readonly item: string
  }[] = [];
  for (const [at, line,] of text.split('\n',)
    .entries()) {
    /**
     The line's own text, which an indented declaration writes with spaces in front of it.
     */
    const trimmed: string = line.trimStart();
    if (!trimmed.startsWith('pub(',)) continue;
    /**
     The declaration without its visibility, and nothing when the line carries no narrow visibility.
     */
    const rest: string = trimmed.replace(
      narrow,
      '',
    );
    if (rest === trimmed) continue;
    /**
     The name the declaration writes, and nothing when the line declares no named item.
     */
    const name: string | undefined = between.exec(rest,)
      ?.groups
      ?.name
      ?? macro.exec(rest,)
        ?.groups
        ?.name;
    if (name === undefined) continue;
    items.push({
      line: at + 1,
      item: name,
    },);
  }
  return items;
}

/**
 The module path a file's own name gives it under the source root, as a `crate::` path writes it.

 @param options - the file's path under `src/`

 @returns the segments, with `mod` dropped from a folder's index and the `.rs` extension taken off a file's own name

 @example
 ```ts
 modulePathOfFile({ path: 'lock/mod.rs' }); // ['lock']
 ```
 */
function modulePathOfFile({ path, }: {
  readonly path: string;
},): readonly string[] {
  /**
   The path's segments, the first of which is the source root's own name.
   */
  const segments: string[] = path.split('/',);
  /**
   The file's own name, which the last segment carries.
   */
  const last: string = segments.at(-1,) ?? '';
  if (last === 'mod.rs') segments.pop();
  else segments[segments.length - 1] = last.replace(
    /\.rs$/u,
    '',
  );
  return segments;
}

/**
 Every restricted field of one text, with the type it belongs to.

 @param options - the file's text

 @returns each field a `pub(super)`, `pub(crate)` or `pub(in ...)` restricts, with its type

 @example
 ```ts
 restrictedFieldsOf({ text: 'pub(crate) struct Kept {\n    pub(super) field: u8,\n}' });
 ```
 */
export function restrictedFieldsOf({ text, }: {
  readonly text: string;
},): readonly {
  readonly line: number;
  readonly field: string;
  readonly type: string;
  readonly typeVisibility: string
}[] {
  /**
   A type a field can belong to, with the visibility the line gives it.
   */
  const aType: RegExp = /^(?<visibility>pub(?:\([^)]*\))?\s+)?(?:struct|enum|union)\s+(?<type>[A-Za-z_][A-Za-z0-9_]*)/u;
  /**
   A field, with the visibility that restricts it.
   */
  const aField: RegExp = /^\s+pub\(\s*(?:super|crate|in\s+[^)]*)\)\s+(?<field>[A-Za-z_][A-Za-z0-9_]*)\s*:/u;
  const fields: {
    readonly line: number;
    readonly field: string;
    readonly type: string;
    readonly typeVisibility: string
  }[] = [];
  /**
   The type the walk stands in, and the visibility that type is written with.
   */
  let type = '';
  let typeVisibility = '';
  for (const [at, line,] of text.split('\n',)
    .entries()) {
    const typeHere = aType.exec(line,);
    if (typeHere !== null) {
      type = typeHere.groups
        ?.type
        ?? '';
      typeVisibility = (typeHere.groups
        ?.visibility
        ?? '').trim();
    }
    const fieldHere = aField.exec(line,);
    if ((fieldHere === null) || (type === '')) continue;
    fields.push({
      line: at + 1,
      field: fieldHere.groups
        ?.field
        ?? '',
      type,
      typeVisibility,
    },);
  }
  return fields;
}
