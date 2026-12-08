/**
 The entries one Rust `use` declaration writes: a path, a brace group whose entries inherit the path before them, and the
 alias after `as`.

 `use crate::a::{b, inner::thing, e as f, *};` writes four entries, and each of them is a use of its own:
 `crate::a::b`, `crate::a::inner::thing`, `crate::a::e` bound as `f`, and the glob of `crate::a`. So a brace list is read as one entry per name
 rather than as one path, which is what the loops command counts.

 @module
 */

import {
  afterBlanks,
  codeAt,
  nameAt,
  startsASeparator,
} from './the-crate-split-loops-source-characters.ts';

/**
 The code point of an opening brace.
 */
const OPENING_BRACE = 123;

/**
 The code point of a closing brace.
 */
const CLOSING_BRACE = 125;

/**
 The code point of a comma, which separates two entries of a brace group.
 */
const COMMA = 44;

/**
 The code point of an asterisk, which is the glob of a module's every name.
 */
const ASTERISK = 42;

/**
 How deep inside brace groups the reader goes before it stops, which a Rust use tree never reaches.
 */
const DEEPEST = 8;

/**
 One entry a `use` declaration writes: the path it names, the alias after `as`, and whether it ends in `*`.

 An entry ending in `*` keeps the module's segments and marks the glob, so the caller reads the module the glob reaches.
 */
export type UseEntry = {
  /**
   The path's segments, the first one being `crate`, `self`, `super`, a crate's own name or a bare module name.
   */
  readonly segments: readonly string[];
  /**
   The name this entry binds, when it writes one after `as`.
   */
  readonly alias?: string;
  /**
   Whether the entry is the glob of the module its segments name.
   */
  readonly glob: boolean;
};

/**
 What one use tree answered: the entries it writes and the place after it.
 */
export type UseTree = {
  /**
   The entries, in the order the declaration writes them.
   */
  readonly entries: readonly UseEntry[];
  /**
   The place after the tree.
   */
  readonly after: number;
};

/**
 The entries of one brace group, each with the prefix the group stands under.

 @param text - the text being read

 @param at - the place just after the group's opening brace

 @param prefix - the segments written before the group

 @param depth - how deep inside brace groups the reader already stands

 @returns the entries and the place after the group's closing brace

 @example
 ```ts
 const group = braceGroupAt({ text: 'b, inner::thing}', at: 0, prefix: ['crate', 'a'], depth: 1 });
 ```
 */
function braceGroupAt({
  text,
  at,
  prefix,
  depth,
}: {
  readonly text: string;
  readonly at: number;
  readonly prefix: readonly string[];
  readonly depth: number;
},): UseTree {
  return (function readGroup(): UseTree {
    /**
     The entries read so far.
     */
    const entries: UseEntry[] = [];
    /**
     Where the reader stands.
     */
    const cursor = { at, };
    for (;;) {
      cursor.at = afterBlanks({
        text,
        at: cursor.at,
      },);
      if (cursor.at >= text.length)
        return {
          entries,
          after: cursor.at,
        };
      if (codeAt({
        text,
        at: cursor.at,
      },) === CLOSING_BRACE) {
        cursor.at += 1;
        return {
          entries,
          after: cursor.at,
        };
      }
      /**
       The entry that begins here.
       */
      const entry = useTreeAt({
        text,
        at: cursor.at,
        prefix,
        depth: depth + 1,
      },);
      entries.push(...entry.entries,);
      cursor.at = afterBlanks({
        text,
        at: entry.after,
      },);
      if (codeAt({
        text,
        at: cursor.at,
      },) === COMMA) {
        cursor.at += 1;
        continue;
      }
      if (codeAt({
        text,
        at: cursor.at,
      },) === CLOSING_BRACE)
        cursor.at += 1;
      return {
        entries,
        after: cursor.at,
      };
    }
  })();
}

/**
 The entries of one use tree at one place: a path, a brace group whose entries inherit the path before it, or a `*`.

 @param text - the text being read

 @param at - the place the use tree begins

 @param prefix - the segments written before it, which a group's entries inherit

 @param depth - how deep inside brace groups the reader already stands

 @returns the entries and the place after the tree

 @example
 ```ts
 const tree = useTreeAt({ text: 'crate::a::{b, c}', at: 0, prefix: [], depth: 0 });
 ```
 */
export function useTreeAt({
  text,
  at,
  prefix,
  depth,
}: {
  readonly text: string;
  readonly at: number;
  readonly prefix: readonly string[];
  readonly depth: number;
},): UseTree {
  if (depth > DEEPEST)
    return {
      entries: [],
      after: at,
    };
  return (function readTree(): UseTree {
    /**
     The segments written from the prefix to here.
     */
    const segments: string[] = [...prefix,];
    /**
     Where the reader stands.
     */
    const cursor = { at: afterBlanks({
      text,
      at,
    },), };
    for (;;) {
      if (codeAt({
        text,
        at: cursor.at,
      },) === OPENING_BRACE) {
        /**
         The group's entries, which inherit the path written before it.
         */
        const group = braceGroupAt({
          text,
          at: cursor.at + 1,
          prefix: segments,
          depth,
        },);
        return {
          entries: group.entries,
          after: afterBlanks({
            text,
            at: group.after,
          },),
        };
      }
      if (codeAt({
        text,
        at: cursor.at,
      },) === ASTERISK) {
        /**
         The place just after the glob.
         */
        const afterGlob = cursor.at + 1;
        return aliasAfter({
          text,
          at: afterGlob,
          entry: {
            segments,
            glob: true,
          },
        },);
      }
      /**
       The next segment, when a path continues here.
       */
      const segment = nameAt({
        text,
        at: cursor.at,
      },);
      if (segment.name === undefined)
        break;
      segments.push(segment.name,);
      cursor.at = afterBlanks({
        text,
        at: segment.after,
      },);
      if (!startsASeparator({
        text,
        at: cursor.at,
      },))
        break;
      cursor.at = afterBlanks({
        text,
        at: cursor.at + 2,
      },);
    }
    return aliasAfter({
      text,
      at: cursor.at,
      entry: {
        segments,
        glob: false,
      },
    },);
  })();
}

/**
 The entry a path or glob writes, with the alias after `as` when one is written.

 @param text - the text being read

 @param at - the place after the path or the glob

 @param entry - the path or glob as it stands

 @returns the one entry and the place after the alias

 @example
 ```ts
 const written = aliasAfter({ text: ' as f}', at: 0, entry: { segments: ['crate', 'a'], glob: false } });
 ```
 */
function aliasAfter({
  text,
  at,
  entry,
}: {
  readonly text: string;
  readonly at: number;
  readonly entry: UseEntry;
},): UseTree {
  /**
   The word standing after the path, which is `as` when the entry is bound to another name.
   */
  const written = nameAt({
    text,
    at,
  },);
  if ((written.name !== 'as') || (written.name === undefined)) {
    return {
      entries: [entry,],
      after: at,
    };
  }
  /**
   The name written after `as`.
   */
  const alias = nameAt({
    text,
    at: afterBlanks({
      text,
      at: written.after,
    },),
  },);
  if (alias.name === undefined) {
    return {
      entries: [entry,],
      after: written.after,
    };
  }
  return {
    entries: [{
      ...entry,
      alias: alias.name,
    },],
    after: alias.after,
  };
}
