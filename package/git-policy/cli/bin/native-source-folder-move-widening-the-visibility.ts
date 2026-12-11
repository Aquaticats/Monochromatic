/**
 The items and fields a move widens to `pub(crate)`, and the fields whose visibility a value's type carries.
 */



/**
 One item a file declares `pub(super)` or `pub(in <path>)`, with the line it stands on.

 Only an item whose name a path can reach is read: a function, a constant, a static, a type, a struct, an enum, a trait, a
 union, a module or a `macro_rules!` body. A `use` item declares no item of its own and is left out.

 @param text - the text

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
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: a Rust item's declaration is a run of modifiers before any of nine keywords, and the item's own name is read out of it; input: one line of a Rust source file; backtracking: every group is a bounded alternative and each repeat is over a fixed keyword list, so no repetition can nest inside another
  const between: RegExp = /^(?:(?:async|unsafe|const|extern(?:\s+"[^"]*")?)\s+)*(?:fn|const|static|type|struct|enum|trait|union|mod)\s+(?<name>[A-Za-z_][A-Za-z0-9_]*)/u;
  /**
   The shape a `macro_rules!` body declares its name with.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: a macro's own name stands after `macro_rules!`, which no string API reads with the name it carries; input: one line of a Rust source file; backtracking: one identifier class and a single whitespace repeat, so no repetition can nest
  const macro: RegExp = /^macro_rules!\s+(?<name>[A-Za-z_][A-Za-z0-9_]*)/u;
  /**
   The visibility a widened item must not carry any more.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: a narrowed visibility is a parenthesised list whose end a scan would have to re-find; input: one line of a Rust source file; backtracking: `[^)]*` is one greedy class with no quantifier over it, so no repetition can nest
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
    const name = between.exec(rest,)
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

 @param path - the file's own path under `src/`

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
  else segments[segments.length - 1] = last.endsWith('.rs',) ? last.slice(
    0,
    -'.rs'.length,
  ) : last;
  return segments;
}

/**
 Every restricted field of one text, with the type it belongs to.

 @param text - the text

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
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: a type's own name follows an optional visibility and one of three keywords, which no string API reads together; input: one line of a Rust source file; backtracking: every group is a single class or bounded alternative, so no repetition can nest
  const aType: RegExp = /^(?<visibility>pub(?:\([^)]*\))?\s+)?(?:struct|enum|union)\s+(?<type>[A-Za-z_][A-Za-z0-9_]*)/u;
  /**
   A field, with the visibility that restricts it.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: a field's own line is its visibility, its name and the colon after it, which a scan would rebuild by hand; input: one line of a Rust source file; backtracking: every class is a single quantifier and `[^)]*` sits alone in its group, so no repetition can nest
  const aField: RegExp = /^\s+pub\(\s*(?:super|crate|in\s+[^)]*)\)\s+(?<field>[A-Za-z_][A-Za-z0-9_]*)\s*:/u;
  /**
   Every field of the file that a wider visibility can reach.
   */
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
  /**
   The visibility the type the walk stands in is written with, and the empty string when it is written with none.
   */
  let typeVisibility = '';
  for (const [at, line,] of text.split('\n',)
    .entries()) {
    /**
     The type the line declares, when it declares one.
     */
    const typeHere = aType.exec(line,);
    if (typeHere !== null) {
      type = typeHere.groups
        ?.type
        ?? '';
      typeVisibility = (typeHere.groups
        ?.visibility
        ?? '').trim();
    }
    /**
     The field the line declares, when it declares one.
     */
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
