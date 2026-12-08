/**
 The entries of one brace list of a `use` statement, read from its opening brace to the brace that closes it.

 An entry is a path of its own, so a list is read as the names each entry spells rather than as the module the list stands
 after: `use super::{Alpha, bravo::Zulu}` spells `super::Alpha` and `super::bravo::Zulu`. A list inside an entry is read as
 the entries it holds, and a glob entry names every item of the module its own names spell, so the entry's own names are the
 module it reaches.

 An entry is written only where its frame has read a name since the last thing that ended one: a separator, a brace that
 opened a list, or a brace that closed one. A frame that has read nothing writes no entry, which is what keeps a list
 inside a list from counting its head as one more path.

 A list opened inside a line comment is read inside that comment and no further: the `//` at the start of a continuing
 line is no name, the comment's own names are the entries, and a list the comment does not close takes nothing from the code
 after it. So a `use` a comment quotes reads as the names it quotes, and the real `use` after the comment reads as itself.

 This file is the reading of one list; the file that finds where a list begins is
 `the-crate-split-rounds-left-paths-in-a-text.ts`.
 */
import { isNameCharacter, } from './the-crate-split-rounds-left-lines.ts';
import {
  ATTRIBUTE_BEGIN,
  ATTRIBUTE_END,
  ATTRIBUTE_OPEN,
  BLOCK_COMMENT,
  BLOCK_COMMENT_END,
  BRACE_CLOSE,
  BRACE_OPEN,
  ENTRY_SEPARATOR,
  GLOB,
  LINE_COMMENT,
  LINE_END,
  namesFrom,
} from './the-crate-split-rounds-left-path-characters.ts';

/**
 The names written before the list being read, which every entry of it follows.
 */
type ListPrefix = readonly string[];

/**
 Where the reading of one list stands, and the names it has read of the entry being read.
 */
type ListPlace = {
  readonly at: number;
  readonly names: readonly string[];
};

/**
 Skip the whitespace, comments and attributes that stand at one place, up to one limit.

 An attribute is skipped whole, because its words are no path's names. A comment is skipped to the character that ends it,
 so a name on a comment line after its marker is read by whatever asks for what follows.

 @param text - the text to read

 @param at - the place to read from

 @param limit - the place the reading stops at, which a list opened in a comment ends at

 @returns where the text goes on, and the limit itself once nothing but trivia stands before it

 @example
 ```ts
 const after = triviaSkipped({ text: '  Alpha', at: 0, limit: 7 });
 ```
 */
function triviaSkipped({
  text,
  at,
  limit,
  markerOnly,
}: {
  readonly text: string;
  readonly at: number;
  readonly limit: number;
  readonly markerOnly: boolean;
},): number {
  /**
   The place the reading has reached.
   */
  const place = { at, };
  while (place.at < limit) {
    /**
     The character at this place.
     */
    const character = text.charAt(place.at,);
    if (character.trim() === '') {
      place.at += 1;
      continue;
    }
    if (text.startsWith(
      LINE_COMMENT,
      place.at,
    )) {
      /**
       The marker alone where the list stands inside a comment, whose lines' own names are the entries, and the whole
       comment where the list stands in code, whose comment writes no entry.
       */
      if (markerOnly) {
        place.at += LINE_COMMENT.length;
        continue;
      }
      /**
       Where the line the comment stands on ends.
       */
      const end = text.indexOf(
        LINE_END,
        place.at,
      );
      place.at = end === (-1) ? limit : Math.min(
        end,
        limit,
      );
      continue;
    }
    if (text.startsWith(
      BLOCK_COMMENT,
      place.at,
    )) {
      /**
       Where the block the comment stands in ends.
       */
      const end = text.indexOf(
        BLOCK_COMMENT_END,
        place.at,
      );
      place.at = end === (-1) ? limit : Math.min(
        end + BLOCK_COMMENT_END.length,
        limit,
      );
      continue;
    }
    if (text.startsWith(
      `${ATTRIBUTE_OPEN}${ATTRIBUTE_BEGIN}`,
      place.at,
    )) {
      /**
       Where the attribute's bracket closes.
       */
      const end = text.indexOf(
        ATTRIBUTE_END,
        place.at,
      );
      place.at = end === (-1) ? limit : Math.min(
        end + ATTRIBUTE_END.length,
        limit,
      );
      continue;
    }
    break;
  }
  return place.at;
}

/**
 The words of one brace list, with the list inside an entry read as the entries it holds.

 @param text - the text to read

 @param at - the place the list's opening brace stands at

 @param limit - the place the reading stops at, which a list opened in a comment ends at

 @param prefix - the names written before this list, which every entry of it follows

 @returns the entries the list writes, and the place the list ends at

 @example
 ```ts
 const read = entriesWithin({ text: '{Alpha, bravo::Zulu}', at: 0, limit: 20, prefix: [] });
 ```
 */
function entriesWithin({
  text,
  at,
  limit,
  prefix,
  markerOnly,
}: {
  readonly text: string;
  readonly at: number;
  readonly limit: number;
  readonly prefix: ListPrefix;
  readonly markerOnly: boolean;
},): {
  readonly entries: readonly (readonly string[])[];
  readonly end: number
} {
  /**
   The entries found so far.
   */
  const entries: (readonly string[])[] = [];
  /**
   Where the reading stands, from the brace after the one this list opened with.
   */
  const place = {
    at: at + 1,
    names: [] as ListPrefix,
  };
  /**
   Write the entry the names read so far spell, when they spell one.

   @param read - the place whose names the entry is written from
   */
  function writeEntry(read: ListPlace,): void {
    if (read.names
      .length
      === 0)
      return;
    entries.push([
      ...prefix,
      ...read.names,
    ],);
  }
  while (place.at < limit) {
    place.at = triviaSkipped({
      text,
      at: place.at,
      limit,
      markerOnly,
    },);
    if (place.at >= limit)
      break;
    /**
     The character at this place.
     */
    const character = text.charAt(place.at,);
    if (character === BRACE_CLOSE) {
      writeEntry(place,);
      return {
        entries,
        end: place.at + 1,
      };
    }
    if (character === ENTRY_SEPARATOR) {
      writeEntry(place,);
      place.names = [];
      place.at += 1;
      continue;
    }
    if (character === GLOB) {
      /**
       A glob entry names every item of the module its own names spell, so the entry's own names are the module it
       reaches, whether it wrote any or not.
       */
      entries.push([
        ...prefix,
        ...place.names,
      ],);
      place.names = [];
      place.at += 1;
      continue;
    }
    if (character === BRACE_OPEN) {
      /**
       The entries of the list this entry opens, which stand under the names read so far.
       */
      const inside = entriesWithin({
        text,
        at: place.at,
        limit,
        markerOnly,
        prefix: [
          ...prefix,
          ...place.names,
        ],
      },);
      entries.push(...inside.entries,);
      place.names = [];
      place.at = inside.end;
      continue;
    }
    if (!isNameCharacter({
      line: text,
      index: place.at,
    },)) {
      place.at += 1;
      continue;
    }
    /**
     The names this run of the text spells.
     */
    const {
      segments,
      end,
    } = namesFrom({
      text,
      from: place.at,
    },);
    if ((segments.length === 1) && (segments[0] === 'as')) {
      /**
       The name after `as` renames the entry and is no path of its own, so the run naming it is read and dropped.
       */
      place.at = triviaSkipped({
        text,
        at: end,
        limit,
        markerOnly,
      },);
      place.at = namesFrom({
        text,
        from: place.at,
      },)
        .end;
      continue;
    }
    place.names = [
      ...place.names,
      ...segments,
    ];
    place.at = end;
  }
  return {
    entries,
    end: limit,
  };
}

/**
 Where a line comment that holds one place ends, with the comment lines that continue it.

 @param text - the text to read

 @param at - the place to ask about

 @returns where the comment-run ends, and whether a line comment holds that place at all

 @example
 ```ts
 const run = commentRunOf({ text: '// a {list,\n//   and its close};', at: 7 });
 ```
 */
function commentRunOf({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): {
  readonly end: number;
  readonly inAComment: boolean
} {
  /**
   Where the line the place stands on begins.
   */
  const lineStart = text.lastIndexOf(
    LINE_END,
    at - 1,
  ) + 1;
  if (!text.slice(
    lineStart,
    at,
  )
    .includes(LINE_COMMENT,))
    return {
      end: text.length,
      inAComment: false,
    };
  /**
   Where the line that holds the place ends, and the run's end from it.
   */
  const firstEnd = text.indexOf(
    LINE_END,
    at,
  );
  /**
   The run's own end, from the line the place stands on.
   */
  const run = { end: firstEnd === (-1) ? text.length : firstEnd, };
  while (run.end < text.length) {
    /**
     Where the line after the run begins.
     */
    const nextStart = run.end + 1;
    /**
     Where that line ends.
     */
    const nextEnd = text.indexOf(
      LINE_END,
      nextStart,
    );
    if (!text.slice(
      nextStart,
      nextEnd === (-1) ? text.length : nextEnd,
    )
      .trimStart()
      .startsWith(LINE_COMMENT,))
      break;
    if (nextEnd === (-1)) {
      run.end = text.length;
      break;
    }
    run.end = nextEnd;
  }
  return {
    end: run.end,
    inAComment: true,
  };
}

/**
 The names each entry of one brace list spells, with the names written before the list put in front of each.

 A list opened inside a line comment is read inside that comment's own lines and no further, so a list a comment does not
 close takes nothing from the code after it.

 @param text - the text to read

 @param at - the place the brace list's opening brace stands at

 @returns the names of each entry, and the place the list ends at

 @example
 ```ts
 const read = braceListFrom({ text: '{Alpha, bravo::Zulu}', at: 0 });
 ```
 */
export function braceListFrom({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): {
  readonly entries: readonly (readonly string[])[];
  readonly end: number
} {
  /**
   The comment-run the list stands in, when a line comment holds it.
   */
  const comment = commentRunOf({
    text,
    at,
  },);
  /**
   Where the reading of the list stops, which is the end of that comment-run.
   */
  const limit = comment.inAComment ? comment.end : text.length;
  /**
   The entries the list writes, and where the list itself ends.
   */
  const read = entriesWithin({
    text,
    at,
    limit,
    prefix: [],
    markerOnly: comment.inAComment,
  },);
  return {
    entries: read.entries,
    end: comment.inAComment ? Math.max(read.end, limit,) : read.end,
  };
}
